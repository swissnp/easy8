"""P2P account(A) client. One isolated Easy7 SDK process owns all A recorders."""
from __future__ import annotations

from collections import deque
from dataclasses import dataclass, field
import fcntl
import hashlib
import itertools
import json
import os
from pathlib import Path
from queue import Queue, Empty
import re
import shutil
import signal
import struct
import subprocess
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parent
EASY7 = Path('/Applications/Easy7 VMS.app/Contents')
# Slot zero carries JSON. Other slots carry compressed video without the TD header.
HEADER = struct.Struct('!II')


class AError(Exception):
    pass


@dataclass(frozen=True)
class Camera:
    number: int
    sdk_number: int
    iot_id: str
    name: str


class StartupPacing:
    """Shared by successive grid visits to one signed-in recorder."""

    def __init__(self):
        self._lock = threading.Lock()
        self._clean_needed = 0

    @property
    def interval(self):
        with self._lock:
            return 0.30 if self._clean_needed else 0.15

    @property
    def remaining(self):
        with self._lock:
            return self._clean_needed

    def restore(self, remaining):
        with self._lock:
            self._clean_needed = remaining if type(remaining) is int and 0 <= remaining <= 3 else 0

    def observe(self, clean):
        with self._lock:
            self._clean_needed = max(0, self._clean_needed - 1) if clean else 3


@dataclass(frozen=True)
class Recorder:
    iot_id: str
    name: str
    cameras: tuple[Camera, ...]
    pacing: StartupPacing = field(default_factory=StartupPacing, compare=False, repr=False)


def _text(value):
    return value.strip() if isinstance(value, str) else ''


def parse_devices(data):
    if isinstance(data, dict):
        data = data.get('data')
    if not isinstance(data, list):
        raise AError('Easy7 returned an unexpected P2P(A) device list.')
    found = {}
    for dev in data:
        if not isinstance(dev, dict):
            continue
        host = _text(dev.get('iotId'))
        if not host or host in found:
            continue
        name = _text(dev.get('nickName')) or _text(dev.get('deviceName')) or f'Recorder {len(found)+1}'
        nested = dev.get('chanlist')
        rows = nested.get('data') if isinstance(nested, dict) else nested
        cameras = {}
        if isinstance(rows, list):
            for row in rows:
                if not isinstance(row, dict):
                    continue
                cid = _text(row.get('iotId'))
                if not cid or cid in cameras:
                    continue
                # Easy7 uses the last four hexadecimal digits of deviceName.
                suffix = _text(row.get('deviceName'))[-4:]
                number = int(suffix, 16) if re.fullmatch('[0-9a-fA-F]{4}', suffix) else None
                if number is None or number > 256:
                    number = len(cameras) + 1
                cameras[cid] = (number, _text(row.get('nickName')))
                if len(cameras) == 256:
                    break
        if not cameras:
            if isinstance(nested, dict) and nested.get('total'):
                continue
            cameras[host + '_p'] = (1, 'Channel 01')
        offset = int(any(num == 0 for num, _ in cameras.values()))
        used = set()
        resolved = []
        for cid, (num, label) in cameras.items():
            display = num + offset
            if display in used or display > 256:
                display = next(i for i in range(1, 257) if i not in used)
                num = display - offset
            used.add(display)
            resolved.append(Camera(display, num, cid, label or f'Channel {display:02d}'))
        found[host] = Recorder(host, name, tuple(sorted(resolved, key=lambda c: c.number)))
    if data and not found:
        raise AError('Easy7 returned P2P(A) records without usable camera IDs.')
    return list(found.values())


def prepare_runtime(folder, *, direct_only=False):
    # The binding uses the C++ ABI of the tested 8.20 plugin only.
    for file, digest in [
        ('Frameworks/libP2PSDK_A.dylib','ed8677a413b1d27d6d58c54924a5504a59c7cf48ed3c7ccf775ad1f17877cbdb'),
        ('Frameworks/libNvRpc.dylib','d9531d07192d0b7d00fe28dbb7a32e95c3c1cb7d6f4fb9aa71d36b94f0e37b14'),
        ('MacOS/P2P_AEx','9404542a17eced27f001bcdaa446409e5e0d920a9c1a91a637abf6a67ed22648'),
        ('FrameworksX86/liblvmedia.dylib','69e34448754aec9864908d0022ebb00d9250f778250a9032d84585ef9f986b5e'),
    ]:
        path = EASY7 / file
        if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise AError('Install Easy7 VMS 8.20 for Apple Silicon in Applications to use P2P(A).')
    profile = Path.home() / 'Library/Application Support/ChannelOneA'
    db = profile / 'Db/NvSmart-param.db'
    db.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    if not db.exists():
        # Use the unmodified factory template. Never copy a signed-in Easy7 database.
        archive = ROOT.parent / 'vms820/vms.dmg'
        if not archive.is_file():
            raise AError('The Easy7 factory template requires vms820/vms.dmg on first launch.')
        with tempfile.TemporaryDirectory(dir=folder) as temp:
            tool = shutil.which('7zz') or '/opt/homebrew/bin/7zz'
            if not Path(tool).is_file():
                raise AError('Install 7-Zip (brew install sevenzip) to prepare the Easy7 profile.')
            subprocess.run([tool, 'e', '-y', '-o'+temp, str(archive),
                            'Easy7 VMS Arm EN/Easy7 VMS.app/Contents/MacOS/UpgradeDb/NvSmart.db'],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True, timeout=30)
            template = (Path(temp) / 'NvSmart.db').read_bytes()
            if hashlib.sha256(template).hexdigest() != '36f59ca16813bd0d293d694ec73ca260ccf4c1884777afa4f10aa7ac76d93174':
                raise AError('Unexpected Easy7 version. The P2P(A) adapter requires 8.20.')
            with tempfile.NamedTemporaryFile(dir=db.parent, delete=False) as out:
                out.write(template)
            os.replace(out.name, db)
    for name in ('Frameworks', 'PlugInsX86'):
        (folder / name).symlink_to(EASY7 / name)
    work = folder / 'MacOS'
    work.mkdir()
    libraries = folder / 'FrameworksX86'
    if direct_only:
        # The vendor helper and player resolve dependencies relative to their
        # own paths. Use unchanged private copies with no RTMP implementation.
        libraries.mkdir()
        shutil.copy2(EASY7 / 'MacOS/P2P_AEx', work / 'ChOneAEx')
        for item in (EASY7 / 'FrameworksX86').iterdir():
            if item.name == 'liblvrtmp.dylib':
                continue
            if item.name == 'liblvmedia.dylib':
                shutil.copy2(item, libraries / item.name)
            else:
                (libraries / item.name).symlink_to(item)
        backend = libraries / 'liblvrtmp.dylib'
        shutil.copy2(ROOT / 'p2pa_native/NoRelay.dylib', backend)
        expected = (ROOT / 'p2pa_native/NoRelay.sha256').read_text().strip()
        if hashlib.sha256(backend.read_bytes()).hexdigest() != expected:
            raise AError('Direct-only transport failed verification. Rebuild ChannelOneA.')
    else:
        libraries.symlink_to(EASY7 / 'FrameworksX86')
        (work / 'ChOneAEx').symlink_to(EASY7 / 'MacOS/P2P_AEx')
    # Keep vendor file logging out of the session directory.
    (work / 'log').touch(mode=0o400)
    (work / 'myeasylog.log').symlink_to('/dev/null')
    shutil.copy2(ROOT / 'p2pa_native/ChannelOneA', work / 'ChannelOneA')
    return work


def verify_direct_runtime(folder, group):
    """Fail closed before login if the isolated player mapped another transport."""
    required = {folder / 'MacOS/ChOneAEx', folder / 'FrameworksX86/liblvmedia.dylib',
                folder / 'FrameworksX86/liblvrtmp.dylib'}
    result = subprocess.run(['/usr/sbin/lsof', '-nP', '-a', '-g', str(group), '-d', 'txt', '-Fn'],
                            capture_output=True, text=True, timeout=8)
    names = {p.name for p in required} | {'P2P_AEx'}
    loaded = {Path(line[1:]) for line in result.stdout.splitlines()
              if line.startswith('n/') and Path(line[1:]).name in names}
    if result.returncode or loaded != required:
        raise AError('Cannot verify the direct-only P2P(A) player. Playback blocked.')


class _CameraDelivery:
    """Keep the shared SDK reader moving while each tile decodes in order."""

    def __init__(self, receive):
        self.receive = receive
        self.ready = threading.Condition()
        self.frames = deque(maxlen=12)
        self.stopped = False
        threading.Thread(target=self._run, daemon=True, name='A video').start()

    def __call__(self, frame):
        with self.ready:
            if not self.stopped:
                self.frames.append(frame)
                self.ready.notify()

    def _run(self):
        while True:
            with self.ready:
                self.ready.wait_for(lambda: self.stopped or self.frames)
                if self.stopped:
                    return
                frame = self.frames.popleft()
            try:
                self.receive(frame)
            except Exception:
                # A malformed packet must not prevent the next keyframe decoding.
                continue

    def close(self):
        with self.ready:
            self.stopped = True
            self.frames.clear()
            self.ready.notify()


class Client:
    def __init__(self, *, direct_only=True):
        self.direct_only = direct_only
        self._verified = False
        self.events = Queue()
        self.closed = threading.Event()
        self.write_lock = threading.Lock()
        self.switch_until = 0.0
        self.slots = {}
        self._receiving = set()
        self._routes = {}
        self.ids = itertools.count(1)
        self.runtime = None
        self.proc = None
        self.lockfile = None
        self.recorders = []

    def start(self):
        profile = Path.home() / 'Library/Application Support/ChannelOneA'
        profile.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.lockfile = (profile / 'session.lock').open('a')
        try:
            fcntl.flock(self.lockfile, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise AError('Another Channel One window is using P2P(A).') from None
        self.runtime = tempfile.TemporaryDirectory(prefix='channel-one-a-', dir='/private/tmp')
        work = prepare_runtime(Path(self.runtime.name), direct_only=self.direct_only)
        cmd = [str(work/'ChannelOneA')]
        if self.direct_only:
            cmd.append('--direct-only')
        self.proc = subprocess.Popen(cmd, cwd=work, start_new_session=True,
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL, umask=0o077,
                                     env={'PATH':'/usr/bin:/bin:/usr/sbin:/sbin', 'HOME':str(Path.home())})
        threading.Thread(target=self._read, daemon=True).start()
        self._wait('ready', 28)
        if self.direct_only:
            verify_direct_runtime(work.parent, self.proc.pid)
            self._verified = True

    def _send(self, op, **args):
        line = json.dumps(dict(args, op=op), ensure_ascii=False).encode() + b'\n'
        if len(line) > 16000:
            raise AError('P2P(A) request too long.')
        with self.write_lock:
            if self.closed.is_set() or self.proc is None:
                raise AError('P2P(A) session ended. Sign in again.')
            try:
                self.proc.stdin.write(line)
                self.proc.stdin.flush()
            except (OSError, ValueError):
                raise AError('P2P(A) helper stopped. Sign in again.') from None

    def _read(self):
        pipe = self.proc.stdout
        try:
            while True:
                header = pipe.read(HEADER.size)
                if len(header) != HEADER.size:
                    break
                slot, n = HEADER.unpack(header)
                if not 0 < n <= 4*1024*1024:
                    break
                data = pipe.read(n)
                if len(data) != n:
                    break
                if not slot:
                    event = json.loads(data)
                    if not isinstance(event, dict):
                        break
                    if 'route' in event:
                        slot = event.get('slot')
                        if slot in self.slots:
                            label = {0: 'DIRECT', 1: 'RELAY'}.get(event['route'], 'SDK')
                            self._routes[slot] = (time.monotonic(), label)
                        continue
                    if 'failed' not in event:
                        self.events.put(event)
                        continue
                    slot, data = event['failed'], None
                handler = self.slots.get(slot)
                if handler:
                    if data is not None:
                        self._receiving.add(slot)
                    try:
                        handler(data)
                    except Exception:
                        # A bad packet or a closing tile must not take down other cameras.
                        continue
        except (ValueError, OSError):
            pass
        finally:
            self.closed.set()
            self.events.put({'error':'P2P(A) helper exited. Check Easy7 and Rosetta.'})

    def cancel_login(self):
        self.closed.set()
        self.events.put({'error': 'P2P(A) sign-in cancelled.'})

    def _wait(self, field, timeout=35):
        try:
            event = self.events.get(timeout=timeout)
        except Empty:
            raise AError('Easy7 did not respond. Check your connection and sign in again.') from None
        if 'error' in event:
            raise AError(event['error'])
        if field not in event:
            raise AError(f'P2P(A) device sync failed (code {event.get("listError", "unknown")}).')
        return event[field]

    def login(self, username, password, country):
        self.start()
        if self.closed.is_set():
            raise AError('P2P(A) sign-in cancelled.')
        self._send('login', UserName=username, PassWord=password, CountryCode=country.abbr,
                   Url=country.api_domain, LocalProxyLimit='0')
        code = self._wait('login')
        if code != 200:
            raise AError(f'Easy7 P2P(A) sign-in failed (code {code}). Check your region and account.')
        self._send('list')
        self.recorders = parse_devices(self._wait('devices', 60))
        # Queue recorder login while the user picks a camera. Video remains
        # on demand and still goes through the policy checks in play().
        for recorder in self.recorders:
            self._send('prepare', host=recorder.iot_id)
        return self.recorders

    def switching(self, stable):
        # Keep the SDK cancellation window even when the previous grid was healthy.
        now = time.monotonic()
        self.switch_until = max(self.switch_until, now + (0.55 if stable else 0.8))

    def can_play(self, allow_relay):
        return not self.closed.is_set() and (self._verified if self.direct_only else bool(allow_relay))

    def play(self, host, camera, stream, receive, allow_relay):
        if self.direct_only and not self._verified:
            raise AError('P2P(A) direct-only transport is unavailable.')
        if not self.direct_only and not allow_relay:
            raise AError('Sign in to P2P(A) again for direct-only playback.')
        if stream not in (0, 1) or not any(
            d.iot_id == host and camera in d.cameras for d in self.recorders
        ):
            raise AError('Select a stream from the signed-in P2P(A) camera list.')
        slot = next(self.ids)
        delivery = self.slots[slot] = _CameraDelivery(receive)
        try:
            self._send('play', slot=slot, host=host, channel=camera.iot_id, number=camera.sdk_number,
                       stream=stream, allowRelay=not self.direct_only)
        except Exception:
            self.slots.pop(slot, None)
            delivery.close()
            raise
        return slot

    def sample_route(self, slot, refresh):
        # The SDK reports RELAY while it is still negotiating, even if the
        # RTMP backend is absent. Never carry that sample into live playback.
        if slot in self.slots and slot in self._receiving:
            self._send('refreshRoute' if refresh else 'readRoute', slot=slot)

    def latest_route(self, slot):
        when, label = self._routes.get(slot, (0, 'SDK'))
        return label if slot in self.slots and time.monotonic() - when < 5 else 'SDK'

    def stop(self, slot):
        self._receiving.discard(slot)
        self._routes.pop(slot, None)
        delivery = self.slots.pop(slot, None)
        if delivery is None:
            return
        delivery.close()
        if not self.closed.is_set():
            try:
                self._send('stop', slot=slot)
            except AError:
                pass

    def close(self):
        self._verified = False
        if self.proc:
            try:
                self._send('quit')
            except AError:
                pass
            self.closed.set()
            try:
                self.proc.stdin.close()
            except OSError:
                pass
            try:
                self.proc.wait(timeout=6)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
            try:
                os.killpg(self.proc.pid, signal.SIGTERM)
            except (ProcessLookupError, PermissionError):
                # macOS can report EPERM for an exiting process group after
                # the leader was reaped. Still release the pipes and lock.
                pass
            self.proc.stdout.close()
            self.proc = None
        self.closed.set()
        for slot in list(self.slots):
            self.stop(slot)
        self._receiving.clear()
        self._routes.clear()
        self.recorders = []
        if self.runtime:
            self.runtime.cleanup()
            self.runtime = None
        if self.lockfile:
            self.lockfile.close()
            self.lockfile = None
