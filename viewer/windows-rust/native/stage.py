"""Stage the clean Easy7 8.18.1 x64 factory files used by the isolated A adapter."""
from pathlib import Path
import hashlib, subprocess, re, shutil, sys

root = Path('../../easy7-win/files')
dest = Path('dist/p2pa')
objdump = shutil.which('x86_64-w64-mingw32-objdump')
files = {p.name.lower(): p for p in root.iterdir() if p.is_file()}

# The flattened installer contains a 32-bit copy. Use Microsoft's x64
# 14.44 redistributable (https://aka.ms/vs/17/release/vc_redist.x64.exe).
files['msvcp140_1.dll'] = Path('native/msvcp140_1.dll')

def imports(path):
    with path.open('rb') as binary:
        binary.seek(60)
        binary.seek(int.from_bytes(binary.read(4), 'little'))
        if binary.read(6) != b'PE\0\0\x64\x86':
            raise RuntimeError(f'Expected an x64 Windows binary at {path}')
    out = subprocess.check_output([objdump, '-p', path], text=True, errors='replace')
    return re.findall(r'DLL Name: (\S+)', out)

needed = {}
def stage(name):
    if name.lower() in needed:
        return
    src = files[name.lower()]
    needed[name.lower()] = src
    for dll in imports(src):
        if dll.lower() in files:
            stage(dll)

for item in ('P2PSDK_A.dll','P2P_AEx.exe','NvParam.dll','NvRpc.dll','NvTaskPool.dll',
             'NvLog.dll','NvDaoC.dll','sqlite3.dll','PlaySdkM4.dll'):
    stage(item)
needed['nvsmart.db'] = files['nvsmart.db']
assert 'lvrtmp.dll' in needed
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
manifest = Path('native/easy7.sha256')
entries = ''.join(f'{digest(p)}  {p.name}\n' for _, p in sorted(needed.items()))
if '--list' in sys.argv:
    print(entries)
    print(sum(p.stat().st_size for p in needed.values())//1024**2, 'MiB')
    sys.exit()
if entries != manifest.read_text():
    raise RuntimeError('Expected unmodified Easy7 8.18.1 x64 factory files')
dest.mkdir(exist_ok=True)
for src in needed.values():
    if src.name.lower() != 'lvrtmp.dll':
        shutil.copyfile(src, dest / src.name)
