import base64
from fractions import Fraction
import hashlib
from http.server import BaseHTTPRequestHandler, HTTPServer
from itertools import product
import json
import os
from pathlib import Path
import socket
import ssl
import struct
import subprocess as sp
import sys
import tempfile
import threading

os.environ['QT_QPA_PLATFORM'] = 'offscreen'

import av
from easylive import (
    APP_CN,
    APP_INTL,
    BrokerWebSocket,
    CloudAccount,
    CloudDevice,
    Country,
    EasyLiveClient,
    EasyLiveError,
    WS_GUID,
    build_login_body,
    build_ssl_context,
    load_countries,
    parse_devices,
    sign_headers,
)
from session import Problem, ROOT, Session, SourceSpec, permitted
from viewer import AddSourceDialog, Decoder, EasyLiveDialog, QApplication, TileRecorder, Window


def verify_signature(headers: dict[str, str], body: bytes, app_secret: str) -> bool:
    h = {k.lower(): v for k, v in headers.items()}
    md5 = hashlib.md5(body).hexdigest()
    raw = (
        f"Content={md5}"
        f"&AppSecret={app_secret}"
        f"&Timestamp={h['api-timestamp']}"
        f"&Nonce={h['api-nonce']}"
        f"&AppKey={h['api-appkey']}"
    )
    if h.get('api-token'):
        raw += f"&Token={h['api-token']}"
    expected = hashlib.sha256(raw.encode('utf-8')).hexdigest()
    return h.get('api-sign') == expected


def test_policy_matrix():
    for local, auth, peer, off, video, relay, allow_relay in product([False, True], repeat=7):
        result = permitted(local, auth, peer, off, video, relay_used=relay, allow_relay=allow_relay)
        if not video or not auth:
            assert not result, (local, auth, peer, off, video, relay, allow_relay)
        elif relay:
            assert result is bool(allow_relay), (local, auth, peer, off, video, relay, allow_relay)
        elif not local and (not peer or not off):
            assert not result, (local, auth, peer, off, video, relay, allow_relay)
        else:
            assert result, (local, auth, peer, off, video, relay, allow_relay)
    print('128 direct-first + opt-in relay policy cases ok')


def test_easylive_protocol_primitives():
    body = b'{}'
    h1 = sign_headers(body, APP_INTL[0], APP_INTL[1], 'uuid-1', timestamp='1700000000000', nonce='42')
    assert verify_signature(h1, body, APP_INTL[1])
    assert 'API-Token' not in h1
    h2 = sign_headers(body, APP_INTL[0], APP_INTL[1], 'uuid-1', token='tok-abc', timestamp='1700000000000', nonce='42')
    assert verify_signature(h2, body, APP_INTL[1])
    assert h2['API-Token'] == 'tok-abc'
    assert h1['API-Sign'] != h2['API-Sign']

    th = Country('Thailand', 'TH', 'THA', '66', 7, 'sg-api.myviewcloud.com')
    login_th = build_login_body('user@example.com', 's3cret', th, 'uuid-1', APP_INTL[2])
    assert login_th['sCaption'] == 'user@example.com'
    assert login_th['password'] == hashlib.md5(b's3cret').hexdigest()
    assert login_th['soft_type'] == 101
    assert login_th['areaCode'] == '7'
    assert login_th['domainAbbreviation'] == 'TH'
    assert login_th['phoneLocationCode'] == '66'

    cn = Country('China', 'CN', 'CHN', '86', 1, 'cnapi.myviewcloud.com')
    login_cn = build_login_body('13800000000', 'pw', cn, 'uuid-2', APP_CN[2])
    assert login_cn['soft_type'] == 100
    assert login_cn['phoneLocationCode'] == ''

    devs = parse_devices(
        [
            {
                'id': '1',
                'sn': 'TD123456',
                'caption': 'NVR',
                'password': 'should-not-expose',
                'channelCount': 20,
                'channelList': [
                    {'channelNo': 1, 'caption': 'Front Gate'},
                    {'channelNo': 2, 'caption': 'Garage'},
                ],
            }
        ]
    )
    assert len(devs) == 1 and devs[0].sn == 'TD123456' and devs[0].channel_count == 20
    assert not hasattr(devs[0], 'password')
    assert devs[0].resolved_channels() == [(1, 'Front Gate'), (2, 'Garage')]

    # Real EasyLive getHostListEx returns 0-based channelList num (0, 1, 2, ...)
    devs_zero = parse_devices(
        [
            {
                'id': '2',
                'sn': 'TD654321',
                'caption': 'ZeroBased NVR',
                'channelCount': 3,
                'channelList': [
                    {'num': 0, 'caption': 'Channel 1'},
                    {'num': 1, 'caption': 'Channel 2'},
                    {'num': 2, 'caption': 'Channel 3'},
                ],
            }
        ]
    )
    assert devs_zero[0].resolved_channels() == [(1, 'Channel 1'), (2, 'Channel 2'), (3, 'Channel 3')]

    countries = load_countries()
    by_abbr = {c.abbr: c for c in countries}
    assert len(countries) >= 200
    assert by_abbr['TH'].api_domain == 'sg-api.myviewcloud.com' and by_abbr['TH'].area_type == 7
    assert by_abbr['SG'].api_domain == 'sg-api.myviewcloud.com' and by_abbr['SG'].area_type == 7
    assert by_abbr['US'].api_domain == 'us-api.myviewcloud.com' and by_abbr['US'].area_type == 2

    ctx = build_ssl_context()
    assert ctx.verify_mode == ssl.CERT_REQUIRED and ctx.check_hostname is True
    ctx_tm = build_ssl_context(country_abbr='TM')
    assert ctx_tm.verify_mode == ssl.CERT_REQUIRED
    print('EasyLive protocol primitives and mTLS certs ok')


def start_mock_cloud_server(online_flag=True):
    calls: list[str] = []
    server_holder: list[HTTPServer] = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, format, *args):
            pass

        def do_POST(self):
            length = int(self.headers.get('Content-Length', '0'))
            body = self.rfile.read(length)
            hdrs = {k.lower(): v for k, v in self.headers.items()}
            assert verify_signature(hdrs, body, APP_INTL[1]), f'Bad signature on {self.path}'
            data = json.loads(body.decode('utf-8'))
            calls.append(self.path)
            host_port = f'127.0.0.1:{server_holder[0].server_port}'

            if self.path == '/p2ppro/rest/system/getAreaConfigList':
                resp = {
                    'ret': 0,
                    'message': 'success',
                    'content': {
                        'areaList': [
                            {'type': 7, 'p2pWebDomain': host_port, 'abbreviations': '["TH","SG"]'}
                        ]
                    },
                }
            elif self.path == '/p2ppro/rest/user/login':
                if data.get('password') == hashlib.md5(b'good-pass').hexdigest():
                    resp = {
                        'ret': 0,
                        'message': 'success',
                        'content': {
                            'loginId': 'login-99',
                            'token': 'session-tok-123',
                            'SId': 'user-77',
                            'SCaption': data['sCaption'],
                        },
                    }
                else:
                    resp = {'ret': 1002, 'message': 'Invalid username or password'}
            elif self.path == '/p2ppro/rest/client/registerClient':
                assert 'api-token' not in hdrs, 'registerClient must not send API-Token (server returns 101 invalid param)'
                resp = {
                    'ret': 0,
                    'message': 'success',
                    'content': {'relayWeb': host_port, 'mqttWeb': host_port},
                }
            elif self.path == '/p2ppro/rest/client/confirmClientSecret':
                assert 'api-token' not in hdrs, 'confirmClientSecret must not send API-Token'
                resp = {'ret': 0, 'message': 'success', 'content': {}}
            elif self.path == '/p2ppro/rest/device/getHostListEx':
                assert hdrs.get('api-token') == 'session-tok-123'
                assert data == {'loginId': 'login-99', 'userId': 'user-77'}
                resp = {
                    'ret': 0,
                    'message': 'success',
                    'content': [
                        {
                            'id': 'dev-1',
                            'sn': 'TC-R3120-SN01',
                            'caption': 'Home NVR',
                            'connType': 'P2PV3',
                            'channelCount': 20,
                        },
                        {
                            'id': 'dev-2',
                            'sn': 'TC-OFFICE-SN02',
                            'caption': 'Office NVR',
                            'connType': 'P2PV3',
                            'channelCount': 8,
                        },
                    ],
                }
            elif self.path == '/mqttweb/rest/mqtt/getDeviceStatus':
                assert hdrs.get('api-token') == 'session-tok-123'
                resp = {'ret': 0, 'message': 'success', 'content': {'stat': 1 if online_flag else 0}}
            elif self.path == '/relayweb/rest/vision/play':
                assert hdrs.get('api-token') == 'session-tok-123'
                sn = data.get('sn', '')
                out_params = []
                for p in data.get('params') or []:
                    ch = int(p['channel'])
                    st = int(p['stream'])
                    out_params.append(
                        {
                            'channel': ch,
                            'stream': st,
                            'endpoint': f'rtmp://127.0.0.1/live/{sn}_ch{ch}_s{st}',
                            'duration': 300,
                            'errorCode': 0,
                        }
                    )
                resp = {'ret': 0, 'message': 'success', 'content': {'params': out_params}}
            elif self.path == '/p2ppro/rest/user/logOut':
                assert hdrs.get('api-token') == 'session-tok-123'
                resp = {'ret': 0, 'message': 'success'}
            else:
                resp = {'ret': 404, 'message': 'not found'}

            raw = json.dumps(resp).encode('utf-8')
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

    srv = HTTPServer(('127.0.0.1', 0), Handler)
    server_holder.append(srv)
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()
    return srv, calls


def test_mock_cloud_login_relay_and_logout():
    srv, calls = start_mock_cloud_server(online_flag=True)
    try:
        host = f'127.0.0.1:{srv.server_port}'
        client = EasyLiveClient(scheme='http')
        th = Country('Thailand', 'TH', 'THA', '66', 7, host)

        # Bad password must fail cleanly
        try:
            client.login('alice@example.com', 'wrong-pass', th)
            raise AssertionError('Expected EasyLiveError on bad password')
        except EasyLiveError as exc:
            assert 'Invalid' in str(exc)

        acct = client.login('alice@example.com', 'good-pass', th)
        assert acct.authenticated
        assert acct.token == 'session-tok-123'
        assert acct.relay_web == host and acct.mqtt_web == host
        assert len(acct.devices) == 2
        assert acct.devices[0].sn == 'TC-R3120-SN01'
        assert acct.devices[0].online is True

        # Relay endpoint lookup
        urls = client.get_relay_urls(acct, 'TC-R3120-SN01', [(1, 1), (2, 0)])
        assert urls[(1, 1)] == 'rtmp://127.0.0.1/live/TC-R3120-SN01_ch1_s1'
        assert urls[(2, 0)] == 'rtmp://127.0.0.1/live/TC-R3120-SN01_ch2_s0'

        client.logout(acct)
        assert not acct.authenticated
        assert acct.token == ''
        assert '/p2ppro/rest/user/logOut' in calls
    finally:
        srv.shutdown()
        srv.server_close()
    print('Mock EasyLive REST login/sync/relay-lookup/logout ok')


def start_mock_ws_broker(received_msgs: list[dict]):
    srv_sock = socket.socket()
    srv_sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv_sock.bind(('127.0.0.1', 0))
    srv_sock.listen(1)
    port = srv_sock.getsockname()[1]

    def send_ws_text(conn, text: str):
        payload = text.encode('utf-8')
        hdr = bytearray([0x81])
        if len(payload) < 126:
            hdr.append(len(payload))
        else:
            hdr.append(126)
            hdr.extend(struct.pack('!H', len(payload)))
        conn.sendall(bytes(hdr) + payload)

    def read_ws_frame(conn):
        def rx(n):
            b = bytearray()
            while len(b) < n:
                c = conn.recv(n - len(b))
                if not c:
                    return None
                b.extend(c)
            return bytes(b)

        head = rx(2)
        if not head:
            return None, None
        opcode = head[0] & 0x0F
        masked = bool(head[1] & 0x80)
        length = head[1] & 0x7F
        if length == 126:
            length = struct.unpack('!H', rx(2))[0]
        mask = rx(4) if masked else b''
        data = rx(length) if length else b''
        if masked and data:
            data = bytes(b ^ mask[i & 3] for i, b in enumerate(data))
        return opcode, data

    def serve():
        with srv_sock:
            conn, _ = srv_sock.accept()
            with conn:
                req = b''
                while b'\r\n\r\n' not in req:
                    req += conn.recv(4096)
                key = ''
                for line in req.decode('latin-1').split('\r\n'):
                    if line.lower().startswith('sec-websocket-key:'):
                        key = line.split(':', 1)[1].strip()
                accept = base64.b64encode(hashlib.sha1((key + WS_GUID).encode()).digest()).decode()
                conn.sendall(
                    f'HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n'.encode()
                )
                send_ws_text(
                    conn,
                    json.dumps(
                        {
                            'method': 'startP2P',
                            'param': {
                                'session': 'sess-42',
                                'token': 'p2p-tok-99',
                                'natserver': [{'ip': '127.0.0.1', 'port': 3478}],
                            },
                        }
                    ),
                )
                send_ws_text(
                    conn,
                    json.dumps({'method': 'p2pMessage', 'param': {'description': 'peer-ice-candidate'}}),
                )
                while True:
                    op, data = read_ws_frame(conn)
                    if op is None or op == 0x8:
                        break
                    if op == 0x1 and data:
                        received_msgs.append(json.loads(data.decode('utf-8')))

    threading.Thread(target=serve, daemon=True).start()
    return port


def encode_h264_sample() -> bytes:
    enc = av.CodecContext.create('libx264', 'w')
    enc.width = 320
    enc.height = 180
    enc.time_base = Fraction(1, 25)
    enc.pix_fmt = 'yuv420p'
    f = av.VideoFrame(320, 180, 'yuv420p')
    for plane in f.planes:
        plane.update(bytes([128]) * plane.buffer_size)
    pkts = []
    for i in range(6):
        f.pts = i
        pkts.extend(enc.encode(f))
    pkts.extend(enc.encode(None))
    return b''.join(bytes(p) for p in pkts)


def test_easylive_session_multichannel_direct_and_optin_relay():
    sample_h264 = encode_h264_sample()
    sample_hex = sample_h264.hex()

    # Fake helper speaking 12-byte !III protocol with multi-channel OPEN/CLOSE/RELAY
    helper_direct = f'''
import sys, struct
out = sys.stdout.buffer
sample = bytes.fromhex('{sample_hex}')
def emit(ch, t, b=b''):
    out.write(struct.pack('!III', ch, t, len(b)) + b); out.flush()
opened = 0
for line in sys.stdin:
    line = line.strip()
    if line.startswith('CONNECT '):
        emit(0, 103, b'client-ice-desc')
    elif line.startswith('MSG '):
        emit(0, 102)
        emit(0, 102)
    elif line.startswith('OPEN '):
        parts = line.split()
        ch = int(parts[1])
        emit(0, 104)
        emit(ch, 1, sample)
        opened += 1
        if opened >= 2:
            sys.exit(0)
    elif line == 'QUIT':
        sys.exit(0)
'''
    helper_relay_block = '''
import sys, struct
out = sys.stdout.buffer
def emit(ch, t, b=b''):
    out.write(struct.pack('!III', ch, t, len(b)) + b); out.flush()
for line in sys.stdin:
    if line.startswith('CONNECT '):
        emit(0, 105)
        sys.exit(35)
'''
    helper_hole_fail_then_relay = f'''
import sys, struct
out = sys.stdout.buffer
sample = bytes.fromhex('{sample_hex}')
def emit(ch, t, b=b''):
    out.write(struct.pack('!III', ch, t, len(b)) + b); out.flush()
for line in sys.stdin:
    line = line.strip()
    if line.startswith('CONNECT '):
        emit(0, 106)
    elif line.startswith('RELAY '):
        parts = line.split()
        ch = int(parts[1])
        assert parts[3].startswith('rtmp://')
        emit(ch, 1, sample)
        sys.exit(0)
    elif line == 'QUIT':
        sys.exit(0)
'''
    th = Country('Thailand', 'TH', 'THA', '66', 7, '127.0.0.1')

    # 1. Direct P2P Test Login (preview=False)
    broker_msgs: list[dict] = []
    ws_port = start_mock_ws_broker(broker_msgs)
    acct = CloudAccount('alice', th, 'l1', 'u1', 'session-tok-123', '127.0.0.1', f'127.0.0.1:{ws_port}', '', 'cli-uuid-1')
    sess = Session(lambda s: None, lambda ch, k, d: None)
    msg = sess.run_easylive(
        acct,
        'TC-R3120-SN01',
        preview=False,
        ws_factory=lambda _u: BrokerWebSocket(f'ws://127.0.0.1:{ws_port}/relayweb/rest/p2p/broker/req?sn=TC-R3120-SN01&clientid=cli-uuid-1'),
        helper_cmd=[sys.executable, '-u', '-c', helper_direct],
    )
    assert 'verified' in msg.lower() and sess.off is True
    assert any(m.get('method') == 'p2pMessage' for m in broker_msgs)
    assert any(m.get('method') == 'finishP2P' and m['param']['useProxy'] == 0 for m in broker_msgs)

    # 2. Direct P2P Multi-channel View Live (channels 1 & 4 simultaneously)
    broker_msgs2: list[dict] = []
    ws_port2 = start_mock_ws_broker(broker_msgs2)
    received_frames = []
    transports = []
    sess2 = Session(
        lambda s: None,
        lambda ch, k, d: received_frames.append((ch, k, d)),
        on_transport=lambda tr: transports.append(tr),
    )
    try:
        sess2.run_easylive(
            acct,
            'TC-R3120-SN01',
            preview=True,
            channels=[(1, 1), (4, 0)],
            allow_relay=False,
            ws_factory=lambda _u: BrokerWebSocket(f'ws://127.0.0.1:{ws_port2}/relayweb/rest/p2p/broker/req?sn=TC-R3120-SN01&clientid=cli-uuid-1'),
            helper_cmd=[sys.executable, '-u', '-c', helper_direct],
        )
    except Problem:
        pass
    assert sorted(ch for ch, _, _ in received_frames) == [1, 4]
    assert 'DIRECT' in transports and 'RELAY' not in transports
    assert sess2.off is True

    # 3. Relay detected MUST fail closed when allow_relay=False
    broker_msgs3: list[dict] = []
    ws_port3 = start_mock_ws_broker(broker_msgs3)
    relay_frames = []
    sess3 = Session(lambda s: None, lambda ch, k, d: relay_frames.append((ch, k, d)))
    try:
        sess3.run_easylive(
            acct,
            'TC-R3120-SN01',
            preview=True,
            allow_relay=False,
            ws_factory=lambda _u: BrokerWebSocket(f'ws://127.0.0.1:{ws_port3}/relayweb/rest/p2p/broker/req?sn=TC-R3120-SN01&clientid=cli-uuid-1'),
            helper_cmd=[sys.executable, '-u', '-c', helper_relay_block],
        )
        raise AssertionError('Expected Problem on relay detection when allow_relay=False')
    except Problem as exc:
        assert 'relay' in str(exc).lower()
    assert not relay_frames

    # 4. Opt-in relay fallback (allow_relay=True) recovers seamlessly after hole-punch failure
    srv, _ = start_mock_cloud_server(online_flag=True)
    try:
        http_host = f'127.0.0.1:{srv.server_port}'
        el_client = EasyLiveClient(scheme='http')
        broker_msgs4: list[dict] = []
        ws_port4 = start_mock_ws_broker(broker_msgs4)
        acct_relay = CloudAccount('alice', th, 'l1', 'u1', 'session-tok-123', http_host, http_host, '', 'cli-uuid-1')
        fb_frames = []
        fb_transports = []
        sess4 = Session(
            lambda s: None,
            lambda ch, k, d: fb_frames.append((ch, k, d)),
            on_transport=lambda tr: fb_transports.append(tr),
        )
        try:
            sess4.run_easylive(
                acct_relay,
                'TC-R3120-SN01',
                preview=True,
                channels=[(2, 1)],
                allow_relay=True,
                client=el_client,
                ws_factory=lambda _u: BrokerWebSocket(f'ws://127.0.0.1:{ws_port4}/relayweb/rest/p2p/broker/req?sn=TC-R3120-SN01&clientid=cli-uuid-1'),
                helper_cmd=[sys.executable, '-u', '-c', helper_hole_fail_then_relay],
            )
        except Problem:
            pass
        assert len(fb_frames) == 1 and fb_frames[0][0] == 2
        assert 'RELAY' in fb_transports
    finally:
        srv.shutdown()
        srv.server_close()

    print('EasyLive multi-channel direct, fail-closed relay block, and opt-in relay fallback ok')


def test_native_helpers():
    sp.run([str(ROOT / 'direct'), '--check'], cwd=ROOT, check=True)
    sp.run([str(ROOT / 'p2p_direct'), '--check'], cwd=ROOT, check=True)
    assert b'p2p_cli_force_key_frame' not in (ROOT / 'p2p_direct').read_bytes()
    print('Native helpers direct & p2p_direct --check ok')


def wait_for_recording(condition):
    from PySide6.QtTest import QTest

    for _ in range(300):
        if condition():
            return
        QTest.qWait(10)
    raise AssertionError('Timed out waiting for the recording writer')


def test_recording_integrity():
    from unittest.mock import MagicMock, patch
    import viewer as ui

    app = QApplication.instance() or QApplication([])

    def frame(width=128, height=96):
        return av.VideoFrame(width, height, 'yuv420p')

    def expect_failure(rec, message):
        for _ in range(2):
            try:
                rec.close()
            except Problem as exc:
                assert message in str(exc), exc
            else:
                raise AssertionError('Invalid recording was reported as saved')

    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'settings.json'):
        folder = Path(tmp)
        empty = TileRecorder(folder / 'empty.mp4')
        expect_failure(empty, 'No video frames')
        assert not empty.path.exists()
        original = folder / 'existing.mp4'
        original.write_bytes(b'previous clip')
        collision = TileRecorder(original)
        collision.write_frame(frame())
        expect_failure(collision, 'File exists')
        assert original.read_bytes() == b'previous clip'

        # Timing comes from frame receipt, even when several writes queue up.
        rec = TileRecorder(folder / 'timing.mp4')
        with patch.object(ui.time, 'monotonic', side_effect=[10.0, 10.001, 10.125, 10.625]):
            for width in [128, 128, 320, 128]:
                rec.write_frame(frame(width))
        with av.open(str(rec.close())) as saved:
            decoded = list(saved.decode(video=0))
        assert [f.time for f in decoded] == [0, 0.001, 0.125, 0.625]
        assert all(f.width == 128 and f.height == 96 for f in decoded)

        # Bound retained decoded frames even if the filesystem stops accepting writes.
        blocked, release = threading.Event(), threading.Event()
        encode = TileRecorder._encode

        def slow_encode(*args):
            blocked.set()
            assert release.wait(5)
            encode(*args)

        with patch.object(TileRecorder, '_encode', slow_encode):
            rec = TileRecorder(folder / 'slow.mp4')
            rec.write_frame(frame())
            assert blocked.wait(2)
            for _ in range(100):
                rec.write_frame(frame())
            assert len(rec._pending) == rec.MAX_PENDING
            release.set()
            expect_failure(rec, 'Encoding fell behind')
        with av.open(str(rec.path)) as saved:
            assert len(list(saved.decode(video=0))) == rec.MAX_PENDING + 1

        for stage in ('encode', 'mux', 'flush', 'close'):
            container = MagicMock()
            container.__enter__.return_value = container
            stream = container.add_stream.return_value
            failure = OSError(f'{stage}: disk full')
            stream.encode.side_effect = [[object()], []]
            if stage == 'encode':
                stream.encode.side_effect = failure
            elif stage == 'mux':
                container.mux.side_effect = failure
            elif stage == 'flush':
                stream.encode.side_effect = [[], failure]
            else:
                container.__exit__.side_effect = failure
            with patch.object(ui.av, 'open', return_value=container):
                rec = TileRecorder(folder / f'{stage}.mp4')
                rec.write_frame(frame())
                expect_failure(rec, str(failure))
                assert not rec.path.exists() and container.__exit__.called

        w = Window()
        w.timer.stop()  # Drive painting explicitly in the playback assertions.
        w.show()
        app.processEvents()
        src = SourceSpec('mock', 'Camera', 'lan', host='test.invalid', channels=[(1, 'A'), (2, 'B')])
        w.add_source(src)
        tile = w.tiles[0]
        tile.assign(src, 1, 1)
        results = []
        tile.recording_result.connect(lambda path, error: results.append((path, error, threading.current_thread())))
        # A disk failure while decoding must clear REC without losing playback.
        tile.toggle_recording(original)
        enc = av.CodecContext.create('mjpeg', 'w')
        enc.width, enc.height = 128, 96
        enc.time_base = Fraction(1, 25)
        enc.pix_fmt = 'yuvj420p'
        pkt = bytes(enc.encode(frame().reformat(format=enc.pix_fmt))[0])
        for _ in range(3):
            tile.push_packet(41, pkt)
        wait_for_recording(lambda: len(results) == 1)
        assert results[0][1] and results[0][2] is threading.main_thread()
        assert not tile._recording and tile.rec_badge.isHidden() and tile.rec_btn.text() == 'Rec'
        assert 'Recording failed' in w.recording_error.text() and 'saved' not in w.hint.text()
        assert tile.paint_pending()
        tile.push_packet(41, pkt)
        assert tile.paint_pending()

        # Reassignment and terminal disconnect are implicit stops. The old
        # completion must never detach a new writer from the same tile.
        tile.toggle_recording(folder)
        tile.assign(src, 2, 1)
        started, path = tile.toggle_recording(folder)
        assert started
        wait_for_recording(lambda: len(results) == 2)
        assert 'No video frames' in results[1][1] and tile._recording
        tile.push_packet(41, pkt)
        w.sessions['mock'] = session = object()
        w._on_source_done('mock', session, 'Disconnected')
        wait_for_recording(lambda: len(results) == 3)
        assert results[2][:2] == (path, '') and 'Recording saved' in w.hint.text()
        assert path.is_file() and not tile._recording
        assert w.recording_error.isVisible() and 'No video frames' in w.recording_error.text()
        w.recording_error.linkActivated.emit('dismiss')
        assert w.recording_error.isHidden()

        # Quitting must wait for a blocked finalization without freezing Qt.
        blocked, release = threading.Event(), threading.Event()
        def delayed_encode(*args):
            encode(*args)
            blocked.set()
            assert release.wait(5)

        with patch.object(TileRecorder, '_encode', delayed_encode):
            _, path = tile.toggle_recording(folder)
            tile.push_packet(41, pkt)
            assert not w.close()
            assert blocked.wait(2) and w.isVisible()
            release.set()
            wait_for_recording(lambda: not w.isVisible())
        assert results[3][:2] == (path, '') and path.is_file()
    print('MP4 timing, failed writes/finalization, automatic stops and nonblocking quit ok')


def test_decoders_recording_and_multisource_grid_ui():
    import viewer as viewer_mod

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        old_settings = viewer_mod.SETTINGS_FILE
        viewer_mod.SETTINGS_FILE = tmp_dir / 'test_settings.json'
        try:
            w = Window()
            w.show()
            app.processEvents()

            # Add multiple distinct sources (2 EasyLive recorders + extra LAN + RTSP)
            th = Country('Thailand', 'TH', 'THA', '66', 7, 'sg-api.myviewcloud.com')
            acct = CloudAccount(
                'alice@example.com',
                th,
                'l1',
                'u1',
                'tok',
                'sg-api.myviewcloud.com',
                'sg-relay.myviewcloud.com',
                'sg-mqtt.myviewcloud.com',
                'uuid-ui',
                devices=[
                    CloudDevice('d1', 'SN-HOME', 'Home NVR', channel_count=16),
                    CloudDevice('d2', 'SN-OFFICE', 'Office NVR', channel_count=8),
                ],
            )
            added = w.sync_easylive_account(acct)
            assert len(added) == 2

            lan2 = SourceSpec('lan-warehouse', 'Warehouse NVR', 'lan', host='192.168.10.50', port=3000, channels=[(1, 'Bay 1'), (2, 'Bay 2')])
            rtsp1 = SourceSpec('rtsp-front', 'Front Door Cam', 'rtsp', url='rtsp://192.168.10.60:554/stream1', channels=[(1, 'Stream 01')])
            w.add_source(lan2, save=False)
            w.add_source(rtsp1, save=False)

            # Mix 4 different sources into the 2x2 grid simultaneously!
            w.set_grid_size(4)
            w.assign_tile(0, 'easylive-SN-HOME', 1, 1, reconcile=False)
            w.assign_tile(1, 'easylive-SN-OFFICE', 3, 0, reconcile=False)
            w.assign_tile(2, 'lan-warehouse', 2, 1, reconcile=False)
            w.assign_tile(3, 'rtsp-front', 1, 1, reconcile=False)

            desired = w._desired_channels_by_source()
            assert desired == {
                'easylive-SN-HOME': [(1, 1)],
                'easylive-SN-OFFICE': [(3, 0)],
                'lan-warehouse': [(2, 1)],
                'rtsp-front': [(1, 1)],
            }

            # Verify every preset layout tiles its full rows x cols grid with zero gaps and zero overlaps
            for key, spec in viewer_mod.GRID_PRESETS.items():
                covered = set()
                for r, c, rs, cs in spec.cells:
                    for dr in range(rs):
                        for dc in range(cs):
                            cell = (r + dr, c + dc)
                            assert cell not in covered, f'Overlap in layout {key}: {cell}'
                            covered.add(cell)
                assert covered == {(r, c) for r in range(spec.rows) for c in range(spec.cols)}, f'Gap in layout {key}'

            # Test auto-expanding grid when adding a 5th channel while 2x2 is full (4 -> 6)
            slot = w.add_channel_to_grid('easylive-SN-HOME', 5, 1, auto_connect=False)
            assert w.grid_size == 6 and slot == 4
            assert w.tiles[4].assignment.source_id == 'easylive-SN-HOME' and w.tiles[4].assignment.channel == 5

            # Test 12-tile non-square (4x3), 12-tile featured (1+11), 20-tile (5x4), and custom (6x2)
            w.set_grid_size(12)
            assert w.current_layout.key == '4x3' and w.grid_size == 12
            assert sum(1 for t in w.tiles if t.isVisible()) == 12

            w.set_grid_layout('1+11')
            assert w.current_layout.key == '1+11' and w.grid_size == 12
            assert sum(1 for t in w.tiles if t.isVisible()) == 12

            w.set_grid_layout('5x4')
            assert w.grid_size == 20 and len(w.tiles) >= 20
            assert sum(1 for t in w.tiles if t.isVisible()) == 20

            w.set_grid_layout('6x2')
            assert w.current_layout.cols == 6 and w.current_layout.rows == 2 and w.grid_size == 12
            assert sum(1 for t in w.tiles if t.isVisible()) == 12

            # Test double-click maximize & restore
            w.set_grid_size(4)
            w.toggle_maximize(1)
            assert w.maximized_tile == 1
            assert w.tiles[1].isVisible() and not w.tiles[0].isVisible()
            w.toggle_maximize(1)
            assert w.maximized_tile is None
            assert w.tiles[0].isVisible() and w.tiles[1].isVisible()

            # Test fill_grid_from_source + paging across 16+ channels
            w.set_grid_size(4)
            w.fill_grid_from_source('easylive-SN-HOME', start_ch=1, auto_connect=False)
            assert [w.tiles[i].assignment.channel for i in range(4)] == [1, 2, 3, 4]
            w.step_page(1)
            assert [w.tiles[i].assignment.channel for i in range(4)] == [5, 6, 7, 8]

            # Test multi-source grid Auto-Rotate (patrol tour) across 2 sources (16 + 8 = 24 ch in 12-tile 4x3 grid)
            w.set_grid_size(12)
            w.assign_tile(0, 'easylive-SN-HOME', 1, 1, reconcile=False)
            w.assign_tile(1, 'easylive-SN-OFFICE', 1, 1, reconcile=False)
            w.set_rotate_interval(5, save=False)
            w.set_rotate_scope('active', save=False)
            w.set_auto_rotate(True)
            assert w.auto_rotate and w.rotate_timer.isActive()
            # Step 1: advances from offset 0 -> 12 (Home Ch 13-16 + Office Ch 1-8)
            assert w.rotate_step() is True
            assert [(w.tiles[i].assignment.source_id, w.tiles[i].assignment.channel) for i in range(12)] == [
                ('easylive-SN-HOME', 13),
                ('easylive-SN-HOME', 14),
                ('easylive-SN-HOME', 15),
                ('easylive-SN-HOME', 16),
                ('easylive-SN-OFFICE', 1),
                ('easylive-SN-OFFICE', 2),
                ('easylive-SN-OFFICE', 3),
                ('easylive-SN-OFFICE', 4),
                ('easylive-SN-OFFICE', 5),
                ('easylive-SN-OFFICE', 6),
                ('easylive-SN-OFFICE', 7),
                ('easylive-SN-OFFICE', 8),
            ]
            # Pause while maximized
            w.toggle_maximize(0)
            assert w.rotate_step() is False
            w.toggle_maximize(0)
            # Step 2: wraps cleanly back to offset 0 (Home Ch 1-12)
            assert w.rotate_step() is True
            assert [(w.tiles[i].assignment.source_id, w.tiles[i].assignment.channel) for i in range(4)] == [
                ('easylive-SN-HOME', 1),
                ('easylive-SN-HOME', 2),
                ('easylive-SN-HOME', 3),
                ('easylive-SN-HOME', 4),
            ]
            w.set_auto_rotate(False)
            assert not w.rotate_timer.isActive()
            w.set_grid_size(4)

            # Test H.264 / HEVC / MJPEG decoding + Tile painting + Snapshot PNG + MP4 Recording
            for idx, (kind, codec) in enumerate([(1, 'libx264'), (23, 'libx265'), (41, 'mjpeg')]):
                enc = av.CodecContext.create(codec, 'w')
                enc.width = 320
                enc.height = 180
                enc.time_base = Fraction(1, 25)
                enc.pix_fmt = 'yuvj420p' if kind == 41 else 'yuv420p'
                if kind == 23:
                    enc.options = {'x265-params': 'pools=none:log-level=error'}
                f = av.VideoFrame(320, 180, enc.pix_fmt)
                for plane in f.planes:
                    plane.update(bytes([128]) * plane.buffer_size)
                packets = []
                for frame_i in range(10):
                    f.pts = frame_i
                    packets.extend(enc.encode(f))
                packets.extend(enc.encode(None))

                tile = w.tiles[idx]
                if idx == 0:
                    started, rec_path = tile.toggle_recording(directory=tmp_dir)
                    assert started and rec_path is not None
                for pkt in packets:
                    tile.push_packet(kind, bytes(pkt))
                assert tile.paint_pending()
                assert not tile.canvas.pixmap().isNull()
                if idx == 0:
                    assert tile.rotate_view(90) == 90
                    oriented = tile._oriented_image(tile.last_image)
                    assert oriented.width() == 180 and oriented.height() == 320
                    assert tile.rotate_view(270) == 0
                    snap = tile.save_snapshot(directory=tmp_dir)
                    assert snap is not None and snap.exists() and snap.stat().st_size > 100
                    stopped_flag, rec_out = tile.toggle_recording(directory=tmp_dir)
                    wait_for_recording(lambda: not tile._recordings)
                    assert not stopped_flag and rec_out is not None and rec_out.exists() and rec_out.stat().st_size > 200
                    with av.open(str(rec_out)) as saved:
                        assert list(saved.decode(video=0))
                print(codec, 'ok')

            # Test EasyLiveDialog sign-in and sign-out UI flow against local mock cloud
            srv, _ = start_mock_cloud_server(online_flag=True)
            try:
                host = f'127.0.0.1:{srv.server_port}'
                client = EasyLiveClient(scheme='http')
                dlg = EasyLiveDialog(w, client=client)
                dlg.countries = [Country('Thailand', 'TH', 'THA', '66', 7, host)]
                dlg.country_box.clear()
                dlg.country_box.addItem(dlg.countries[0].label, dlg.countries[0])
                dlg.account_edit.setText('alice@example.com')
                dlg.password_edit.setText('good-pass')
                dlg._start_login()
                for _ in range(50):
                    app.processEvents()
                    if dlg.account and dlg.account.authenticated:
                        break
                    threading.Event().wait(0.02)
                assert dlg.account and dlg.account.authenticated
                assert dlg.password_edit.text() == ''  # Password scrubbed from field on login
                assert len(dlg.account.devices) == 2
                dlg._start_logout()
                for _ in range(50):
                    app.processEvents()
                    if dlg.signed_out_existing:
                        break
                    threading.Event().wait(0.02)
                assert dlg.account is None and dlg.signed_out_existing is True
                dlg.close()
            finally:
                srv.shutdown()
                srv.server_close()

            w.accounts.clear()
            w.close()
        finally:
            viewer_mod.SETTINGS_FILE = old_settings
    print('Multi-source grid UI, snapshot/MP4 recording, and EasyLiveDialog flow ok')


def test_saved_sessions_and_grid():
    from unittest.mock import patch
    from PySide6.QtCore import QPoint, Qt
    from PySide6.QtGui import QColor, QImage, QPainter
    from PySide6.QtTest import QTest
    import viewer as ui
    from session_store import encode_session, decode_session

    class TestStore:
        def __init__(self):
            self.items = {}

        def save(self, handle, account):
            self.items[handle] = encode_session(account)

        def load(self, handle):
            return decode_session(self.items[handle]) if handle in self.items else None

        def delete(self, handle):
            self.items.pop(handle, None)

    def wait_for_restore(window):
        for _ in range(200):
            if not window._restoring:
                return
            QTest.qWait(10)
        raise AssertionError('Session restore did not finish')

    app = QApplication.instance() or QApplication([])
    store = TestStore()
    srv, calls = start_mock_cloud_server(online_flag=True)
    try:
        with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'prefs.json'):
            country = Country('Thailand', 'TH', 'THA', '66', 7, f'127.0.0.1:{srv.server_port}')
            client = EasyLiveClient(scheme='http')
            account = client.login('demo@example.com', 'good-pass', country)
            w = Window(store, client)
            w.show()
            app.processEvents()
            assert not w.sources and not any(t.assignment for t in w.tiles)

            def sign_in(dialog):
                assert dialog.remember_check.isChecked()
                dialog._on_signed_in(account)
                dialog.reject()

            with patch.object(EasyLiveDialog, 'exec', sign_in):
                w.open_easylive_dialog()
            assert len(store.items) == 1 and len(w.sources) == 2
            assert b'TC-R3120' not in next(iter(store.items.values()))
            w.fill_grid_from_source('easylive-TC-R3120-SN01')
            w.set_grid_size(4)
            app.processEvents()
            tile = w.tiles[0]
            original_size = tile.canvas.size()
            tile.hide_timer.setInterval(40)
            QTest.mouseMove(tile.canvas, QPoint(60, 70))
            assert tile.bar.isVisible()
            QTest.qWait(90)
            assert not tile.bar.isVisible() and tile.canvas.size() == original_size
            QTest.mouseMove(tile.canvas, QPoint(50, 65))
            assert tile.bar.isVisible()
            QTest.mouseMove(w.tiles[1].canvas, QPoint(50, 65))
            assert not tile.bar.isVisible()
            assert w.tiles[1].bar.isVisible()

            # A wide frame with red outer edges and a green center.
            image = QImage(900, 100, QImage.Format_RGB32)
            image.fill(Qt.red)
            painter = QPainter(image)
            painter.fillRect(250, 0, 400, 100, Qt.green)
            painter.end()
            tile.pending_image = image
            tile.paint_pending()
            fit = tile.canvas.grab().toImage()
            assert fit.pixelColor(1, fit.height() // 2) == QColor(Qt.red)
            assert fit.pixelColor(1, 1) != QColor(Qt.green)
            w.video_fill_btn.click()
            fill = tile.canvas.grab().toImage()
            assert fill.pixelColor(1, 1) == QColor(Qt.green)
            assert fill.pixelColor(fill.width() - 2, fill.height() - 2) == QColor(Qt.green)
            assert tile.last_image.size() == image.size()
            w.toggle_fullscreen()
            app.processEvents()
            assert w.isFullScreen() and not w.toolbar.isVisible() and not w.sidebar.isVisible()
            assert w.grid_host.size() == w.size()
            w._on_escape()
            app.processEvents()
            assert w.toolbar.isVisible() and w.sidebar.isVisible()
            w.set_grid_size(25)
            assert all(t.canvas.fill for t in w.tiles)
            w.close()
            assert not account.authenticated and not any(p.endswith('/logOut') for p in calls)
            prefs = ui.SETTINGS_FILE.read_text()
            assert not any(s in prefs for s in ['demo@example.com', 'good-pass', 'session-tok', 'login-99', 'TC-R3120'])
            assert json.loads(prefs)['saved_sessions'] == list(store.items)

            # Unavailable cloud service should not discard sessions or expose stale sources.
            with patch.object(client, 'list_devices', side_effect=EasyLiveError('offline')):
                w = Window(store, client)
                w.show()
                wait_for_restore(w)
                assert not w.accounts and not w.sources and w.restore_btn.isVisible()
                assert len(store.items) == 1
            w._restore_sessions()
            wait_for_restore(w)
            assert len(w.accounts) == 1 and len(w.sources) == 2
            assert not w.restore_btn.isVisible()
            assert w.video_fill_btn.isChecked() and all(t.canvas.fill for t in w.tiles)
            assert calls.count('/p2ppro/rest/user/login') == 1
            assert calls.count('/p2ppro/rest/device/getHostListEx') == 2
            w.fit_btn.click()
            assert not w.fill_video and not any(t.canvas.fill for t in w.tiles)

            def sign_out(dialog):
                assert dialog.remember_check.isChecked()
                dialog.remember_check.click()
                assert not store.items
                dialog.remember_check.click()
                assert len(store.items) == 1
                dialog._start_logout()
                for _ in range(100):
                    if dialog.signed_out_existing:
                        break
                    QTest.qWait(10)
                assert dialog.signed_out_existing
                dialog.reject()

            with patch.object(EasyLiveDialog, 'exec', sign_out):
                w.open_easylive_dialog()
            assert not store.items and not w.sources and not w.accounts
            assert calls.count('/p2ppro/rest/user/logOut') == 1
            w.close()
            assert not json.loads(ui.SETTINGS_FILE.read_text())['saved_sessions']
    finally:
        srv.shutdown()
        srv.server_close()
    print('Session persistence, offline retry, sign-out, Fit/Fill and idle controls ok')


def test_skip_inactive_cameras():
    from unittest.mock import patch
    import viewer as ui

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'prefs.json'):
        w = Window()
        assert not w.skip_check.isChecked()
        w.skip_check.click()
        assert w._skip_inactive_act.isChecked()
        w.close()
        w = Window()
        assert w.skip_inactive and w.skip_check.isChecked()
        w.show()
        app.processEvents()
        for sid in ('home', 'office'):
            w.add_source(SourceSpec(sid, sid, 'lan', host='test.invalid',
                                    channels=[(n, f'Camera {n}') for n in (1, 3, 5)]))
        w.set_grid_size(4)
        w.set_rotate_scope('all')
        w.set_rotate_interval(15)
        w.fill_grid_from_source('home')
        w.assign_tile(3, 'office', 1)

        def visible():
            return [(a.source_id, a.channel) if (a := t.assignment) else None for t in w.tiles[:4]]

        def fake_start(sid, channels):
            session = Session(lambda _: None, None)
            session._streams_ready()
            w.sessions[sid] = session

        def frame(index):
            tile = w.tiles[index]
            with patch.object(tile.decoder, 'decode', return_value=[ui.QImage(8, 8, ui.QImage.Format_RGB32)]):
                tile.push_packet(1, b'frame')

        with patch.object(w, '_start_source_session', side_effect=fake_start), \
                patch.object(ui.time, 'monotonic', return_value=100.0) as clock:
            # Assign again on the test clock to model a fresh camera page.
            w.fill_grid_from_source('home')
            w.assign_tile(3, 'office', 1)
            w.set_auto_rotate(True)
            assert w.live_active and len(w.sessions) == 2
            w.sessions['office'].stream_ready_at = None
            clock.return_value = 103
            w._rotation_tick()
            assert ('home', 3) in w._rotation_pool()  # Still waiting for first frame
            clock.return_value = 106
            frame(0)
            frame(2)
            w._rotation_tick()
            assert visible() == [('home', 1), ('office', 3), ('home', 5), ('office', 1)]
            assert ('home', 3) not in w._rotation_pool()
            assert ('office', 3) in w._rotation_pool()
            assert w.tiles[0].last_frame_at == 106  # Healthy feeds were not restarted
            w.sessions['office']._streams_ready()
            w.toggle_maximize(0)
            clock.return_value = 112
            w._rotation_tick()
            assert visible()[2] == ('home', 5)
            w.toggle_maximize(0)
            for i in (0, 1, 3):
                frame(i)
            w._rotation_tick()
            assert visible()[2] == ('office', 5)  # Previously live camera stalled
            assert w._desired_channels_by_source() == {'home': [(1, 1)], 'office': [(3, 1), (5, 1), (1, 1)]}
            w.stream_box.setCurrentIndex(w.stream_box.findData(0))
            assert ('home', 3) in w._rotation_pool()  # Substream failure does not hide Main
            w.stream_box.setCurrentIndex(w.stream_box.findData(1))
            clock.return_value = 118
            for i in range(4):
                frame(i)
            w._rotation_tick()
            assert len(w._rotation_pool()) == 4
            clock.return_value = 167
            for i in range(4):
                frame(i)
            w._rotation_tick()
            assert ('home', 3) in w._rotation_pool()
            assert visible() == [('home', 1), ('home', 3), ('office', 1), ('office', 3)]
            # A whole recorder failure and an unrelated connection timeout.
            old = w.sessions['home']
            old.retrying = True
            w.sessions['office'].stream_ready_at = None
            clock.return_value = 194
            w._rotation_tick()
            assert not w.sessions and not w._rotation_pool() and w.live_active
            assert visible() == [None] * 4
            clock.return_value = 255
            w._rotation_tick()
            assert visible() == [('home', 1), ('home', 3), ('home', 5), ('office', 1)]
            assert len(w.sessions) == 2
            w._on_source_done('home', old, 'Stopped')
            assert 'home' in w.sessions  # Late shutdown cannot remove a new connection
            w._skip_inactive_act.trigger()
            assert not w.skip_inactive and not w.skip_check.isChecked()
            clock.return_value = 280
            w._rotation_tick()
            assert visible() == [('office', 3), ('office', 5), None, None]
            w.stop_all()
            assert not w.auto_rotate and not w.rotate_timer.isActive()
        w.close()
    print('Inactive camera filtering, cross-source replacements, grace periods and retries ok')


def test_auto_stream_quality():
    from unittest.mock import patch
    from PySide6.QtTest import QTest
    import viewer as ui

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'prefs.json'):
        ui.SETTINGS_FILE.write_text('{"default_stream":1}')
        w = Window()
        w.show()
        app.processEvents()
        assert w.default_stream == ui.AUTO_STREAM
        src = SourceSpec('test', 'Test', 'lan', host='test.invalid', channels=[(n, str(n)) for n in range(1, 7)])
        w.add_source(src)
        w.set_grid_size(6)
        app.processEvents()
        w.fill_grid_from_source(src.source_id)
        session = Session(lambda _: None, None)
        session._ready_for_streams = True
        session._streams_ready()
        changes = []
        session._send_helper = changes.append
        w.sessions[src.source_id] = session
        w.live_active = True
        w.reconcile_sessions()
        QTest.qWait(320)
        def streams():
            return [t.assignment.stream for t in w.tiles[:w.grid_size]]
        assert streams() == [0, 1, 1, 1, 1, 1], streams()
        changes.clear()
        w.toggle_maximize(3)
        QTest.qWait(320)
        assert streams() == [1, 1, 1, 0, 1, 1]
        assert 'CLOSE 4 1' in changes and 'OPEN 4 0' in changes
        assert not any('-1' in cmd for cmd in changes)
        assert w.sessions[src.source_id] is session
        w._on_escape()
        QTest.qWait(320)
        assert streams() == [0, 1, 1, 1, 1, 1]
        w._toggle_tile_stream(0)
        w.resize(1400, 860)
        QTest.qWait(320)
        assert streams()[0] == 1 and not w.tiles[0].auto_stream
        w._toggle_tile_auto(0)
        assert streams()[0] == 0
        w.set_grid_size(4)
        w.resize(900, 600)
        QTest.qWait(320)
        assert streams() == [1] * 4
        w.resize(1800, 1100)
        QTest.qWait(320)
        assert streams() == [0] * 4
        w.skip_check.click()
        w.set_auto_rotate(True)
        # Failing high quality gets a substream trial before the channel is skipped.
        with patch.object(ui.time, 'monotonic', return_value=ui.time.monotonic() + 7):
            w._rotation_tick()
            assert streams() == [1] * 4
            assert [t.assignment.channel for t in w.tiles[:4]] == [1, 2, 3, 4]
            assert len(w._rotation_pool()) == 6
            w._refresh_auto_quality()
            assert streams() == [1] * 4
        w.stop_all()
        w.stream_box.setCurrentIndex(w.stream_box.findData(1))
        w.toggle_maximize(1)
        QTest.qWait(320)
        assert streams() == [1] * 4
        w.close()
        w = Window()
        assert w.default_stream == 1 and w.stream_box.currentData() == 1
        w.close()
    print('Auto quality, mixed layouts, live switching, fallback and manual overrides ok')


def test_views_rotation_and_prefetch():
    from unittest.mock import patch
    import viewer as ui

    def fake_start(w, sid, channels):
        session = Session(lambda _: None, None)
        session._streams_ready()
        session.set_channels(channels)
        w.sessions[sid] = session

    def visible(w):
        return [(a.source_id, a.channel) if (a := t.assignment) else None for t in w.tiles[:4]]

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'views.json'), \
            patch.object(Window, '_start_source_session', fake_start):
        w = Window()
        w.show()
        app.processEvents()
        for sid in ('home', 'office'):
            w.add_source(SourceSpec(sid, sid, 'lan', host='test.invalid',
                                    channels=[(n, f'Camera {n}') for n in (1, 2, 3)]))
        assert w.source_color('home') != w.source_color('office')
        w.set_grid_size(4)
        w.set_rotate_scope('all')
        w.rotate_btn.click()
        assert w.live_active and set(w.sessions) == {'home', 'office'}
        w.stop_all()
        w.fill_grid_from_source('home')
        w._rotate_fill_act.trigger()
        w.set_auto_rotate(True)
        assert visible(w) == [('home',1),('home',2),('home',3),('office',1)]
        assert w.prefetch_timer.isActive()
        # Prefetch opens each new V3 stream once. The old force-key-frame
        # call crashed the native SDK on every initial open and page change.
        office = w.sessions['office']
        office._el_sn = 'office'
        office._ready_for_streams = True
        office._open_channels = set(office._desired_channels)
        commands = []
        office._send_helper = commands.append
        w._prepare_next_page()
        assert len(commands) == 2
        assert {c.rsplit(' ', 1)[0] for c in commands} == {'OPEN 2', 'OPEN 3'}
        assert len(w._prefetch) == 2
        assert len(w._desired_channels_by_source()['office']) == 3
        key = next(k for k in w._prefetch if k[1] == 2)
        preview = ui.QImage(20, 20, ui.QImage.Format_RGB32)
        preview.fill(ui.Qt.green)
        w._previews[key] = (ui.time.monotonic(), preview)
        decoder = w._prefetch[key]
        overlap = w.tiles[0].decoder
        with patch.object(overlap, 'decode', return_value=[preview]):
            w.tiles[0].push_packet(1, b'test')
        w.tiles[0].paint_pending()
        w.rotate_step()
        assert visible(w) == [('office',2),('office',3),('home',1),('home',2)]
        assert w.tiles[0].decoder is decoder and w.tiles[0].last_image is not None
        assert w.tiles[2].decoder is overlap and w.tiles[2].last_image is preview
        assert w.tiles[2].last_frame_at is not None and w.tiles[1].last_image is None
        assert not w._prefetch and not w._previews
        w._prepare_next_page()
        w.prefetch_action.setChecked(False)
        assert not w._prefetch and not w.prefetch_timer.isActive()
        w.rotate_step()
        assert visible(w) == [('home',3),('office',1),('office',2),('office',3)]
        w._drop_camera(1,w.tiles[0])
        assert not w.auto_rotate
        w.tree.drag_channel = ('home',2)
        w._drop_camera(3,w.tree)
        w.tiles[1].rotate_view()
        w._set_source_color('home','#de9012')
        assert '#de9012' in w.tiles[1].title_lbl.styleSheet()
        assert w.tiles[1].title_lbl.isVisible() and 'Ch 03' in w.tiles[1].title_lbl.text()
        assert w.tiles[1].title_lbl.geometry().right() < w.tiles[1].width()
        assert visible(w) == [('office',1),('home',3),('office',2),('home',2)]
        saved = visible(w)
        with patch.object(ui.QInputDialog,'getText',return_value=('Evening',True)):
            w._save_named_view()
        w._build_views_menu()
        assert 'Evening' in w.saved_views
        w.close()
        w = Window()
        assert visible(w) == saved and w.tiles[1].rotation_deg == 90
        assert w.live_active and set(w.sessions) == {'home','office'}
        assert w.source_color('home') == '#de9012'
        assert w.rotate_fill_grid and not w.prefetch_action.isChecked()
        w.clear_all_tiles()
        w._load_view(w.saved_views['Evening'])
        assert visible(w) == saved and w.live_active
        w.resume_check.setChecked(False)
        w.close()
        w = Window()
        assert visible(w) == saved and not w.live_active and not w.sessions
        w.clear_all_tiles()
        w._delete_view('Evening')
        assert not w.saved_views
        w.close()
    print('Drag assignments, named views, resume, colors, wrapped pages and prefetch handoff ok')


def test_rotation_playlists():
    from unittest.mock import patch
    import viewer as ui

    def fake_start(w, sid, channels):
        session = Session(lambda _: None, None)
        session._streams_ready()
        session.set_channels(channels)
        w.sessions[sid] = session

    def visible(w):
        return [(a.source_id, a.channel) if (a := t.assignment) else None for t in w.tiles[:w.grid_size]]

    def choose(dialog):
        first, second = [dialog.tree.topLevelItem(i) for i in range(2)]
        first.setCheckState(0, ui.Qt.Checked)
        first.child(1).setCheckState(0, ui.Qt.Unchecked)
        assert first.checkState(0) == ui.Qt.PartiallyChecked
        second.setCheckState(0, ui.Qt.Checked)
        second.setCheckState(0, ui.Qt.Unchecked)
        second.child(1).setCheckState(0, ui.Qt.Checked)
        assert dialog.count.text() == '3 selected'
        return ui.QDialog.Accepted

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp) / 'tour.json'), \
            patch.object(Window, '_start_source_session', fake_start):
        home, office = 'cloud-private-serial-A', 'cloud-private-serial-B'
        sources = [SourceSpec(sid, name, 'easylive', channels=[(ch, f'Front {ch}') for ch in (1, 3, 7)])
                   for sid, name in [(home, 'Home'), (office, 'Office')]]
        w = Window()
        w.show()
        app.processEvents()
        for src in sources:
            w.add_source(src)
        w.set_grid_size(2)
        w.fill_grid_from_source(office)
        w._rotate_scope_actions['custom'].trigger()
        w.rotate_btn.click()
        assert not w.auto_rotate and not w.sessions and 'Choose at least' in w.hint.text()
        with patch.object(ui.RotationCameraDialog, 'exec', choose):
            w._choose_cameras_act.trigger()
        expected = [(home, 1), (home, 7), (office, 3)]
        assert w._rotation_pool() == expected and '(3)' in w._choose_cameras_act.text()
        w.rotate_btn.click()
        assert w.auto_rotate and visible(w) == expected[:2]
        w._prepare_next_page()
        assert [(sid, ch) for sid, ch, _ in w._prefetch] == [(office, 3)]
        assert w.rotate_step() and visible(w) == [(office, 3), None]
        w.step_page(-1)
        assert visible(w) == expected[:2]
        w.set_rotate_fill_grid(True)
        w.step_page(1)
        assert visible(w) == [(office, 3), (home, 1)]
        w.set_grid_size(4)
        assert visible(w) == expected + [expected[0]]
        w.set_skip_inactive(True)
        w._skip_until[(home, 7, 1)] = ui.time.monotonic() + 10
        assert w._rotation_pool() == [(home, 1), (office, 3)]
        w.set_skip_inactive(False)
        w.set_rotate_fill_grid(False)
        assert visible(w) == expected + [None]
        w.set_rotate_scope('all')
        assert visible(w) == [(home, 1), (home, 3), (home, 7), (office, 1)]
        w.set_rotate_scope('custom')
        assert visible(w) == expected + [None]
        w.stop_all()
        w.close()
        data = json.loads(ui.SETTINGS_FILE.read_text())
        assert data['tour_cameras'] == {ui.source_key(home): [1, 7], ui.source_key(office): [3]}
        assert all(value not in ui.SETTINGS_FILE.read_text() for value in [home, office, 'Front 7'])

        # Restore before cloud sync. Missing sources must not widen the selection.
        w = Window()
        assert w.rotate_scope == 'custom' and not w._rotation_pool()
        w.add_source(sources[0])
        assert w._rotation_pool() == expected[:2]
        with patch.object(ui.RotationCameraDialog, 'exec', return_value=ui.QDialog.Accepted):
            w._choose_cameras_act.trigger()
        w.add_source(sources[1])
        assert w._rotation_pool() == expected
        w.rotate_btn.click()
        assert visible(w) == expected + [None]
        w.tree.setCurrentItem(w.tree.topLevelItem(0))
        w._rotate_scope_actions['selected'].trigger()
        assert visible(w) == [(home, 1), (home, 3), (home, 7), None]
        w.tree.setCurrentItem(w.tree.topLevelItem(1))
        assert visible(w) == [(office, 1), (office, 3), (office, 7), None]
        w._rebuild_tree()
        assert w.auto_rotate and w._selected_tree_target() == (office, 0)
        w.stop_all()
        w.close()
        w = Window()
        w.add_source(sources[0])
        w.show()
        app.processEvents()
        assert w.rotate_scope == 'selected' and not w._rotation_pool()
        w.add_source(sources[1])
        assert w._selected_tree_target() == (office, 0)
        assert w._rotation_pool() == [(office, 1), (office, 3), (office, 7)]
        w.set_rotate_scope('custom')
        assert w._rotation_pool() == expected
        w.close()
    print('Selected source and saved mixed-source rotation, prefetch, paging and delayed sync ok')


def test_paired_sign_in():
    from unittest.mock import patch
    from PySide6.QtTest import QTest
    import p2pa
    import viewer as ui
    from session_store import SessionStore

    class MemoryStore(SessionStore):
        def __init__(self):
            self.items = {}

        def _put(self, key, data):
            assert key not in self.items
            self.items[key] = data

        def _get(self, key):
            return self.items.get(key)

        def delete(self, key):
            self.items.pop(key, None)

    def wait_for(condition):
        for _ in range(300):
            if condition():
                return
            QTest.qWait(10)
        raise AssertionError('Timed out waiting for combined sign-in')

    app = QApplication.instance() or QApplication([])
    store = MemoryStore()
    cloud = EasyLiveClient()
    region = next(c for c in load_countries() if c.abbr == 'TH')
    credentials = ('example@test.invalid', 'dummy password ', region)
    devices = [CloudDevice(str(n), f'unit-{n}', f'V3 {n}') for n in range(4)]
    recorders = p2pa.parse_devices([{'iotId': 'a-test-one'}, {'iotId': 'a-test-two'}])
    calls = []

    def login(*args):
        assert args == credentials
        return CloudAccount('Display Name', region, 'test-login', 'test-user', 'test-token',
                            region.api_domain, '', '', 'test-uuid', list(devices))

    def login_a(client, *args):
        assert args == credentials and client.direct_only
        calls.append(args)
        client.recorders, client._verified = recorders, True
        return recorders

    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp)/'prefs.json'), \
            patch.object(cloud, 'login', side_effect=login) as signin, \
            patch.object(cloud, 'list_devices', return_value=devices), patch.object(cloud, 'logout'), \
            patch.object(p2pa.Client, 'login', login_a):
        w = Window(store, cloud)

        def enter(dlg, remember=True):
            assert dlg.include_a.isChecked()
            dlg.account_edit.setText(credentials[0])
            dlg.password_edit.setText(credentials[1])
            dlg.remember_check.setChecked(remember)
            dlg._start_login()
            wait_for(lambda: dlg.account and not w._a_pending)
            assert not dlg.password_edit.text()
            assert 'V3 · 4' in dlg.feedback.text() and 'P2P(A) · 2' in dlg.feedback.text()
            dlg.reject()

        with patch.object(EasyLiveDialog, 'exec', enter):
            w.open_easylive_dialog()
        assert len(w.sources) == 6 and len(store.items) == 2
        handle = w._a_handle
        assert handle in w.saved_sessions and store.load_a(handle) == credentials
        sid = next(k for k in w.sources if k.startswith('p2pa-'))
        w.assign_tile(0, sid, 1, 1, reconcile=False)
        w.assign_tile(1, 'easylive-unit-0', 1, 1, reconcile=False)
        w._set_source_color(sid, '#113355')
        w.close()
        assert all(v not in ui.SETTINGS_FILE.read_text() for v in
                   (*credentials[:2], 'Display Name', 'test-token', 'a-test-one', 'unit-0'))
        with patch.object(store, 'load_a', side_effect=OSError()):
            w = Window(store, cloud)
            wait_for(lambda: not w._restoring and not w._a_pending)
            assert len(w.sources) == 4 and w._a_restore_failed and len(store.items) == 2
        w._restore_sessions()
        wait_for(lambda: not w._a_pending)
        assert len(w.sources) == 6 and w._a_owner is w.accounts[0]
        assert w.tiles[0].assignment.source_id == sid and w.source_color(sid) == '#113355'
        assert w.tiles[1].assignment.source_id == 'easylive-unit-0'
        assert signin.call_count == 1 and len(calls) == 2
        # Turning off relay with a remembered account can restart A privately.
        old = w.a_client
        w.relay_check.setChecked(True)
        old.direct_only = False
        w.relay_check.setChecked(False)
        wait_for(lambda: not w._a_pending)
        assert old.closed.is_set() and w.a_client.direct_only and len(calls) == 3
        assert len(w.sources) == 6 and w.tiles[0].assignment.source_id == sid
        assert w._a_handle == handle and w._a_owner is w.accounts[0]
        w._signing_out(w.accounts[0])
        assert not w.sources and not store.items and w._a_handle is None
        w.close()
        w = Window(store, cloud)
        with patch.object(EasyLiveDialog, 'exec', lambda dlg: enter(dlg, False)):
            w.open_easylive_dialog()
        assert len(w.sources) == 6 and not store.items
        w._disconnect_p2pa()
        assert len(w.sources) == 4
        owner = w.accounts[0]
        assert w._remember_session(owner, True)
        w._login_p2pa(*credentials, True, owner)
        assert w._remember_session(owner, False)
        wait_for(lambda: not w._a_pending)
        assert not store.items and len(w.sources) == 6
        w._disconnect_p2pa()
        w._login_p2pa(*credentials, True, owner)
        w._signing_out(owner)  # A reply queued before sign-out must not reconnect.
        wait_for(lambda: not w._a_pending)
        assert not store.items and not w.sources
        w._login_p2pa(*credentials, True)
        wait_for(lambda: not w._a_pending)
        assert len(store.items) == 1
        w._disconnect_p2pa()
        assert not store.items
        w.close()
        app.processEvents()
    print('Paired sign-in, Keychain codec, retry, mixed grid, opt-out and sign-out ok')


def test_p2pa():
    import io
    from queue import Queue
    from types import SimpleNamespace
    from unittest.mock import patch
    import p2pa
    import viewer as ui
    from session import Stopped

    devices = p2pa.parse_devices({'data': [
        {'iotId': 'host-one', 'nickName': 'A recorder', 'chanlist': {'data': [
            {'iotId': 'camera-ten', 'deviceName': 'channel000a'},
            {'iotId': 'camera-one', 'deviceName': 'channel0001', 'nickName': 'Front'},
            {'iotId': 'camera-one'}, None, {}]}},
        {'iotId': 'host-two', 'chanlist': [
            {'iotId': 'zero', 'deviceName': '0000'}, {'iotId': 'two', 'deviceName': '0002'}]},
        {'iotId': 'single'}, {'iotId': 'host-one'}, {'iotId': 'invalid', 'chanlist': {'total': 2}},
    ]})
    assert [[cam.number for cam in d.cameras] for d in devices] == [[1, 10], [1, 3], [1]]
    assert devices[0].cameras[0].name == 'Front' and devices[1].cameras[0].sdk_number == 0
    assert devices[2].cameras[0].iot_id == 'single_p'
    for bad in (None, {}, [{'iotId': None}]):
        try:
            p2pa.parse_devices(bad)
            assert False
        except p2pa.AError:
            pass

    # Prepare recorder sessions at sync without requesting any video.
    client = p2pa.Client()
    with patch.object(client, 'start'), patch.object(client, '_send') as send, \
            patch.object(client, '_wait', side_effect=[200, [{'iotId':'one'}, {'iotId':'two'}]]):
        client.login('example', 'fake', next(c for c in load_countries() if c.abbr == 'TH'))
        assert [c.args[0] for c in send.call_args_list] == ['login', 'list', 'prepare', 'prepare']
        assert [c.kwargs['host'] for c in send.call_args_list[2:]] == ['one', 'two']

    # The first decoder can be busy while another camera gets its first frame.
    busy, release, delivered = threading.Event(), threading.Event(), threading.Event()
    def slow(_):
        busy.set()
        release.wait(2)
    slow_slot = p2pa._CameraDelivery(slow)
    fast_slot = p2pa._CameraDelivery(lambda _: delivered.set())
    try:
        slow_slot(b'frame')
        assert busy.wait(1)
        fast_slot(b'frame')
        assert delivered.wait(1) and not release.is_set()
    finally:
        release.set()
        slow_slot.close()
        fast_slot.close()

    # Frames, failed slots, cancelled slots and unrelated control events use one pipe.
    def packet(slot, data):
        return p2pa.HEADER.pack(slot, len(data)) + data

    received = []
    client = p2pa.Client(direct_only=False)
    client.proc = SimpleNamespace(stdout=io.BytesIO(
        packet(0, b'{"ready":true}') + packet(1, b'bad') + packet(3, b'gone') +
        packet(0, b'{"slot":1,"route":1}') + packet(0, b'{"slot":2,"route":0}') +
        packet(0, b'{"slot":3,"route":0}') +
        packet(2, b'frame') + packet(0, b'{"failed":2}') + packet(2, b'broken')[:-2]))
    client.slots = {1: lambda _: 1/0, 2: received.append}
    client._read()
    assert client._wait('ready') and received == [b'frame', None] and client.closed.is_set()
    assert client.latest_route(1) == 'RELAY' and client.latest_route(2) == 'DIRECT'
    assert client.latest_route(3) == 'SDK'
    with patch.object(p2pa.time, 'monotonic', return_value=client._routes[2][0]+6):
        assert client.latest_route(2) == 'SDK'

    client = p2pa.Client(direct_only=False)
    client.recorders = devices
    ops = Queue()
    client._send = lambda op, **args: ops.put((op, args))
    src = SourceSpec('a', 'A', 'p2pa', a_client=client, a_recorder=devices[0])
    delivered.clear()
    def got_frame(*args):
        received.append(args)
        delivered.set()
    sess = Session(lambda _: None, got_frame)
    assert sess.run_source(src, preview=False)
    try:
        sess.run_source(src)
        assert False
    except Problem as exc:
        assert 'direct-only' in str(exc)
    assert ops.empty()

    def run():
        try:
            sess.run_source(src, channels=[(1, 1)], allow_relay=True, auto_reconnect=False)
        except Stopped:
            pass

    worker = threading.Thread(target=run, daemon=True)
    worker.start()
    try:
        op, args = ops.get(timeout=2)
        assert op == 'play' and args['allowRelay'] and args['channel'] == 'camera-one'
        assert args['stream'] == 1 and sess.stream_ready_at is None
        client.slots[args['slot']](b'compressed')
        assert delivered.wait(1) and received[-1] == (1, 1, b'compressed') and sess.stream_ready_at is not None
        sess.set_channels([(1, 0), (10, 1)])
        assert ops.get(timeout=2) == ('stop', {'slot': args['slot']})
        opened = [ops.get(timeout=2)[1] for _ in range(2)]
        assert [args['stream'] for args in opened] == [0, 1]
        client.slots[opened[0]['slot']](None)
        assert ops.get(timeout=2) == ('stop', {'slot': opened[0]['slot']})
        delivered.clear()
        client.slots[opened[1]['slot']](b'still-live')
        assert delivered.wait(1) and received[-1] == (10, 1, b'still-live')
        assert len(client.slots) == 1 and ops.empty()
    finally:
        sess.stop.set()
        worker.join(2)
    assert not worker.is_alive() and not client.slots

    # Use a virtual clock to switch targets during startup, then lose only
    # one camera. Late data from its old slot must not reach the new page.
    import session as engine
    from unittest.mock import Mock
    clock = Mock()
    clock.monotonic.return_value = 0.0
    feed = Mock(direct_only=True, switch_until=0.0)
    feed.closed.is_set.return_value = False
    feed.can_play.return_value = True
    opened, callbacks, frames = [], [], []
    def play(host, camera, stream, callback, relay):
        assert not relay
        opened.append((clock.monotonic(), camera.number))
        callbacks.append(callback)
        return len(opened)
    feed.play.side_effect = play
    fresh = p2pa.Recorder('test', 'Test', devices[0].cameras)
    direct_src = SourceSpec('test', 'Test', 'p2pa', a_client=feed, a_recorder=fresh)
    paced = Session(lambda _: None, lambda ch, kind, data: frames.append((ch, data)))
    paced.set_channels([(1, 1), (10, 1)])
    def advances():
        assert opened == [(0, 1)]
        yield 0.4
        assert len(opened) == 1  # Still waiting for the first packet.
        paced.set_channels([(10, 1)])
        yield 0.5
        assert opened[-1] == (0.5, 10)
        callbacks[0](b'stale')
        callbacks[1](b'live')
        paced.set_channels([(1, 1), (10, 1)])
        yield 0.649  # 149 ms since the previous open.
        assert len(opened) == 2
        yield 0.650
        assert opened[-1] == (0.650, 1)
        yield 7.9
        assert 10 in [k[0] for k in paced._a_slots] and len(paced._a_slots) == 1
        yield 8.5
        assert opened == [(0, 1), (0.5, 10), (0.650, 1), (8.5, 1)]
        callbacks[2](b'late')
        callbacks[3](b'recovered')
        assert frames == [(10, b'live'), (1, b'recovered')]
        assert [call.args[0] for call in feed.stop.call_args_list] == [1, 3]
        paced.restart_channel((10, 1))
        yield 9
        assert [call.args[0] for call in feed.stop.call_args_list] == [1, 3, 2]
        assert list(paced._a_slots) == [(1, 1)]
        yield 9.5
        assert opened[-1] == (9.5, 10)
        callbacks[1](b'stale')
        callbacks[4](b'restarted')
        assert frames[-2:] == [(1, b'recovered'), (10, b'restarted')]
        paced.stop.set()
        yield 10
    steps = advances()
    def advance(_):
        clock.monotonic.return_value = next(steps)
    with patch.object(engine, 'time', clock), patch.object(paced._a_changed, 'wait', advance):
        try:
            paced.run_p2pa(direct_src, True, False, True)
        except Stopped:
            pass
    assert paced.stop.is_set() and not paced._a_slots
    assert fresh.pacing.interval == 0.15  # Cancelled and single-camera opens.

    # Drive successive sessions against the same recorder. Only complete,
    # prompt starts count towards recovery, even if the loop wakes repeatedly.
    def visit(outcome):
        clock.monotonic.return_value = 0
        opened.clear()
        callbacks.clear()
        visit_session = Session(lambda _: None, None)
        visit_session.set_channels([(1, 1), (10, 1)])
        gap = fresh.pacing.interval
        def ticks():
            callbacks[0](b'live')
            yield gap - 0.001
            assert len(callbacks) == 1
            yield gap
            assert opened == [(0, 1), (gap, 10)]
            if outcome == 'cancel':
                visit_session.set_channels([(1, 1)])
            elif outcome == 'slow':
                yield gap + engine.A_WARMUP_LIMIT
                callbacks[1](b'late')
            elif outcome == 'retry':
                callbacks[1](None)
                yield gap + 0.1
                yield gap + 0.7
                callbacks[2](b'retried')
            else:
                callbacks[1](b'live')
            yield 4
            yield 5
            yield 6
            visit_session.stop.set()
            yield 7
        steps = ticks()
        def tick(_):
            clock.monotonic.return_value = next(steps)
        with patch.object(engine, 'time', clock), patch.object(visit_session._a_changed, 'wait', tick):
            try:
                visit_session.run_p2pa(direct_src, True, False, True)
            except Stopped:
                pass
        assert visit_session.stop.is_set()
        assert devices[1].pacing.interval == 0.15
        return fresh.pacing.interval

    assert visit('slow') == 0.30
    assert visit('clean') == 0.30
    assert visit('retry') == 0.30
    assert visit('clean') == 0.30
    assert visit('cancel') == 0.30
    assert visit('clean') == 0.30
    assert visit('clean') == 0.15
    # A slow first camera can change the spacing before camera two opens.
    assert not engine._AStream(0, 7, True).slow_start(1.99)
    assert engine._AStream(0, 7, True).slow_start(2.0)
    assert not engine._AStream(0, 7, False).slow_start(2.0)
    assert not engine._AStream(0, 7, True, first_packet=1.9).slow_start(5.0)
    cancelled = Session(lambda _: None, None)
    feed.switch_until = engine.time.monotonic() + 1
    cancelled.stop.set()
    feed.play.reset_mock()
    try:
        cancelled.run_p2pa(direct_src, True, False, True)
    except Stopped:
        pass
    feed.play.assert_not_called()

    def fake_start(w, sid, channels):
        w.sessions[sid] = Session(lambda _: None, None)
        w.sessions[sid].set_channels(channels)

    app = QApplication.instance() or QApplication([])
    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp)/'settings.json'), \
            patch.object(Window, '_start_source_session', fake_start):
        w = Window()
        w.add_source(SourceSpec('other', 'Other', 'lan', host='test.invalid'))
        def fill_dialog():
            dialog = app.activeModalWidget()
            account, password = dialog.findChildren(ui.QLineEdit)
            assert password.echoMode() == ui.QLineEdit.Password
            account.setText('test@example.invalid')
            password.setText('test-only')
            dialog.findChild(ui.QPushButton).click()

        with patch.object(w, '_login_p2pa') as login:
            ui.QTimer.singleShot(0, fill_dialog)
            w.a_btn.click()
            assert login.call_count == 1 and login.call_args.args[2].abbr == 'TH'
        w._on_a_signed_in(client, '')
        sid = next(key for key in w.sources if key.startswith('p2pa-'))
        w.set_rotate_scope('all')
        assert w._rotation_pool() == [('other', 1)]
        w.assign_tile(0, sid, 10, 1, auto_connect=True)
        assert not w.sessions and 'direct-only' in w.hint.text()
        w.relay_check.setChecked(True)
        assert (sid, 10) in w._rotation_pool() and sid in w.sessions
        item = next(w.tree.topLevelItem(i) for i in range(w.tree.topLevelItemCount())
                    if w.tree.topLevelItem(i).data(0, ui.Qt.UserRole) == sid)
        w.tree.setCurrentItem(item.child(1))
        w._on_source_transport(sid, 'SDK')
        assert w._selected_tree_target() == (sid, 10)
        assert 'RELAY POSSIBLE' in w.badge.text()
        old = w.sessions[sid]
        tile = w.tiles[0]
        tile._frame_times.append(ui.time.monotonic())
        with patch.object(old, 'p2pa_route', return_value='DIRECT'):
            w._refresh_a_routes()
            assert tile.transport_lbl.text() == 'P2P(A)'  # Substream has no reliable flag.
            w._toggle_tile_stream(0)
            tile._frame_times.append(ui.time.monotonic())
            w._refresh_a_routes()
            assert tile.transport_lbl.text() == 'DIRECT' and w.source_transport[sid] == 'SDK'
            assert 'RELAY POSSIBLE' in w.badge.text()
            tile._frame_times.clear()
            w._refresh_a_routes()
            assert tile.transport_lbl.text() == 'P2P(A)'
        assert old.stop.is_set() is False
        w.relay_check.setChecked(False)
        assert old.stop.is_set() and sid not in w.sessions
        w._on_source_done(sid, old, 'Stopped')
        assert w.live_active and 'direct-only' in w.source_status[sid]
        devices[0].pacing.observe(False)
        devices[0].pacing.observe(True)
        w._maintain_playback()
        assert list(json.loads(ui.SETTINGS_FILE.read_text())['recorder_pacing'].values()) == [2]
        w._set_source_color(sid, '#11cc22')
        w._save_settings()
        saved = ui.SETTINGS_FILE.read_text()
        assert all(x not in saved for x in ('host-one', 'camera-ten', 'A recorder', 'Front'))
        w.close()
        assert client.closed.is_set()
        w = Window()
        devices[0].pacing.restore(0)
        client = p2pa.Client()
        client.recorders = devices
        assert client.direct_only and not client.can_play(False)
        try:
            client.play('host-one', devices[0].cameras[0], 0, received.append, False)
            assert False
        except p2pa.AError as exc:
            assert 'unavailable' in str(exc)
        assert not client.slots
        folder = Path(tmp)
        paths = ['MacOS/ChOneAEx', 'FrameworksX86/liblvmedia.dylib', 'FrameworksX86/liblvrtmp.dylib']
        loaded = ''.join('n' + str(folder / name) + '\n' for name in paths)
        with patch.object(p2pa.subprocess, 'run') as check:
            check.return_value = SimpleNamespace(returncode=0, stdout=loaded)
            p2pa.verify_direct_runtime(folder, 1000)
            for output in ('', loaded + 'n/another/liblvrtmp.dylib\n', loaded.replace('ChOneAEx', 'other')):
                check.return_value = SimpleNamespace(returncode=0, stdout=output)
                try:
                    p2pa.verify_direct_runtime(folder, 1000)
                    assert False
                except p2pa.AError:
                    pass
        client._verified = True
        with patch.object(client, '_send') as send:
            for permission in (True, False):
                slot = client.play('host-one', devices[0].cameras[0], 1, received.append, permission)
                assert send.call_args.kwargs['allowRelay'] is False
                client.stop(slot)
            slot = client.play('host-one', devices[0].cameras[0], 0, received.append, False)
            send.reset_mock()
            client.sample_route(slot, True)
            send.assert_not_called()
            client._receiving.add(slot)
            client.sample_route(slot, True)
            send.assert_called_once_with('refreshRoute', slot=slot)
            client.stop(slot)
            assert not client._receiving
        w._on_a_signed_in(client, '')
        assert devices[0].pacing.remaining == 2
        assert w.tiles[0].assignment.channel == 10 and w.source_color(sid) == '#11cc22'
        assert not w.relay_check.isChecked() and (sid, 10) in w._rotation_pool()
        w.connect_all()
        direct = w.sessions[sid]
        w._on_source_transport(sid, 'DIRECT ONLY')
        assert 'DIRECT ONLY' in w.badge.text()
        w.relay_check.setChecked(True)
        w.relay_check.setChecked(False)
        assert w.sessions[sid] is direct and not direct.stop.is_set()
        with patch.object(w, '_restart_p2pa') as restart, patch.object(w, '_a_handle', 'a'*32):
            assert not w._recover_closed_a([sid])
            client.closed.set()
            assert not w._recover_closed_a(['other'])
            with patch.object(w.reconnect_check, 'isChecked', return_value=False):
                assert not w._recover_closed_a([sid])
            with patch.object(w.relay_check, 'isChecked', return_value=True):
                assert not w._recover_closed_a([sid])
            w._on_source_done(sid, direct, 'Helper stopped')
            restart.assert_called_once()
            assert not w._recover_closed_a([sid])
        w._disconnect_p2pa()
        assert list(w.sources) == ['other'] and client.closed.is_set()
        w.close()
    # Ensure even a macOS process-group cleanup race releases the session lock.
    from unittest.mock import Mock
    client = p2pa.Client()
    client.proc, client.runtime, client.lockfile = Mock(), Mock(), Mock()
    lock, runtime = client.lockfile, client.runtime
    with patch.object(p2pa.os, 'killpg', side_effect=PermissionError):
        client.close()
    lock.close.assert_called_once()
    runtime.cleanup.assert_called_once()
    print('P2P(A) discovery, direct-only runtime, relay policy, switching, layout restore and sign-out ok')


def test_playback_maintenance():
    from unittest.mock import patch
    import viewer as ui

    app = QApplication.instance() or QApplication([])
    starts = []
    def start(w, sid, channels):
        starts.append(sid)
        s = w.sessions[sid] = Session(lambda _: None, None)
        s._streams_ready()
        s._ready_for_streams = True
        s.set_channels(channels)

    with tempfile.TemporaryDirectory() as tmp, patch.object(ui, 'SETTINGS_FILE', Path(tmp)/'test.json'), \
            patch.object(Window, '_start_source_session', start):
        w = Window()
        w.set_grid_size(4)
        w.stream_box.setCurrentIndex(w.stream_box.findData(1))
        images = {}
        for sid, color in [('home', ui.Qt.red), ('office', ui.Qt.green)]:
            w.add_source(SourceSpec(sid, sid, 'lan', channels=[(n, str(n)) for n in range(1,5)]))
            images[sid] = ui.QImage(2, 2, ui.QImage.Format_RGB32)
            images[sid].fill(color)
        for i in range(102):
            sid = ('home', 'office')[i % 2]
            w.fill_grid_from_source(sid, auto_connect=True)
            for t in w.tiles[:4]:
                if i >= 2:
                    assert t.last_image is images[sid]
                t._frame_times.append(ui.time.monotonic())
                t.last_image = images[sid]
            assert len(w._standby) == (4 if i else 0)
        assert starts == ['home', 'office']
        s = w.sessions[sid]
        w.toggle_maximize(3)
        assert s._desired_channels[0] == (4, 1)
        w.toggle_maximize(3)
        w._prefetch[(sid, 7, 1)] = ui.Decoder()
        w.reconcile_sessions()
        assert s._desired_channels[-1] == (7, 1)
        w._drop_prefetch()
        commands = []
        s._send_helper = commands.append
        w.tiles[1]._frame_times[-1] -= 9
        w.reconnect_check.setChecked(False)
        w._maintain_playback()
        assert w.tiles[1].last_image
        w.reconnect_check.setChecked(True)
        w._maintain_playback()
        w._maintain_playback()
        s._restart_helper_channels()
        assert commands == ['CLOSE 2 1', 'OPEN 2 1']
        assert w.tiles[1].last_image is None and w.tiles[2].last_image is images[sid]
        w.auto_rotate = True
        with patch.object(w, '_next_page', return_value=(0, [('home', 1)])):
            w._prepare_next_page()
        assert ('home', 1) not in w._standby and ('home', 1, 1) in w._prefetch
        w.auto_rotate = False
        w._drop_prefetch()
        for saved in w._standby.values():
            saved.expires = 0
        w._maintain_playback()
        assert not w._standby and list(w.sessions) == [sid]
        w.fill_grid_from_source('home')
        assert w._standby
        w.standby_action.setChecked(False)
        assert not w._standby and list(w.sessions) == ['home']
        w.stop_all()
        assert not w.sessions and not w._standby
        w.close()
        w = Window()
        assert not w.standby_action.isChecked()
        w.close()
    print('100 warm switches, expiry, visible priority and targeted freeze recovery ok')


if __name__ == '__main__':
    test_playback_maintenance()
    test_p2pa()
    test_paired_sign_in()
    test_policy_matrix()
    test_easylive_protocol_primitives()
    test_mock_cloud_login_relay_and_logout()
    test_easylive_session_multichannel_direct_and_optin_relay()
    test_native_helpers()
    test_recording_integrity()
    test_decoders_recording_and_multisource_grid_ui()
    test_saved_sessions_and_grid()
    test_skip_inactive_cameras()
    test_auto_stream_quality()
    test_views_rotation_and_prefetch()
    test_rotation_playlists()
    print('ALL TESTS PASSED')
