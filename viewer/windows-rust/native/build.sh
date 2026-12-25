#!/usr/bin/env bash
set -euo pipefail
python3 native/stage.py
x86_64-w64-mingw32-clang++ -O2 -Wall -Wextra -static -std=c++17 native/bridge.cpp -o dist/p2pa/ChannelOneA.exe
x86_64-w64-mingw32-clang -O2 -shared -Wl,--export-all-symbols ../p2pa_native/no_relay.c -o dist/p2pa/NoRelay.dll
python3 - <<'PY'
import subprocess, re
def inspect(file):
    return subprocess.check_output(['x86_64-w64-mingw32-objdump','-p','dist/p2pa/'+file],text=True)
backend=inspect('NoRelay.dll')
required=set(re.findall(r'^\s*\d+\s+((?:RTMP|AMF)\w+)',inspect('lvmedia.dll'),re.M))
provided=set(re.findall(r'^\s*\d+\s+0x[0-9a-f]+\s+((?:RTMP|AMF)\w+)',backend,re.M))
assert required and required <= provided, required-provided
assert all(s.lower().startswith(('api-ms-win-crt-', 'kernel32.dll')) for s in re.findall(r'DLL Name: (\S+)',backend))
print(f'P2P(A) direct-only backend covers {len(required)} imports')
PY
