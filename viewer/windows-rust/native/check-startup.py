"""Exercise the same pre-login boundary in a fresh Windows test folder."""
import hashlib, os, random, shutil, struct, subprocess, tempfile, zipfile
from pathlib import Path
from threading import Timer

root = Path(os.environ['RUNNER_TEMP'])
with tempfile.TemporaryDirectory(dir=root) as folder:
    work = Path(folder)
    (work / 'Db').mkdir()
    (work / 'myeasylog.log').mkdir()
    (work / 'log').touch()
    shutil.copytree('native/Microsoft.VC90.CRT', work / 'Microsoft.VC90.CRT')
    shutil.copyfile('native/runtime.config', work / 'ChOneAEx.exe.config')
    (work / 'UpgradeDb').mkdir()
    with zipfile.ZipFile('ChannelOne-Windows-x64.zip') as z:
        for line in Path('native/easy7.sha256').read_text().splitlines():
            sha, name = line.split('  ')
            if name.lower() == 'lvrtmp.dll':
                continue
            data = z.read('p2pa/' + name)
            if hashlib.sha256(data).hexdigest() != sha:
                raise ValueError('Runtime checksum mismatch')
            if name == 'NvSmart.db':
                (work / 'UpgradeDb/NvSmart.db').write_bytes(data)
                (work / 'Db/NvSmart.db').write_bytes(data)
                (work / 'Db/NvSmart-param.db').write_bytes(data)
            else:
                (work / ('ChOneAEx.exe' if name == 'P2P_AEx.exe' else name)).write_bytes(data)
    shutil.copyfile(root / 'ChannelOneA.exe', work / 'ChannelOneA.exe')
    shutil.copyfile(root / 'NoRelay.dll', work / 'lvrtmp.dll')
    import ctypes
    ctypes.windll.kernel32.SetErrorMode(3)
    for dll in ['msdmo.dll','lvmedia.dll','libfaac.dll']:
        try:
            lib = ctypes.WinDLL(dll if dll=='msdmo.dll' else str(work / dll))
            print('Library check', dll, 'loaded')
            import _ctypes
            _ctypes.FreeLibrary(lib._handle)
            del lib
        except OSError as e:
            print('Library check',dll, e.winerror)
    def observe():
        for image in ['ChOneAEx.exe', 'P2P_AEx.exe']:
            proc=subprocess.run(['tasklist','/FI','IMAGENAME eq '+image,'/NH'],capture_output=True)
            print('Player running',image,image.lower().encode() in proc.stdout.lower())
    # Release probe modules before the isolated player starts.
    if 'lib' in locals():
        import _ctypes
        _ctypes.FreeLibrary(lib._handle)
    child = subprocess.Popen([work / 'ChannelOneA.exe'], cwd=work, stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                             creationflags=subprocess.CREATE_NO_WINDOW)
    inspector=Timer(6, observe)
    inspector.start()
    timeout = Timer(16, child.kill)
    timeout.start()
    try:
        child.stdin.write(struct.pack('<I', random.randint(40000,59000)))
        child.stdin.flush()
        while True:
            header = child.stdout.read(12)
            if len(header) != 12:
                print('Runtime files', [(f.suffix, f.stat().st_size) for f in work.rglob('*') if f.suffix.lower() in ('.db','.log','.ini') and f.is_file()])
                print('Early exit 0x%08X' % (child.wait(3) & 0xffffffff))
                try:
                    trial = subprocess.Popen([work / 'ChOneAEx.exe'], cwd=work, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=subprocess.CREATE_NO_WINDOW)
                    try:
                        print("Player exit 0x%08X" % (trial.wait(3) & 0xffffffff))
                    except subprocess.TimeoutExpired:
                        trial.kill()
                        trial.wait()
                        print("Player launch successful")
                except OSError as e:
                    print("Player launch error",e.winerror)
                raise SystemExit(1)
            kind, arg, size = struct.unpack('<III', header)
            if size or kind not in [0,5]:
                raise SystemExit('Unexpected startup response')
            if kind == 0:
                print('PASS direct-only player verified before sign-in')
                child.stdin.write(struct.pack('<I', 5))
                child.stdin.flush()
                if child.wait(4):
                    raise SystemExit('Worker shutdown failed')
                break
            print('Startup phase', arg)
    finally:
        inspector.cancel()
        timeout.cancel()
        if child.poll() is None:
            child.kill()
        child.wait()
