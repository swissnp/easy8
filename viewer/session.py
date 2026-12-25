from dataclasses import dataclass, field
import ipaddress
import json
import os
from pathlib import Path
import re
from queue import SimpleQueue, Empty
import secrets
import select
import socket
import struct
import subprocess as sp
import threading
import time
import p2pa

from easylive import (
    BrokerWebSocket,
    CloudAccount,
    EasyLiveClient,
    EasyLiveError,
    broker_ws_url,
    build_ssl_context,
)

ROOT = Path(__file__).resolve().parent
A_WARMUP_LIMIT = 3.0
A_LEAD_SLOW = 2.0
A_START_TIMEOUT = 7.0
A_IDLE_TIMEOUT = 25.0
VPS = '159.223.60.32'
LAN = '192.168.1.100'
SSH = [
    '/usr/bin/ssh',
    '-o', 'BatchMode=yes',
    '-o', 'ConnectTimeout=8',
    '-o', 'StrictHostKeyChecking=yes',
    '-o', 'UserKnownHostsFile=' + str(ROOT.parent / 'known_hosts'),
    'root@' + VPS,
]
DOCKER = ['/opt/homebrew/bin/docker', '--context', 'colima-bc']


class Stopped(Exception):
    pass


class Problem(Exception):
    pass


@dataclass
class SourceSpec:
    """Describes a video source that can connect independently and populate grid tiles."""

    source_id: str
    name: str
    kind: str  # 'easylive' | 'p2pa' | 'lan' | 'remote' | 'rtsp'
    host: str = LAN
    port: int = 3000
    username: str = ''
    password: str = ''
    url: str = ''
    cloud_account: CloudAccount | None = None
    device_sn: str = ''
    decrypt_key: str = ''
    channels: list[tuple[int, str]] = field(default_factory=lambda: [(1, 'Channel 01')])
    a_client: p2pa.Client | None = field(default=None, repr=False)
    a_recorder: p2pa.Recorder | None = field(default=None, repr=False)

    def channel_name(self, ch: int) -> str:
        for num, cap in self.channels:
            if num == ch:
                return cap
        return f'Channel {ch:02d}'


def credentials(name):
    f = ROOT.parent / 'private' / (name + '.txt')
    if f.is_symlink() or f.stat().st_mode & 0o077 or f.stat().st_uid != os.getuid():
        raise Problem('Check private file permissions.')
    values = f.read_bytes().splitlines()
    if len(values) != 2 or not all(values):
        raise Problem('Missing recorder credentials.')
    return values


def permitted(
    local,
    authenticated,
    peer_connected,
    directory_off,
    preview,
    relay_used=False,
    allow_relay=False,
):
    if not preview or not authenticated:
        return False
    if relay_used:
        return bool(allow_relay)
    return bool(local) or (bool(peer_connected) and bool(directory_off))


@dataclass
class _AStream:
    opened: float
    deadline: float
    lead: bool
    first_packet: float | None = None
    failed: bool = False

    def slow_start(self, now: float) -> bool:
        end = self.first_packet if self.first_packet is not None else now
        # Detect a slow recorder before releasing the rest of its grid.
        return self.failed or end - self.opened >= (A_LEAD_SLOW if self.lead else A_WARMUP_LIMIT)


class Session:
    def __init__(self, status, frame, on_meta=None, on_transport=None):
        self.status = status
        self.frame = frame
        self.on_meta = on_meta
        self.on_transport = on_transport
        self.stop = threading.Event()
        self.link = threading.Event()
        self.unit = 'mac-directory-' + secrets.token_hex(6)
        self.proc = self.directory = self.listener = None
        self.broker = None
        self.container = False
        self.off = False
        self.local = False

        # Stream availability is separate from the recorder's cloud online flag.
        self.stream_ready_at: float | None = None
        self.retrying = False
        self._cmd_lock = threading.Lock()
        self._open_channels: set[tuple[int, int]] = set()
        self._a_slots: dict[tuple[int, int], int] = {}
        self._a_changed = threading.Event()
        self._restart = SimpleQueue()
        self._desired_channels: list[tuple[int, int]] = [(1, 1)]
        self._ready_for_streams = False
        self._relay_mode = False
        self._el_account: CloudAccount | None = None
        self._el_sn: str = ''
        self._el_client: EasyLiveClient | None = None

    def _streams_ready(self):
        self.stream_ready_at = time.monotonic()
        self.retrying = False

    def step(self):
        if self.stop.is_set():
            raise Stopped()

    def _send_helper(self, line: str) -> None:
        with self._cmd_lock:
            if self.proc and self.proc.stdin and not self.proc.stdin.closed:
                try:
                    self.proc.stdin.write((line + '\n').encode('utf-8'))
                    self.proc.stdin.flush()
                except OSError:
                    pass

    def set_channels(self, channels: list[tuple[int, int]]) -> None:
        """Dynamically open/close channels on an active session without reconnecting."""
        clean = list(dict.fromkeys((int(c), int(s)) for c, s in channels if int(c) >= 1))
        self._desired_channels = clean or [(1, 1)]
        self._a_changed.set()
        if not self._ready_for_streams:
            return
        self._apply_channel_diff()

    def restart_channel(self, key):
        """Queue a per-camera restart on the session thread, including relay URL refresh."""
        self._restart.put(key)
        self._a_changed.set()

    def _restart_requests(self):
        keys = set()
        while True:
            try:
                keys.add(self._restart.get_nowait())
            except Empty:
                return keys.intersection(self._desired_channels)

    def _restart_helper_channels(self):
        restart = self._restart_requests()
        if restart:
            for ch, st in restart.intersection(self._open_channels):
                self._send_helper(f'CLOSE {ch} {st}')
                self._open_channels.discard((ch, st))
            self._apply_channel_diff()

    def _apply_channel_diff(self) -> None:
        target = set(self._desired_channels)
        to_close = sorted(self._open_channels - target)
        to_open = [key for key in self._desired_channels if key not in self._open_channels]
        for ch, st in to_close:
            self._send_helper(f'CLOSE {ch} {st}')
            self._open_channels.discard((ch, st))
        if not to_open:
            return
        if self._relay_mode and self._el_account and self._el_client and self._el_sn:
            try:
                urls = self._el_client.get_relay_urls(self._el_account, self._el_sn, to_open)
            except EasyLiveError:
                urls = {}
            for ch, st in to_open:
                url = urls.get((ch, st))
                if url:
                    self._send_helper(f'RELAY {ch} {st} {url}')
                    self._open_channels.add((ch, st))
        else:
            for ch, st in to_open:
                self._send_helper(f'OPEN {ch} {st}')
                self._open_channels.add((ch, st))

    def pump(self, c):
        with c:
            try:
                with socket.create_connection(('127.0.0.1', 16401), 4) as d:
                    self.link.set()
                    while not self.stop.is_set():
                        for source in select.select([c, d], [], [], 0.4)[0]:
                            data = source.recv(65536)
                            if not data:
                                return
                            (d if source is c else c).sendall(data)
            except OSError:
                pass
            finally:
                self.link.clear()

    def listen(self, src):
        while not self.stop.is_set():
            try:
                c, addr = self.listener.accept()
            except socket.timeout:
                continue
            except OSError:
                return
            if addr[0] != src:
                c.close()
                continue
            self.pump(c)
            return

    def run_cmd(self, commands, timeout=16, **kwargs):
        return sp.run(
            commands,
            stdout=sp.PIPE,
            stderr=sp.DEVNULL,
            timeout=timeout,
            check=True,
            **kwargs,
        ).stdout

    def shutdown_directory(self):
        if self.directory and not self.off:
            cmd = (
                f'systemctl stop {self.unit}.service 2>/dev/null || true; '
                'ss -H -lnt "sport = :6400" && ss -H -nt state established "sport = :6400"'
            )
            if self.run_cmd(SSH + [cmd]).strip():
                raise Problem('Directory still connected. Video blocked.')
            self.off = True

    def close_broker(self):
        if self.broker:
            try:
                self.broker.close()
            finally:
                self.broker = None
        self.off = True

    def setup(self, local, lan_host=LAN, lan_port=3000, lan_user='', lan_pass=''):
        if local:
            host = (lan_host or LAN).strip()
            port = int(lan_port or 3000)
            if lan_user and lan_pass:
                guest = [lan_user.encode('utf-8'), lan_pass.encode('utf-8')]
            else:
                guest = credentials('viewer')
            self.status(f'Connecting to {host}:{port}…')
            with socket.create_connection((host, port), 5):
                pass
            return [str(ROOT / 'direct'), host, str(port)], guest
        guest = credentials('viewer')
        self.status('Checking the Singapore directory…')
        public, src, dev = (
            self.run_cmd(
                SSH + ['echo "${SSH_CONNECTION%% *}"; cat /run/tiandy-check/ip; echo; cat /run/tiandy-check/id']
            )
            .decode()
            .split()
        )
        if (
            not all(ipaddress.IPv4Address(a).is_global for a in (src, public))
            or len({public, src, VPS}) != 3
            or not re.fullmatch('[a-zA-Z0-9_-]{1,31}', dev)
        ):
            raise Problem('Recorder registration needs verification.')
        self.step()
        self.listener = socket.socket()
        self.listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.listener.bind(('0.0.0.0', 6401))
        self.listener.listen(2)
        self.listener.settimeout(0.5)
        self.status('Starting the local receiver…')
        self.run_cmd(
            DOCKER
            + [
                'run', '-d', '--platform', 'linux/amd64', '--rm',
                '--name', self.unit,
                '--cap-drop', 'ALL',
                '--security-opt', 'no-new-privileges',
                '--read-only',
                '--user', '65534:65534',
                '--tmpfs', '/work:exec,size=150m,mode=1777',
                '-p', '127.0.0.1:16401:6401',
                '-w', '/work',
                'ubuntu:24.04', 'sleep', '86400',
            ]
        )
        self.container = True
        with (ROOT / 'remote.tgz').open('rb') as archive:
            self.run_cmd(DOCKER + ['exec', '-i', self.unit, 'tar', 'xzf', '-'], stdin=archive)
        self.step()
        threading.Thread(target=self.listen, args=(src,), daemon=True).start()
        cmd = (
            f'cd /opt/tiandy-test && systemd-run --quiet --pipe --wait --collect --unit={self.unit} '
            '-p DynamicUser=yes -p ProtectSystem=strict -p PrivateTmp=yes -p NoNewPrivileges=yes '
            '-p MemoryMax=145M -p WorkingDirectory=/opt/tiandy-test -p RuntimeMaxSec=140 '
            f'-p IPAddressDeny=any -p IPAddressAllow={src}/32 -p IPAddressAllow={public}/32 '
            '-p IPAddressAllow=localhost -E LD_LIBRARY_PATH=/opt/tiandy-test/lib '
            f'/opt/tiandy-test/diagnostics/receiver {VPS} 6400 --registration-only < /run/tiandy-check/id'
        )
        self.directory = sp.Popen(SSH + [cmd], stdout=sp.PIPE, stderr=sp.DEVNULL)
        ready = threading.Event()

        def watch():
            for line in self.directory.stdout:
                if b'DIRECTORY_ONLINE' in line:
                    ready.set()

        threading.Thread(target=watch, daemon=True).start()
        self.status('Waiting for the recorder to register…')
        for _ in range(140):
            self.step()
            if ready.wait(0.5):
                break
            if self.directory.poll() is not None:
                raise Problem('Directory stopped before registration.')
        else:
            raise Problem('Recorder did not register within 70 seconds.')
        return (
            DOCKER + ['exec', '-i', '-e', 'LD_LIBRARY_PATH=/work/lib', self.unit, './remote', public],
            [dev.encode(), *guest, VPS.encode(), *credentials('registration')],
        )

    def read(self, n, deadline=None, error_map=None):
        buf = bytearray()
        default_errors = {
            27: 'Recorder assignment could not be verified.',
            29: (
                'No authenticated connection. Check TCP 6401 on the Mac network.'
                if not self.local
                else 'Recorder login failed.'
            ),
            31: 'Recorder declined the stream.',
            33: 'No new frames from the recorder.',
            35: 'Cloud relay detected. Video blocked by direct-only policy.',
        }
        if error_map:
            default_errors.update(error_map)
        while len(buf) < n:
            self.step()
            if self._ready_for_streams and not self._restart.empty():
                self._restart_helper_channels()
            if deadline is not None and time.monotonic() > deadline:
                raise Problem('Receiver timed out.')
            if not select.select([self.proc.stdout], [], [], 0.25)[0]:
                continue
            block = os.read(self.proc.stdout.fileno(), n - len(buf))
            if not block:
                code = self.proc.wait(timeout=2)
                raise Problem(default_errors.get(code, f'Receiver stopped (code {code}).'))
            buf.extend(block)
        return bytes(buf)

    def _cleanup_attempt(self):
        self._ready_for_streams = False
        self._open_channels.clear()
        self.link.clear()
        if self.broker:
            try:
                self.broker.close()
            except Exception:
                pass
            self.broker = None
        if self.listener:
            try:
                self.listener.close()
            except OSError:
                pass
            self.listener = None
        if self.proc:
            try:
                if self.proc.stdin and not self.proc.stdin.closed:
                    self.proc.stdin.write(b'QUIT\n')
                    self.proc.stdin.flush()
                    self.proc.stdin.close()
            except OSError:
                pass
            if self.proc.poll() is None:
                self.proc.terminate()
            try:
                self.proc.wait(timeout=2)
            except sp.TimeoutExpired:
                self.proc.kill()
            self.proc = None
        if self.container:
            sp.run(
                DOCKER + ['stop', '-t', '1', self.unit],
                stdout=sp.DEVNULL,
                stderr=sp.DEVNULL,
                timeout=12,
            )
            self.container = False
        if self.directory:
            try:
                self.shutdown_directory()
            finally:
                if self.directory.poll() is None:
                    self.directory.terminate()
                self.directory = None

    def _emit_frame(self, ch: int, kind: int, data: bytes) -> None:
        if not self.frame:
            return
        self.frame(ch, kind, data)

    def _start_relay_fallback(
        self,
        account: CloudAccount,
        sn: str,
        channels: list[tuple[int, int]],
        el_client: EasyLiveClient,
        decrypt_key: str = '',
        helper_cmd: list[str] | None = None,
    ):
        """Open user-approved cloud relay streams after direct P2P hole-punch failed."""
        self.status(f'Direct P2P blocked by NAT — switching {sn} to cloud relay…')
        try:
            urls = el_client.get_relay_urls(account, sn, channels)
        except EasyLiveError as exc:
            raise Problem(str(exc)) from exc
        if self.proc is None or self.proc.poll() is not None:
            cmd = helper_cmd or [str(ROOT / 'p2p_direct'), account.client_uuid, sn, '1']
            self.proc = sp.Popen(cmd, cwd=ROOT, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL, bufsize=0)
            if decrypt_key:
                self._send_helper(f'KEY {decrypt_key}')
        self._relay_mode = True
        self._ready_for_streams = True
        self._streams_ready()
        if self.on_transport:
            self.on_transport('RELAY')
        for ch, st in channels:
            url = urls.get((ch, st))
            if url:
                self._send_helper(f'RELAY {ch} {st} {url}')
                self._open_channels.add((ch, st))
        if not self._open_channels:
            raise Problem('Cloud relay returned no usable endpoints.')

    def run_easylive(
        self,
        account: CloudAccount,
        device_sn: str,
        preview: bool = False,
        channels: list[tuple[int, int]] | None = None,
        allow_relay: bool = False,
        decrypt_key: str = '',
        client: EasyLiveClient | None = None,
        ws_factory=None,
        helper_cmd: list[str] | None = None,
        hole_timeout: float = 18.0,
    ):
        """Manage an EasyLive P2P V3 session: direct hole-punch first, optional relay fallback."""
        self.local = False
        self.off = False
        self._relay_mode = False
        self._open_channels.clear()
        self._ready_for_streams = False
        if channels:
            self._desired_channels = list(dict.fromkeys((int(c), int(s)) for c, s in channels if int(c) >= 1))
        try:
            if not account or not account.authenticated:
                raise Problem('Sign in to EasyLive first.')
            sn = (device_sn or '').strip()
            if not sn:
                raise Problem('Select a synced recorder first.')
            if not account.relay_web:
                raise Problem('EasyLive account session has no P2P broker endpoint.')

            el_client = client or EasyLiveClient()
            self._el_account = account
            self._el_sn = sn
            self._el_client = el_client

            if account.mqtt_web:
                self.status(f'Checking {sn} status on EasyLive…')
                try:
                    online = el_client.device_online(account, sn)
                except EasyLiveError as exc:
                    raise Problem(str(exc)) from exc
                if not online:
                    raise Problem(f'Recorder {sn} is offline in EasyLive.')
            self.step()

            self.status(f'Opening signaling broker for {sn}…')
            url = broker_ws_url(account.relay_web, sn, account.client_uuid)
            if ws_factory is not None:
                ws = ws_factory(url)
            else:
                ws = BrokerWebSocket(url, ssl_context=build_ssl_context(country_abbr=account.country.abbr))
            try:
                ws.connect()
            except EasyLiveError as exc:
                raise Problem(str(exc)) from exc
            self.broker = ws
            self.step()

            cmd = helper_cmd or [str(ROOT / 'p2p_direct'), account.client_uuid, sn, '1' if allow_relay else '0']
            self.proc = sp.Popen(cmd, cwd=ROOT, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL, bufsize=0)
            if decrypt_key:
                self._send_helper(f'KEY {decrypt_key}')

            state = {'session': '', 'relay_used': False, 'broker_error': ''}

            def broker_reader() -> None:
                while not self.stop.is_set() and not self.off:
                    b = self.broker
                    if not b or b.closed:
                        break
                    text = b.recv_text(timeout=0.35)
                    if text is None:
                        continue
                    try:
                        msg = json.loads(text)
                    except ValueError:
                        continue
                    method = msg.get('method')
                    param = msg.get('param') or {}
                    if method == 'startP2P':
                        p2p_session = str(param.get('session') or '').strip()
                        p2p_token = str(param.get('token') or '').strip()
                        if not p2p_session or not p2p_token:
                            state['broker_error'] = 'EasyLive broker sent incomplete P2P credentials.'
                            return
                        state['session'] = p2p_session
                        self.status(f'Hole-punching direct P2P to {sn}…')
                        for nat in param.get('natserver') or []:
                            ip = str(nat.get('ip') or '').strip()
                            port = int(nat.get('port') or 0)
                            if ip and 0 < port <= 65535:
                                self._send_helper(f'NAT {ip} {port}')
                        self._send_helper(f'CONNECT {p2p_session} {p2p_token}')
                    elif method == 'p2pMessage':
                        desc = param.get('description')
                        if isinstance(desc, str) and desc:
                            self._send_helper('MSG ' + desc.encode('utf-8').hex())
                if not self.off and not self.stop.is_set() and not self.link.is_set():
                    if not state['broker_error']:
                        state['broker_error'] = 'EasyLive broker closed before direct P2P connected.'

            threading.Thread(target=broker_reader, daemon=True).start()

            connect_deadline = time.monotonic() + hole_timeout
            started = False
            p2p_errors = {
                29: 'Direct P2P hole punch failed. No relay was used.',
                30: 'Direct-only check failed before opening video.',
                31: 'Recorder declined the direct P2P stream.',
                33: 'No new frames arrived over the P2P link.',
                35: 'Cloud relay detected. Video blocked by direct-only policy.',
            }

            def try_fallback_or_raise(reason: str) -> bool:
                if self.broker and not self.broker.closed:
                    try:
                        self.broker.send_json({'method': 'finishP2P', 'param': {'result': 0, 'useProxy': 1 if allow_relay else 0}})
                    except Exception:
                        pass
                self.close_broker()
                if not allow_relay:
                    raise Problem(reason)
                if not preview:
                    raise Problem(f'{reason} Relay fallback is enabled for live view.')
                state['relay_used'] = True
                if not permitted(False, account.authenticated, False, self.off, preview, relay_used=True, allow_relay=True):
                    raise Problem('Cloud relay blocked by policy.')
                self._start_relay_fallback(account, sn, list(self._desired_channels), el_client, decrypt_key, helper_cmd)
                return True

            while True:
                if state['broker_error'] and not started:
                    if try_fallback_or_raise(state['broker_error']):
                        started = True
                        continue
                try:
                    ch, kind, n = struct.unpack(
                        '!III',
                        self.read(12, None if started else connect_deadline, error_map=p2p_errors),
                    )
                except Problem as exc:
                    if not started and allow_relay and preview and 'timed out' in str(exc).lower():
                        if try_fallback_or_raise('Direct P2P hole punch timed out.'):
                            started = True
                            continue
                    raise

                if kind == 103:
                    if not 0 < n <= 1048576:
                        raise Problem('Invalid P2P signaling message size.')
                    payload = self.read(n, connect_deadline, error_map=p2p_errors).decode('utf-8', errors='replace')
                    if self.broker and not self.broker.closed:
                        try:
                            self.broker.send_json(
                                {
                                    'method': 'p2pMessage',
                                    'param': {'description': payload, 'session': state['session']},
                                }
                            )
                        except EasyLiveError as exc:
                            raise Problem(str(exc)) from exc
                    continue
                if kind == 105:
                    state['relay_used'] = True
                    if not allow_relay:
                        raise Problem('Cloud relay detected. Video blocked by direct-only policy.')
                    if self.on_transport:
                        self.on_transport('RELAY')
                    continue
                if kind == 106:
                    if not started and try_fallback_or_raise('Direct P2P hole punch failed. No relay was used.'):
                        started = True
                        continue
                    raise Problem('P2P connection lost.')
                if kind == 104:
                    if self.on_transport and not state['relay_used']:
                        self.on_transport('DIRECT')
                    continue
                if kind == 102:
                    if started:
                        continue
                    self.link.set()
                    if self.broker and not self.broker.closed:
                        try:
                            self.broker.send_json({'method': 'finishP2P', 'param': {'result': 1, 'useProxy': 0}})
                        except Exception:
                            pass
                    self.close_broker()
                    self.step()
                    if not preview:
                        self._send_helper('QUIT')
                        return f'EasyLive direct P2P verified ({sn}). No video requested.'
                    if not permitted(
                        False,
                        account.authenticated,
                        self.link.is_set(),
                        self.off,
                        preview,
                        relay_used=state['relay_used'],
                        allow_relay=allow_relay,
                    ):
                        raise Problem('Direct P2P link unavailable. Video blocked.')
                    if self.on_transport:
                        self.on_transport('DIRECT')
                    self.status(f'Direct P2P connected ({sn}). Opening streams…')
                    self._ready_for_streams = True
                    self._streams_ready()
                    self._apply_channel_diff()
                    started = True
                    continue
                if not started or kind not in (1, 23, 41) or not 0 < n <= 8388608:
                    raise Problem('Invalid frame or EasyLive session state.')
                if not allow_relay and (not self.link.is_set() or not self.off or state['relay_used']):
                    raise Problem('Direct P2P policy violated. Video stopped.')
                self._emit_frame(ch or 1, kind, self.read(n, None, error_map=p2p_errors))
        finally:
            self._cleanup_attempt()

    def run_rtsp(self, url: str, preview: bool = True):
        """Stream an RTSP / direct media URL using PyAV (H.264, HEVC, MJPEG)."""
        import av

        self.local = True
        self.off = True
        clean = (url or '').strip()
        if not clean:
            raise Problem('Enter an RTSP or stream URL.')
        self.status('Opening RTSP stream…')
        container = av.open(
            clean,
            options={'rtsp_transport': 'tcp', 'stimeout': '8000000'},
            timeout=10.0,
        )
        try:
            video = next((s for s in container.streams if s.type == 'video'), None)
            if video is None:
                raise Problem('RTSP source has no video stream.')
            codec_map = {'h264': 1, 'hevc': 23, 'h265': 23, 'mjpeg': 41}
            kind = codec_map.get((video.codec_context.name or '').lower(), 1)
            if not preview:
                return f'RTSP stream verified ({video.codec_context.name}).'
            if self.on_transport:
                self.on_transport('DIRECT')
            self._streams_ready()
            extradata = video.codec_context.extradata
            if extradata and (extradata.startswith(b'\x00\x00\x01') or extradata.startswith(b'\x00\x00\x00\x01')):
                self._emit_frame(1, kind, bytes(extradata))
            for packet in container.demux(video):
                self.step()
                if packet.size <= 0:
                    continue
                self._emit_frame(1, kind, bytes(packet))
        finally:
            container.close()

    def run(
        self,
        local=False,
        preview=False,
        cloud_account=None,
        device_sn=None,
        client=None,
        channels: list[tuple[int, int]] | None = None,
        allow_relay: bool = False,
        decrypt_key: str = '',
        lan_host: str = LAN,
        lan_port: int = 3000,
        lan_user: str = '',
        lan_pass: str = '',
    ):
        if cloud_account is not None:
            return self.run_easylive(
                cloud_account,
                device_sn,
                preview=preview,
                channels=channels,
                allow_relay=allow_relay,
                decrypt_key=decrypt_key,
                client=client,
            )
        self.local = local
        self.off = False
        self._open_channels.clear()
        self._ready_for_streams = False
        if channels:
            self._desired_channels = list(dict.fromkeys((int(c), int(s)) for c, s in channels if int(c) >= 1))
        try:
            cmd, values = self.setup(local, lan_host=lan_host, lan_port=lan_port, lan_user=lan_user, lan_pass=lan_pass)
            self.step()
            self.proc = sp.Popen(cmd, cwd=ROOT, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.DEVNULL, bufsize=0)
            self.proc.stdin.write(b'\n'.join(values) + b'\n')
            self.proc.stdin.flush()
            connect_deadline = time.monotonic() + 48
            started = False
            while True:
                ch, kind, n = struct.unpack('!III', self.read(12, None if started else connect_deadline))
                if kind == 101 and not started:
                    self.status('Recorder found. Waiting for inbound TCP 6401…')
                    continue
                if kind == 107 and n == 4:
                    ch_num = struct.unpack('!I', self.read(4, connect_deadline))[0]
                    if self.on_meta and ch_num > 0:
                        self.on_meta(int(ch_num))
                    continue
                if kind == 102 and not started:
                    if not local:
                        if not self.link.is_set():
                            raise Problem('No verified recorder socket. Video blocked.')
                        self.shutdown_directory()
                    self.step()
                    if not preview:
                        self._send_helper('QUIT')
                        return 'Login verified. No video requested.'
                    if not permitted(local, True, self.link.is_set(), self.off, preview):
                        raise Problem('Direct link unavailable.')
                    if self.on_transport:
                        self.on_transport('DIRECT')
                    self.status('Direct login verified. Opening streams…')
                    self._ready_for_streams = True
                    self._streams_ready()
                    self._apply_channel_diff()
                    started = True
                    continue
                if not started or kind not in (1, 23, 41) or not 0 < n <= 8388608:
                    raise Problem('Invalid frame or session state.')
                if not local and not self.link.is_set():
                    raise Problem('Direct connection ended.')
                self._emit_frame(ch or 1, kind, self.read(n, None))
        finally:
            self._cleanup_attempt()

    def p2pa_route(self, client, channel):
        return client.latest_route(self._a_slots.get((channel, 0)))

    def run_p2pa(self, source, preview, allow_relay, auto_reconnect):
        client, recorder = source.a_client, source.a_recorder
        if not client or not recorder or client.closed.is_set():
            raise Problem('Sign in to Easy7 P2P(A) again.')
        if not preview:
            return 'P2P(A) signed in. Recorder listed by Easy7.'
        if not client.can_play(allow_relay):
            raise Problem('P2P(A) blocked by direct-only policy. Sign in again with relay off.')
        if self.on_transport:
            self.on_transport('DIRECT ONLY' if client.direct_only else 'SDK')
        policy = 'direct only' if client.direct_only else 'relay possible'
        cameras = {c.number: c for c in recorder.cameras}
        slots = self._a_slots
        pending = set()
        next_sample = time.monotonic() + 0.5
        streams = {}
        retried = set()
        last_open = None
        previous = set()
        batch = set()
        warmup_until = 0.0
        retry_after = {}
        first_frame = threading.Lock()

        def receive(key, state, frame):
            if self.stop.is_set() or streams.get(key) is not state:
                return
            if frame is None:
                state.failed = True
                self._a_changed.set()
                return
            now = time.monotonic()
            if state.first_packet is None:
                state.first_packet = now
            state.deadline = now + A_IDLE_TIMEOUT
            if self.stream_ready_at is None:
                with first_frame:
                    if self.stream_ready_at is None:
                        self._streams_ready()
                        self._a_changed.set()
                        self.status(f'Easy7 P2P(A) · Receiving video · {policy}')
            self._emit_frame(key[0], 1, frame)

        def retire(key):
            streams.pop(key)
            client.stop(slots.pop(key))

        self.status(f'Easy7 P2P(A) · Connecting · {policy}')
        try:
            # A rapid switch can cancel the request before the SDK gets a
            # start immediately followed by a stop during its first callback.
            delay = client.switch_until - time.monotonic()
            if delay > 0 and self.stop.wait(delay):
                raise Stopped()
            while not self.stop.is_set():
                self._a_changed.clear()
                if client.closed.is_set():
                    raise Problem('P2P(A) helper stopped. Sign in again.')
                ordered = self._desired_channels
                desired = set(ordered)
                if desired != previous:
                    # Score each new group once. Cancelled pages, single opens,
                    # and retries do not count as successful grid starts.
                    batch = desired - slots.keys() - retry_after.keys()
                    if len(batch) < 2:
                        batch.clear()
                    previous = desired
                retried.intersection_update(desired)
                now = time.monotonic()
                if client.direct_only and any(client.latest_route(s) == 'RELAY' for s in slots.values()):
                    raise Problem('Easy7 reported a relay on a direct-only stream. Playback stopped.')
                for key in slots.keys() - desired:
                    retire(key)
                for key in retry_after.keys() - desired:
                    del retry_after[key]
                for key in self._restart_requests().intersection(slots):
                    retire(key)
                    batch.discard(key)
                    retried.add(key)
                    retry_after[key] = now + 0.5
                if batch:
                    slow = any(streams[k].slow_start(now) for k in batch if k in streams)
                    if slow or all(k in streams and streams[k].first_packet is not None for k in batch):
                        recorder.pacing.observe(clean=not slow)
                        batch.clear()
                # One unavailable camera must not restart every live stream on the recorder.
                for key in list(slots):
                    if streams[key].failed or now >= streams[key].deadline:
                        retire(key)
                        if not auto_reconnect and len(desired) == 1:
                            raise Problem('Easy7 could not open the P2P(A) stream.')
                        delay = 2 if key in retried else 0.5
                        retry_after[key] = now + delay if auto_reconnect else float('inf')
                        retried.add(key)
                        self.status(f'P2P(A) · Channel {key[0]} unavailable · {policy}')
                interval = recorder.pacing.interval
                for key in ordered:
                    if key in slots:
                        continue
                    # Re-read the latest grid between opens. A page change can
                    # cancel the rest of this batch without blocking the UI.
                    if self.stop.is_set() or (last_open is not None and now < last_open + interval):
                        break
                    # Let the first camera establish the recorder connection.
                    # Bound this wait so an offline first camera cannot block the grid.
                    if slots and self.stream_ready_at is None and now < warmup_until:
                        break
                    if retry_after.get(key, 0) > now:
                        continue
                    retry_after.pop(key, None)
                    ch, stream = key
                    if ch not in cameras:
                        raise Problem('This channel is absent from the Easy7 device list.')
                    fast_retry = auto_reconnect and key not in retried
                    timeout = A_START_TIMEOUT if fast_retry else A_IDLE_TIMEOUT
                    state = streams[key] = _AStream(now, now + timeout, lead=not slots)
                    if not slots:
                        warmup_until = now + A_WARMUP_LIMIT
                    slots[key] = client.play(
                        recorder.iot_id, cameras[ch], stream,
                        lambda frame, k=key, s=state: receive(k, s, frame), allow_relay)
                    last_open = time.monotonic()
                    break
                # AEx reports only the main player's current relay flag. Request
                # it asynchronously so changing tiles never waits for a reply.
                now = time.monotonic()
                if now >= next_sample:
                    if pending:
                        for slot in pending.intersection(slots.values()):
                            client.sample_route(slot, refresh=False)
                        pending.clear()
                        next_sample = now + 1.6
                    else:
                        pending = {slot for (_, stream), slot in slots.items() if stream == 0}
                        for slot in pending:
                            client.sample_route(slot, refresh=True)
                        next_sample = now + 0.4
                delay = last_open + interval - time.monotonic() if last_open is not None else 0
                self._a_changed.wait(min(0.08, delay) if delay > 0 else 0.08)
            raise Stopped()
        except p2pa.AError as exc:
            raise Problem(str(exc)) from exc
        finally:
            streams.clear()
            for slot in slots.values():
                client.stop(slot)
            slots.clear()

    def run_source(
        self,
        source: SourceSpec,
        channels: list[tuple[int, int]] | None = None,
        preview: bool = True,
        allow_relay: bool = False,
        auto_reconnect: bool = True,
        client: EasyLiveClient | None = None,
    ):
        """Run any SourceSpec with optional auto-reconnect (no artificial duration limits)."""
        if channels:
            self._desired_channels = list(dict.fromkeys((int(c), int(s)) for c, s in channels if int(c) >= 1))
        backoff = 2.0
        while not self.stop.is_set():
            try:
                if source.kind == 'p2pa':
                    return self.run_p2pa(source, preview, allow_relay, auto_reconnect)
                if source.kind == 'easylive':
                    return self.run_easylive(
                        source.cloud_account,
                        source.device_sn,
                        preview=preview,
                        channels=list(self._desired_channels),
                        allow_relay=allow_relay,
                        decrypt_key=source.decrypt_key,
                        client=client,
                    )
                if source.kind == 'lan':
                    return self.run(
                        local=True,
                        preview=preview,
                        channels=list(self._desired_channels),
                        lan_host=source.host,
                        lan_port=source.port,
                        lan_user=source.username,
                        lan_pass=source.password,
                    )
                if source.kind == 'remote':
                    return self.run(
                        local=False,
                        preview=preview,
                        channels=list(self._desired_channels),
                    )
                if source.kind == 'rtsp':
                    return self.run_rtsp(source.url, preview=preview)
                raise Problem(f'Unknown source kind: {source.kind}')
            except Stopped:
                raise
            except Problem as exc:
                msg = str(exc)
                if (
                    not preview
                    or not auto_reconnect
                    or 'blocked by direct-only policy' in msg.lower()
                    or 'sign in' in msg.lower()
                ):
                    raise
                self.stream_ready_at = None
                self.retrying = True
                self.status(f'{msg} Reconnecting in {int(backoff)}s…')
                if self.stop.wait(backoff):
                    raise Stopped()
                backoff = min(backoff * 1.6, 10.0)
            except Exception as exc:
                if not preview or not auto_reconnect:
                    raise Problem(str(exc) or 'Connection lost.') from exc
                self.stream_ready_at = None
                self.retrying = True
                self.status(f'Connection interrupted. Reconnecting in {int(backoff)}s…')
                if self.stop.wait(backoff):
                    raise Stopped()
                backoff = min(backoff * 1.6, 10.0)


if __name__ == '__main__':
    try:
        print(Session(lambda s: print(s, flush=True), None).run())
    except Problem as error:
        print(error)
        raise SystemExit(1)
