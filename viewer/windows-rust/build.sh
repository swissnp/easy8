#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$DIR"

# Auto-detect local toolchain (falls back to /private/tmp cross-compile install if present)
if [ -d "/private/tmp/channel-rust" ] && [ -d "/private/tmp/channel-cargo" ]; then
    export RUSTUP_HOME="/private/tmp/channel-rust"
    export CARGO_HOME="/private/tmp/channel-cargo"
    export PATH="/private/tmp/channel-cargo/bin:/private/tmp/llvm-mingw-20261215-ucrt-macos-universal/bin:$PATH"
fi

export CC_x86_64_pc_windows_gnullvm="${CC_x86_64_pc_windows_gnullvm:-x86_64-w64-mingw32-clang}"
export AR_x86_64_pc_windows_gnullvm="${AR_x86_64_pc_windows_gnullvm:-x86_64-w64-mingw32-ar}"

echo "==> Building the Windows P2P(A) helper and checking the factory runtime..."
mkdir -p dist
bash native/build.sh
echo "==> Running unit tests on host..."
cargo test -- --skip live_mtls_get_area_config_list_against_easylive_cloud

echo "==> Cross-compiling Channel One for Windows x64 (x86_64-pc-windows-gnullvm)..."
cargo build --release --target x86_64-pc-windows-gnullvm

echo "==> Assembling portable Windows x64 distribution in $DIR/dist ..."
mkdir -p "$DIR/dist"
files=(channel-one.exe README.txt channel-one.exe.config)
cp native/runtime.config dist/channel-one.exe.config
mkdir -p dist/Microsoft.VC90.CRT
for name in Microsoft.VC90.CRT.manifest msvcr90.dll msvcp90.dll msvcm90.dll; do
    cp "native/Microsoft.VC90.CRT/$name" "dist/Microsoft.VC90.CRT/$name"
    files+=("Microsoft.VC90.CRT/$name")
done
while read -r digest name; do
    if [[ "$name" != lvrtmp.dll ]]; then files+=("p2pa/$name"); fi
done < native/easy7.sha256
cp "$DIR/target/x86_64-pc-windows-gnullvm/release/channel-one.exe" "$DIR/dist/channel-one.exe"

if [ -d "$DIR/dlls" ]; then
    for dll in "$DIR/dlls/"*.dll; do
        cp "$dll" "$DIR/dist/"
        files+=("$(basename "$dll")")
    done
fi

echo "==> Building the decoder and checking shared Windows FFmpeg..."
ffmpeg_files="$(python3 package_ffmpeg.py)"
while IFS= read -r name; do
    files+=("$name")
done <<< "$ffmpeg_files"

cat > "$DIR/dist/README.txt" <<'EOF'
Channel One — Portable Windows x64 Edition (Rust)
=================================================

Quick Start
-----------
1. Extract the entire ZIP, then double-click `channel-one.exe`. Keep the
   libav and p2pa folders beside the viewer. No installation is required.
2. Click "+ EasyLive" to sync both V3 and P2P(A) with one sign-in, or
   "+ LAN / RTSP" to add local Tiandy NVRs or RTSP cameras.
3. Select a recorder and click "Fill grid" to populate the video wall, or
   drag a channel to a tile. Use the arrows to move between pages.

Included Tiandy SDK DLLs (Windows x64)
--------------------------------------
- Keep Microsoft.VC90.CRT and channel-one.exe.config with the viewer.
- p2pv3client.dll (+ libcurl-x64.dll, vcruntime140d.dll, ucrtbased.dll)
  -> EasyLive P2P V3 direct hole-punching & opt-in cloud relay
- NVSSDK.dll (+ RtpClientSDK.dll, OsCore.dll)
  -> Direct LAN Tiandy NVR/IPC connections
- PlaySdkM4.dll / PlaySDK.dll
  -> Stream demuxing & encrypted video decryption (TC_SetVideoDecryptKey)

H.264 / HEVC Decoding & MP4 Recording
-------------------------------------
- libav/channel-video.dll decodes H.264 and HEVC directly in the viewer.
  RTSP and MP4 recording use libav/ffmpeg.exe. Keep libav/ffprobe.exe
  for checking the saved frame count and decoding the first frame.
  No separate FFmpeg installation is required.
- The bundled FFmpeg 9.1 build is distributed under GPLv3.
  See libav/FFmpeg-LICENSE.txt and libav/FFmpeg-README.txt for the license, source
  revision and full build configuration. The original Windows build is at
  https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.1-full_build-shared.7z
  FFmpeg source is at https://github.com/FFmpeg/FFmpeg/commit/74e4393595

Security & Privacy
------------------
- Direct P2P hole-punching is always attempted first.
- Cloud relay fallback is OFF by default and only used if explicitly enabled.
- Remembered EasyLive sessions use Windows Credential Manager. Sign Out removes them.
- Keep me signed in saves the V3 token. Successful P2P(A) sync also saves
  your account password in Credential Manager to log in on the next launch.
  Uncheck it for a temporary session. Stream decrypt keys stay in memory.
- Use P2P(A) only to add an Easy7 sign-in separately from V3.
- To check the interface without connecting to cameras, launch channel-one.exe --demo.
- Keep the p2pa folder with the viewer. It holds the Easy7 8.18.1 runtime.
  P2P(A) is experimental and direct only. The relay switch affects V3 only.
  The A worker runs in a temporary folder with a clean factory profile.
  Cloud login and peer negotiation still need internet access.

Using the grid
--------------
- Drag channels onto the grid or swap two tiles. Views saves named arrangements.
- The last grid reopens automatically. Disable resume from Views to open paused.
- Use each recorder's color swatch for a custom accent.
- Auto quality switches large or maximized tiles to Mainstream. Fit / Fill changes framing.
- Use the interval menu next to Rotate to choose cameras across recorders,
  skip inactive cameras, fill the grid and prefetch the next page.
- Prefetch uses additional bandwidth for up to 3 seconds before each automatic page change.
- Keep recent cameras warm (12s) is enabled by default. Turn it off in the interval menu
  to conserve bandwidth and decoder capacity. Up to 16 direct feeds stay active.
- Auto-reconnect retries a frozen camera after 8 seconds without decoded video.
- Channel One remembers the startup interval for each P2P(A) recorder.
- Press F11 for a grid-only view. Press Esc to return.
EOF

echo "==> Verifying Windows x64 DLL FFI symbol parity..."
python3 - <<'PY'
import re, subprocess, pathlib, shutil
objdump = shutil.which("x86_64-w64-mingw32-objdump") or "/private/tmp/llvm-mingw-20261215-ucrt-macos-universal/bin/x86_64-w64-mingw32-objdump"
dist = pathlib.Path("dist")
src = pathlib.Path("src")
def exports(dll):
    out = subprocess.check_output([objdump, "-p", str(dist / dll)], text=True, errors="ignore")
    return set(re.findall(r"^\s*\d+\s+0x[0-9a-fA-F]+\s+(\S+)\s*$", out, re.M))
nvs_exp, p2p_exp, play_exp = exports("NVSSDK.dll"), exports("p2pv3client.dll"), exports("PlaySdkM4.dll")
lan_syms = re.findall(r'b"([A-Za-z0-9_]+)\\0"', (src / "sdk_lan.rs").read_text())
p2p_all = re.findall(r'b"([A-Za-z0-9_]+)\\0"', (src / "sdk_p2p.rs").read_text())
for dll, syms, exps in [
    ("NVSSDK.dll", lan_syms, nvs_exp),
    ("p2pv3client.dll", [s for s in p2p_all if s.startswith("p2p_")], p2p_exp),
    ("PlaySdkM4.dll", [s for s in p2p_all if s.startswith("TC_")], play_exp),
]:
    miss = [s for s in syms if s not in exps]
    assert not miss, f"Missing symbols in {dll}: {miss}"
    print(f"  {dll:18s}: {len(syms):2d}/{len(syms):2d} symbols verified")
PY

echo "==> Packaging ChannelOne-Windows-x64.zip..."
# Only stage build outputs. A user may have settings or recordings in dist.
archive="$(mktemp "$DIR/.ChannelOne.XXXXXX")"
(cd "$DIR/dist" && zip -q -MM - "${files[@]}") > "$archive"
unzip -tq "$archive"
mv "$archive" "$DIR/ChannelOne-Windows-x64.zip"

ls -lh "$DIR/dist"
file "$DIR/dist/channel-one.exe"
ls -lh "$DIR/ChannelOne-Windows-x64.zip"
echo "==> Done!"
