"""Exercise the same pre-login boundary in a fresh Windows test folder."""
import hashlib, os, random, shutil, struct, subprocess, tempfile, zipfile
from pathlib import Path
from threading import Timer

root = Path(os.environ['RUNNER_TEMP'])
def test(variant):
    print('Startup phase test',variant)
    with tempfile.TemporaryDirectory(dir=root) as folder:
        check(variant,Path(folder))

def check(variant,work):
    (work / 'Db').mkdir()
    if variant == 'blocked-log':
        (work/'log').touch()
    else:
        (work/'log').mkdir()
    if variant == 'blocked-myeasylog':
        (work/'myeasylog.log').mkdir()
    shutil.copytree('native/Microsoft.VC90.CRT', work / 'Microsoft.VC90.CRT')
    shutil.copyfile('native/runtime.config', work / 'ChOneAEx.exe.config')
    if variant != 'no-upgrade': (work / 'UpgradeDb').mkdir()
    with zipfile.ZipFile('ChannelOne-Windows-x64.zip') as z:
        for line in Path('native/easy7.sha256').read_text().splitlines():
            sha, name = line.split('  ')
            if name.lower() == 'lvrtmp.dll':
                continue
            data = z.read('p2pa/' + name)
            if hashlib.sha256(data).hexdigest() != sha:
                raise ValueError('Runtime checksum mismatch')
            if name == 'NvSmart.db':
                if variant != 'no-upgrade': (work / 'UpgradeDb/NvSmart.db').write_bytes(data)
                (work / 'Db/NvSmart.db').write_bytes(data)
                (work / 'Db/NvSmart-param.db').write_bytes(data)
            else:
                (work / ('ChOneAEx.exe' if name == 'P2P_AEx.exe' else name)).write_bytes(data)
    shutil.copyfile(root / 'ChannelOneA.exe', work / 'ChannelOneA.exe')
    shutil.copyfile(root / 'NoRelay.dll', work / 'lvrtmp.dll')
    child = subprocess.Popen([work / 'ChannelOneA.exe'], cwd=work, stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                             creationflags=subprocess.CREATE_NO_WINDOW)
    timeout = Timer(12, child.kill)
    timeout.start()
    try:
        child.stdin.write(struct.pack('<I', random.randint(40000,59000)))
        child.stdin.flush()
        while True:
            header = child.stdout.read(12)
            if len(header) != 12:
                print('Early exit 0x%08X' % (child.wait(3) & 0xffffffff))
                raise SystemExit(1)
            kind, arg, size = struct.unpack('<III', header)
            if size or kind not in [0,5]:
                raise SystemExit('Unexpected startup response')
            if kind == 0:
                print('PASS direct-only player verified before sign-in')
                child.stdin.write(struct.pack('<I', 5))
                child.stdin.flush()
                if child.wait(7):
                    raise SystemExit('Worker shutdown failed')
                print('PASS shutdown',variant)
                break
            print('Startup phase', arg)
    finally:
        timeout.cancel()
        if child.poll() is None:
            child.kill()
        child.wait()


for variant in ['normal','no-upgrade','blocked-myeasylog','blocked-log']:
    try:
        test(variant)
    except (Exception,SystemExit) as exc:
        print('Startup phase test failed',variant,type(exc).__name__)
        if variant=='normal': failed=True
if globals().get('failed'): raise SystemExit(1)
