#!/usr/bin/env bash
# Add the offline tests to a copy of the distribution without altering the release.
set -euo pipefail
cd "$(dirname "$0")"
cargo build --offline --locked --release --target x86_64-pc-windows-gnullvm --example check-windows
python3 - <<'PY'
from pathlib import Path
import shutil, tempfile, zipfile
release = Path("ChannelOne-Windows-x64.zip")
checker = Path("target/x86_64-pc-windows-gnullvm/release/examples/check-windows.exe")
bundle = Path("ChannelOne-Windows-Test-x64.zip")
with tempfile.TemporaryDirectory(dir=".") as temp:
    output = Path(temp) / bundle.name
    shutil.copyfile(release, output)
    with zipfile.ZipFile(output, "a", compression=zipfile.ZIP_DEFLATED) as archive:
        archive.write(checker, "check-windows.exe")
        archive.writestr("Test-P2PA.cmd", (
            '@echo off\r\n"%~dp0check-windows.exe" --check-p2pa\r\n'
            'set "status=%errorlevel%"\r\npause\r\nexit /b %status%\r\n'))
        archive.writestr("START-HERE.txt", (
            "Windows 10 or 11 x64. Extract all files to a writable local folder.\r\n"
            "For P2P(A) startup, double-click Test-P2PA.cmd. It stops before sign-in.\r\n"
            "For the separate viewer and recording tests, follow the steps below.\r\n"
            "Double-click check-windows.exe. Keep this desktop unlocked until the demo closes.\r\n"
            "Look in the new test-... folder for results.txt. Only that text file is needed for support.\r\n"
            "The other two files are an image of the simulated viewer and a synthetic MP4 clip.\r\n"
            "The offline checks do not access your sign-in or cameras.\r\n"
            "If the report is missing, note the Windows error and which step stopped.\r\n"
            "Launch channel-one.exe separately for normal use.\r\n"))
    with zipfile.ZipFile(release) as before, zipfile.ZipFile(output) as after:
        assert after.testzip() is None
        assert len(after.namelist()) == len(set(after.namelist())) == len(before.namelist()) + 3
        for name in before.namelist():
            assert after.read(name) == before.read(name), name
        assert after.read("check-windows.exe") == checker.read_bytes()
        print(len(before.namelist()), "original files unchanged")
    output.replace(bundle)
print(bundle, bundle.stat().st_size, "bytes")
PY
