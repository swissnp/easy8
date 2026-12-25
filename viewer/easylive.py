"""EasyLive / Easy7 P2P V3 account authentication, broker signaling, and opt-in relay lookup.

Reverse engineered from Easy7 VMS 8.20.0 (libP2PSDK_V3.dylib / libp2pv3client.dylib).
This client holds credentials in memory. The viewer can save sessions in macOS Keychain.
Direct hole-punching is always attempted first; /relayweb/rest/vision/play is only
requested when the user explicitly enables relay fallback.
"""

from __future__ import annotations

import base64
from dataclasses import dataclass, field
import hashlib
import json
import os
from pathlib import Path
import random
import select
import socket
import ssl
import struct
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

ROOT = Path(__file__).resolve().parent
CA_DIR = ROOT / 'p2pCA'
AREAS_FILE = ROOT / 'easylive_areas.json'

# AppKey / AppSecret / soft_type from CLS_P2PWebUtil::InitAppKeySecret & GetSoftType
APP_INTL = ('s11d6kpu7v', 'ce6deolsizm44jnv', 101)
APP_CN = ('dmwgbhh5hm', '02pszqpz4x76mzl1', 100)
VERIFY_ORDER = '77d94f48289ac57d5b2f573e2de605a7'

PHONE_TYPE = 3
PHONE_MODEL = 'MacOS_default'
PHONE_NAME = 'MacOS_VMS'
PHONE_SYS_VERSION = '13'
APP_VERSION = '8.20.0'
DEFAULT_AREA_DOMAIN = 'sg-api.myviewcloud.com'

WS_GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11'


class EasyLiveError(Exception):
    """Raised on EasyLive cloud authentication, API, or signaling failures."""


@dataclass(frozen=True)
class Country:
    name: str
    abbr: str
    iso: str
    dial: str
    area_type: int
    api_domain: str

    @property
    def label(self) -> str:
        return f'{self.name} (+{self.dial}, {self.abbr})'


@dataclass(frozen=True)
class CloudDevice:
    device_id: str
    sn: str
    name: str
    conn_type: str = 'P2PV3'
    conn_sub_type: str = ''
    address: str = ''
    port: int = 0
    channel_count: int = 1
    real_channel_num: int = 1
    online: bool | None = None
    channels: tuple[tuple[int, str], ...] = ()

    @property
    def label(self) -> str:
        state = ''
        if self.online is True:
            state = ' — Online'
        elif self.online is False:
            state = ' — Offline'
        title = self.name or self.sn
        if title != self.sn:
            return f'{title} ({self.sn}){state}'
        return f'{self.sn}{state}'

    def resolved_channels(self) -> list[tuple[int, str]]:
        if self.channels:
            return list(self.channels)
        n = max(1, self.real_channel_num, self.channel_count)
        return [(i, f'Channel {i:02d}') for i in range(1, n + 1)]


@dataclass
class CloudAccount:
    account: str
    country: Country
    login_id: str
    user_id: str
    token: str
    api_domain: str
    relay_web: str
    mqtt_web: str
    client_uuid: str
    devices: list[CloudDevice] = field(default_factory=list)

    @property
    def authenticated(self) -> bool:
        return bool(self.token and self.login_id and self.api_domain)

    def clear(self) -> None:
        self.token = ''
        self.login_id = ''
        self.user_id = ''
        self.relay_web = ''
        self.mqtt_web = ''
        self.devices = []


def app_profile(country_abbr: str) -> tuple[str, str, int]:
    """Return (app_key, app_secret, soft_type) for the selected country."""
    return APP_CN if country_abbr.upper() == 'CN' else APP_INTL


def normalize_host(value: str) -> str:
    host = (value or '').strip()
    for prefix in ('https://', 'http://', 'wss://', 'ws://'):
        if host.lower().startswith(prefix):
            host = host[len(prefix):]
    return host.split('/', 1)[0].strip()


def load_countries(path: Path = AREAS_FILE) -> list[Country]:
    """Load the static country/region list extracted from Easy7 NvSmart.db/NvLang.db."""
    if not path.is_file():
        return [
            Country('Singapore', 'SG', 'SGP', '65', 7, 'sg-api.myviewcloud.com'),
            Country('Thailand', 'TH', 'THA', '66', 7, 'sg-api.myviewcloud.com'),
            Country('U.S', 'US', 'USA', '1', 2, 'us-api.myviewcloud.com'),
            Country('UK', 'GB', 'GBR', '44', 3, 'eur-api.myviewcloud.com'),
            Country('China', 'CN', 'CHN', '86', 1, 'cnapi.myviewcloud.com'),
        ]
    data = json.loads(path.read_text(encoding='utf-8'))
    return [
        Country(
            name=item['name'],
            abbr=item['abbr'],
            iso=item.get('iso', ''),
            dial=str(item.get('dial', '')),
            area_type=int(item.get('area_type', 7)),
            api_domain=normalize_host(item.get('api_domain', DEFAULT_AREA_DOMAIN)),
        )
        for item in data.get('countries', [])
        if item.get('api_domain')
    ]


def build_ssl_context(ca_dir: Path = CA_DIR, country_abbr: str = '') -> ssl.SSLContext:
    """Create the mTLS SSLContext required by *.myviewcloud.com P2P V3 services."""
    base = ca_dir / 'TKM' if country_abbr.upper() == 'TM' and (ca_dir / 'TKM').is_dir() else ca_dir
    ca_file = base / 'p2pv3-client-trust-chain.pem'
    cert_file = base / 'p2pv3-client-cert.pem'
    key_file = base / 'p2pv3-client-key.pem'
    for f in (ca_file, cert_file, key_file):
        if not f.is_file():
            raise EasyLiveError(f'Missing EasyLive TLS certificate file: {f.name}')
    ctx = ssl.create_default_context(cafile=str(ca_file))
    ctx.minimum_version = ssl.TLSVersion.TLSv1_2
    ctx.check_hostname = True
    ctx.verify_mode = ssl.CERT_REQUIRED
    ctx.load_cert_chain(certfile=str(cert_file), keyfile=str(key_file))
    return ctx


def sign_headers(
    body: bytes,
    app_key: str,
    app_secret: str,
    phone_uuid: str,
    token: str | None = None,
    timestamp: str | None = None,
    nonce: str | None = None,
) -> dict[str, str]:
    """Compute signed EasyLive P2P V3 HTTP headers (CLS_P2PWebUtil::CreateHttpHeader)."""
    content_md5 = hashlib.md5(body).hexdigest()
    ts = timestamp if timestamp is not None else str(int(time.time() * 1000))
    n = nonce if nonce is not None else str(random.randint(1, 2147483646))
    raw = (
        f'Content={content_md5}'
        f'&AppSecret={app_secret}'
        f'&Timestamp={ts}'
        f'&Nonce={n}'
        f'&AppKey={app_key}'
    )
    if token:
        raw += f'&Token={token}'
    sign = hashlib.sha256(raw.encode('utf-8')).hexdigest()
    headers = {
        'API-AppKey': app_key,
        'API-Timestamp': ts,
        'API-Nonce': n,
        'API-Sign': sign,
        'phoneType': str(PHONE_TYPE),
        'phoneModel': PHONE_MODEL,
        'phoneName': PHONE_NAME,
        'versionName': APP_VERSION,
        'phoneUUID': phone_uuid,
        'Content-Type': 'application/json',
    }
    if token:
        headers['API-Token'] = token
    return headers


def build_login_body(
    account: str,
    password: str,
    country: Country,
    phone_uuid: str,
    soft_type: int,
) -> dict:
    """Build the exact /p2ppro/rest/user/login JSON body (CreateLoginBodyString)."""
    pw_md5 = hashlib.md5(password.encode('utf-8')).hexdigest()
    phone_loc = '' if country.abbr.upper() == 'CN' else str(country.dial)
    return {
        'sCaption': account.strip(),
        'verifyOrder': VERIFY_ORDER,
        'password': pw_md5,
        'language': 1,
        'soft_type': int(soft_type),
        'phoneUUID': phone_uuid,
        'phoneName': PHONE_NAME,
        'phoneType': PHONE_TYPE,
        'phoneModel': PHONE_MODEL,
        'phoneSysVersion': PHONE_SYS_VERSION,
        'phoneAPPVersion': APP_VERSION,
        'areaCode': str(country.area_type),
        'domainAbbreviation': country.abbr.upper(),
        'phoneLocationCode': phone_loc,
    }


def parse_devices(content: object) -> list[CloudDevice]:
    """Parse /p2ppro/rest/device/getHostListEx content into CloudDevice records.

    Device passwords (if returned by the cloud) are intentionally ignored.
    """
    if isinstance(content, dict):
        items = content.get('devList') or content.get('hostList') or content.get('list') or []
    elif isinstance(content, list):
        items = content
    else:
        items = []
    devices: list[CloudDevice] = []
    for item in items:
        if not isinstance(item, dict):
            continue
        sn = str(item.get('sn') or item.get('deviceSN') or item.get('devSn') or '').strip()
        if not sn:
            continue
        raw_ch = item.get('channelList') or []
        raw_entries: list[tuple[int | None, str]] = []
        if isinstance(raw_ch, list):
            for ch_item in raw_ch:
                if not isinstance(ch_item, dict):
                    continue
                raw_num = None
                for key in ('num', 'channelNo', 'channel'):
                    val = ch_item.get(key)
                    if val is not None and val != '':
                        raw_num = int(val)
                        break
                cap = str(ch_item.get('caption') or ch_item.get('name') or '').strip()
                raw_entries.append((raw_num, cap))
        zero_based = any(n == 0 for n, _ in raw_entries)
        parsed_ch: list[tuple[int, str]] = []
        for idx, (raw_num, cap) in enumerate(raw_entries, start=1):
            if raw_num is not None:
                num = raw_num + 1 if zero_based else raw_num
            else:
                num = idx
            if num <= 0:
                num = idx
            parsed_ch.append((num, cap or f'Channel {num:02d}'))
        ch_count = int(item.get('channelCount') or len(parsed_ch) or 1)
        real_ch = int(item.get('realChannelNum') or ch_count or 1)
        devices.append(
            CloudDevice(
                device_id=str(item.get('id') or item.get('hostId') or ''),
                sn=sn,
                name=str(item.get('caption') or item.get('name') or item.get('deviceName') or sn).strip(),
                conn_type=str(item.get('connType') or 'P2PV3').strip(),
                conn_sub_type=str(item.get('connSubType') or '').strip(),
                address=str(item.get('devAddress') or '').strip(),
                port=int(item.get('port') or 0),
                channel_count=ch_count,
                real_channel_num=real_ch,
                channels=tuple(parsed_ch),
            )
        )
    return devices


class EasyLiveClient:
    """HTTP client for EasyLive P2P V3 account login, registration, and device sync."""

    def __init__(
        self,
        ca_dir: Path = CA_DIR,
        timeout: float = 12.0,
        ssl_context: ssl.SSLContext | None = None,
        scheme: str = 'https',
    ):
        self.ca_dir = Path(ca_dir)
        self.timeout = timeout
        self._custom_ssl = ssl_context
        self.scheme = scheme

    def _ssl_ctx(self, country_abbr: str = '') -> ssl.SSLContext | None:
        if self.scheme == 'http':
            return None
        if self._custom_ssl is not None:
            return self._custom_ssl
        return build_ssl_context(self.ca_dir, country_abbr)

    def post_json(
        self,
        host: str,
        path: str,
        payload: dict,
        app_key: str,
        app_secret: str,
        phone_uuid: str,
        token: str | None = None,
        country_abbr: str = '',
    ) -> dict:
        clean_host = normalize_host(host)
        if not clean_host:
            raise EasyLiveError('Missing EasyLive API host.')
        url = f'{self.scheme}://{clean_host}{path}'
        body = json.dumps(payload, separators=(',', ':'), ensure_ascii=False).encode('utf-8')
        headers = sign_headers(body, app_key, app_secret, phone_uuid, token=token)
        req = urllib.request.Request(url, data=body, headers=headers, method='POST')
        ctx = self._ssl_ctx(country_abbr)
        try:
            with urllib.request.urlopen(req, context=ctx, timeout=self.timeout) as resp:
                raw = resp.read().decode('utf-8', errors='replace')
        except urllib.error.HTTPError as exc:
            raise EasyLiveError(f'EasyLive server returned HTTP {exc.code}.') from exc
        except (urllib.error.URLError, ssl.SSLError, OSError, TimeoutError) as exc:
            raise EasyLiveError(f'Unable to reach EasyLive server ({clean_host}): {exc}') from exc
        try:
            data = json.loads(raw)
        except ValueError as exc:
            raise EasyLiveError('Invalid JSON response from EasyLive server.') from exc
        if not isinstance(data, dict):
            raise EasyLiveError('Unexpected response format from EasyLive server.')
        return data

    def fetch_area_map(
        self,
        api_domain: str = DEFAULT_AREA_DOMAIN,
        phone_uuid: str | None = None,
    ) -> dict[str, tuple[int, str]]:
        """Query live /p2ppro/rest/system/getAreaConfigList and map abbr -> (type, p2pWebDomain)."""
        app_key, app_secret, _ = APP_INTL
        uid = phone_uuid or str(uuid.uuid4())
        resp = self.post_json(
            api_domain,
            '/p2ppro/rest/system/getAreaConfigList',
            {},
            app_key,
            app_secret,
            uid,
        )
        if resp.get('ret') != 0:
            raise EasyLiveError(resp.get('message') or 'Failed to fetch EasyLive region list.')
        area_list = (resp.get('content') or {}).get('areaList') or []
        mapping: dict[str, tuple[int, str]] = {}
        for item in area_list:
            dom = normalize_host(item.get('p2pWebDomain') or '')
            if not dom:
                continue
            atype = int(item.get('type') or 0)
            raw_abbrs = item.get('abbreviations') or '[]'
            try:
                abbrs = json.loads(raw_abbrs) if isinstance(raw_abbrs, str) else list(raw_abbrs)
            except ValueError:
                abbrs = []
            for abbr in abbrs:
                mapping[str(abbr).upper()] = (atype, dom)
        return mapping

    def login(
        self,
        account: str,
        password: str,
        country: Country,
        refresh_areas: bool = True,
        client_uuid: str | None = None,
    ) -> CloudAccount:
        """Authenticate against EasyLive P2P V3, register this client, and sync devices."""
        acct = account.strip()
        if not acct or not password:
            raise EasyLiveError('Enter both EasyLive account and password.')
        uid = client_uuid or str(uuid.uuid4())
        resolved = country
        if refresh_areas and country.abbr.upper() != 'CN':
            try:
                area_map = self.fetch_area_map(country.api_domain or DEFAULT_AREA_DOMAIN, uid)
                if country.abbr.upper() in area_map:
                    atype, dom = area_map[country.abbr.upper()]
                    resolved = Country(country.name, country.abbr, country.iso, country.dial, atype, dom)
            except EasyLiveError:
                pass
        app_key, app_secret, soft_type = app_profile(resolved.abbr)
        body = build_login_body(acct, password, resolved, uid, soft_type)
        resp = self.post_json(
            resolved.api_domain,
            '/p2ppro/rest/user/login',
            body,
            app_key,
            app_secret,
            uid,
            country_abbr=resolved.abbr,
        )
        if resp.get('ret') != 0:
            code = resp.get('ret')
            msg = str(resp.get('message') or '').strip()
            detail = resp.get('content')
            if not msg:
                if code == -11:
                    msg = 'Account or password is incorrect. Check your credentials and selected region.'
                elif code == -7:
                    msg = 'Enter both EasyLive account and password.'
                elif code == -37 and isinstance(detail, str) and detail.strip():
                    msg = detail.strip()
                elif code == 1004:
                    msg = 'Account locked after too many failed attempts. Try again in 1 hour.'
                elif isinstance(detail, str) and detail.strip():
                    msg = detail.strip()
                else:
                    msg = f'Login rejected (code {code}).'
            raise EasyLiveError(msg)
        content = resp.get('content') or {}
        token = str(content.get('token') or '').strip()
        login_id = str(content.get('loginId') or '').strip()
        user_id = str(content.get('SId') or content.get('sId') or content.get('userId') or '').strip()
        caption = str(content.get('SCaption') or content.get('sCaption') or acct).strip()
        if not token or not login_id:
            raise EasyLiveError('EasyLive login succeeded without a session token.')

        # CLS_P2PV3User::RegiestClient signs without API-Token (CreateHttpHeader(..., false, ""))
        reg = self.post_json(
            resolved.api_domain,
            '/p2ppro/rest/client/registerClient',
            {'deviceUUID': uid, 'appKey': app_key},
            app_key,
            app_secret,
            uid,
            token=None,
            country_abbr=resolved.abbr,
        )
        if reg.get('ret') != 0:
            raise EasyLiveError(reg.get('message') or 'Client registration failed.')
        reg_content = reg.get('content') or {}
        relay_web = normalize_host(str(reg_content.get('relayWeb') or ''))
        mqtt_web = normalize_host(str(reg_content.get('mqttWeb') or ''))

        # Confirm client secret as Easy7 VMS does after registerClient (also without API-Token)
        try:
            self.post_json(
                resolved.api_domain,
                '/p2ppro/rest/client/confirmClientSecret',
                {'deviceUUID': uid, 'appKey': app_key},
                app_key,
                app_secret,
                uid,
                token=None,
                country_abbr=resolved.abbr,
            )
        except EasyLiveError:
            pass

        session = CloudAccount(
            account=caption,
            country=resolved,
            login_id=login_id,
            user_id=user_id,
            token=token,
            api_domain=resolved.api_domain,
            relay_web=relay_web,
            mqtt_web=mqtt_web,
            client_uuid=uid,
        )
        session.devices = self.list_devices(session)
        return session

    def list_devices(self, account: CloudAccount) -> list[CloudDevice]:
        """Fetch devices linked to the authenticated EasyLive account."""
        if not account.authenticated:
            raise EasyLiveError('Not signed in to EasyLive.')
        app_key, app_secret, _ = app_profile(account.country.abbr)
        resp = self.post_json(
            account.api_domain,
            '/p2ppro/rest/device/getHostListEx',
            {'loginId': account.login_id, 'userId': account.user_id},
            app_key,
            app_secret,
            account.client_uuid,
            token=account.token,
            country_abbr=account.country.abbr,
        )
        if resp.get('ret') != 0:
            raise EasyLiveError(resp.get('message') or 'Failed to fetch device list.')
        devices = parse_devices(resp.get('content'))
        enriched: list[CloudDevice] = []
        for dev in devices:
            online = None
            if account.mqtt_web:
                try:
                    online = self.device_online(account, dev.sn)
                except EasyLiveError:
                    online = None
            enriched.append(
                CloudDevice(
                    device_id=dev.device_id,
                    sn=dev.sn,
                    name=dev.name,
                    conn_type=dev.conn_type,
                    conn_sub_type=dev.conn_sub_type,
                    address=dev.address,
                    port=dev.port,
                    channel_count=dev.channel_count,
                    real_channel_num=dev.real_channel_num,
                    online=online,
                    channels=dev.channels,
                )
            )
        return enriched

    def device_online(self, account: CloudAccount, sn: str) -> bool:
        """Query /mqttweb/rest/mqtt/getDeviceStatus for a device serial number."""
        if not account.authenticated or not account.mqtt_web:
            raise EasyLiveError('Missing EasyLive MQTT status endpoint.')
        app_key, app_secret, _ = app_profile(account.country.abbr)
        resp = self.post_json(
            account.mqtt_web,
            '/mqttweb/rest/mqtt/getDeviceStatus',
            {'deviceSN': sn},
            app_key,
            app_secret,
            account.client_uuid,
            token=account.token,
            country_abbr=account.country.abbr,
        )
        if resp.get('ret') != 0:
            raise EasyLiveError(resp.get('message') or 'Unable to check device status.')
        stat = (resp.get('content') or {}).get('stat')
        return int(stat or 0) == 1

    def get_relay_urls(
        self,
        account: CloudAccount,
        sn: str,
        channels: list[tuple[int, int]],
        is_vip: bool = False,
    ) -> dict[tuple[int, int], str]:
        """Request relay RTMP endpoints (/relayweb/rest/vision/play) when user allows relay fallback."""
        if not account.authenticated or not account.relay_web:
            raise EasyLiveError('Missing EasyLive relay endpoint.')
        if not channels:
            return {}
        app_key, app_secret, _ = app_profile(account.country.abbr)
        payload = {
            'sn': sn,
            'params': [
                {'channel': int(ch), 'stream': int(stream), 'IsVIP': '1' if is_vip else '0'}
                for ch, stream in channels
            ],
        }
        resp = self.post_json(
            account.relay_web,
            '/relayweb/rest/vision/play',
            payload,
            app_key,
            app_secret,
            account.client_uuid,
            token=account.token,
            country_abbr=account.country.abbr,
        )
        if resp.get('ret') != 0:
            raise EasyLiveError(resp.get('message') or 'Cloud relay stream request rejected.')
        params = (resp.get('content') or {}).get('params') or []
        urls: dict[tuple[int, int], str] = {}
        for item in params:
            if not isinstance(item, dict):
                continue
            ep = str(item.get('endpoint') or '').strip()
            if not ep:
                continue
            ch = int(item.get('channel') or 1)
            st = int(item.get('stream') if item.get('stream') is not None else 1)
            urls[(ch, st)] = ep
        if not urls:
            raise EasyLiveError('Cloud relay returned no stream endpoint.')
        return urls

    def logout(self, account: CloudAccount) -> None:
        """Sign out cleanly via /p2ppro/rest/user/logOut and scrub token in memory."""
        if not account.authenticated:
            account.clear()
            return
        app_key, app_secret, soft_type = app_profile(account.country.abbr)
        try:
            self.post_json(
                account.api_domain,
                '/p2ppro/rest/user/logOut',
                {'phoneUUID': account.client_uuid, 'softType': soft_type},
                app_key,
                app_secret,
                account.client_uuid,
                token=account.token,
                country_abbr=account.country.abbr,
            )
        finally:
            account.clear()


def broker_ws_url(relay_web: str, sn: str, client_id: str) -> str:
    """Build the P2P broker signaling WebSocket URL (CLS_WebSocketTool::GetUrl)."""
    host = normalize_host(relay_web)
    q = urllib.parse.urlencode({'sn': sn, 'clientid': client_id})
    return f'wss://{host}/relayweb/rest/p2p/broker/req?{q}'


class BrokerWebSocket:
    """Minimal RFC 6455 WebSocket client over stdlib mTLS for P2P broker signaling."""

    def __init__(
        self,
        url: str,
        ssl_context: ssl.SSLContext | None = None,
        timeout: float = 10.0,
    ):
        self.url = url
        self.ssl_context = ssl_context
        self.timeout = timeout
        self._sock: socket.socket | None = None
        self._buf = bytearray()
        self.closed = True

    def connect(self) -> None:
        parsed = urllib.parse.urlsplit(self.url)
        if parsed.scheme not in ('ws', 'wss'):
            raise EasyLiveError('Unsupported broker URL scheme.')
        host = parsed.hostname
        if not host:
            raise EasyLiveError('Missing broker hostname.')
        port = parsed.port or (443 if parsed.scheme == 'wss' else 80)
        path = parsed.path or '/'
        if parsed.query:
            path += '?' + parsed.query
        raw_sock = socket.create_connection((host, port), timeout=self.timeout)
        try:
            if parsed.scheme == 'wss':
                ctx = self.ssl_context or build_ssl_context()
                sock: socket.socket = ctx.wrap_socket(raw_sock, server_hostname=host)
            else:
                sock = raw_sock
            sock.settimeout(self.timeout)
            key = base64.b64encode(os.urandom(16)).decode('ascii')
            expected = base64.b64encode(
                hashlib.sha1((key + WS_GUID).encode('ascii')).digest()
            ).decode('ascii')
            host_hdr = host if port in (80, 443) else f'{host}:{port}'
            req = (
                f'GET {path} HTTP/1.1\r\n'
                f'Host: {host_hdr}\r\n'
                f'Upgrade: websocket\r\n'
                f'Connection: Upgrade\r\n'
                f'Sec-WebSocket-Key: {key}\r\n'
                f'Sec-WebSocket-Version: 13\r\n\r\n'
            ).encode('ascii')
            sock.sendall(req)
            resp = bytearray()
            while b'\r\n\r\n' not in resp:
                chunk = sock.recv(4096)
                if not chunk:
                    raise EasyLiveError('P2P broker closed during WebSocket handshake.')
                resp.extend(chunk)
                if len(resp) > 16384:
                    raise EasyLiveError('P2P broker handshake headers too large.')
            head_bytes, rest = bytes(resp).split(b'\r\n\r\n', 1)
            lines = head_bytes.decode('latin-1').split('\r\n')
            if not lines or ' 101 ' not in lines[0]:
                raise EasyLiveError(f'P2P broker rejected signaling upgrade ({lines[0] if lines else "empty"}).')
            hdrs: dict[str, str] = {}
            for line in lines[1:]:
                if ':' in line:
                    k, v = line.split(':', 1)
                    hdrs[k.strip().lower()] = v.strip()
            if hdrs.get('sec-websocket-accept') != expected:
                raise EasyLiveError('Invalid WebSocket accept key from P2P broker.')
            self._sock = sock
            self._buf = bytearray(rest)
            self.closed = False
        except Exception:
            try:
                raw_sock.close()
            except OSError:
                pass
            raise

    def _send_frame(self, opcode: int, payload: bytes) -> None:
        if self.closed or not self._sock:
            raise EasyLiveError('Broker WebSocket is closed.')
        mask = os.urandom(4)
        length = len(payload)
        header = bytearray([0x80 | (opcode & 0x0F)])
        if length < 126:
            header.append(0x80 | length)
        elif length < 65536:
            header.append(0x80 | 126)
            header.extend(struct.pack('!H', length))
        else:
            header.append(0x80 | 127)
            header.extend(struct.pack('!Q', length))
        header.extend(mask)
        masked = bytes(b ^ mask[i & 3] for i, b in enumerate(payload))
        self._sock.sendall(bytes(header) + masked)

    def send_text(self, text: str) -> None:
        self._send_frame(0x1, text.encode('utf-8'))

    def send_json(self, obj: dict) -> None:
        self.send_text(json.dumps(obj, separators=(',', ':'), ensure_ascii=False))

    def _read_exact(self, n: int, deadline: float) -> bytes:
        assert self._sock is not None
        while len(self._buf) < n:
            rem = deadline - time.monotonic()
            if rem <= 0:
                raise TimeoutError()
            self._sock.settimeout(min(rem, 0.5))
            try:
                chunk = self._sock.recv(max(4096, n - len(self._buf)))
            except socket.timeout:
                continue
            if not chunk:
                raise EOFError('Broker closed WebSocket.')
            self._buf.extend(chunk)
        out = bytes(self._buf[:n])
        del self._buf[:n]
        return out

    def recv_text(self, timeout: float = 0.5) -> str | None:
        """Receive one text message, or return None on timeout or EOF."""
        sock = self._sock
        if self.closed or not sock:
            return None
        deadline = time.monotonic() + timeout
        if not self._buf:
            try:
                if sock.fileno() < 0:
                    return None
                pending = getattr(sock, 'pending', lambda: 0)()
                if not pending:
                    ready, _, _ = select.select([sock], [], [], min(timeout, 0.25))
                    if not ready:
                        return None
            except (OSError, ValueError):
                return None
        try:
            chunks: list[bytes] = []
            while True:
                b0, b1 = self._read_exact(2, deadline)
                fin = bool(b0 & 0x80)
                opcode = b0 & 0x0F
                masked = bool(b1 & 0x80)
                length = b1 & 0x7F
                if length == 126:
                    length = struct.unpack('!H', self._read_exact(2, deadline))[0]
                elif length == 127:
                    length = struct.unpack('!Q', self._read_exact(8, deadline))[0]
                if length > 4 * 1024 * 1024:
                    raise EasyLiveError('Broker WebSocket frame too large.')
                mask = self._read_exact(4, deadline) if masked else b''
                payload = self._read_exact(length, deadline) if length else b''
                if masked:
                    payload = bytes(b ^ mask[i & 3] for i, b in enumerate(payload))
                if opcode == 0x8:  # Close
                    self.close()
                    return None
                if opcode == 0x9:  # Ping
                    self._send_frame(0xA, payload)
                    continue
                if opcode == 0xA:  # Pong
                    continue
                chunks.append(payload)
                if fin:
                    return b''.join(chunks).decode('utf-8', errors='replace')
        except TimeoutError:
            return None
        except (EOFError, OSError):
            self.close()
            return None

    def close(self) -> None:
        if self._sock and not self.closed:
            try:
                self._send_frame(0x8, b'')
            except Exception:
                pass
        if self._sock:
            try:
                self._sock.close()
            except OSError:
                pass
            self._sock = None
        self.closed = True
