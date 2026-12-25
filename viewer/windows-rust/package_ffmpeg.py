"""Stage the x64 shared FFmpeg build, compile the decoder and print the ZIP manifest.

For offline builds pass the upstream .7z archive once to populate target/.
Only verified archives are cached. Extract fresh headers and DLLs together on
every build to keep the C bridge and the runtime ABI in sync.
"""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
RELEASE = "ffmpeg-9.1-full_build-shared"
URL = f"https://www.gyan.dev/ffmpeg/builds/packages/{RELEASE}.7z"
# https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-full-shared.7z.sha256 for 9.1
ARCHIVE_SHA256 = "6bc6f09cd4379ed914489728044c1e0115861a9d47f7a1c07d71b8bec02708d7"
# ffmpeg.exe (RTSP and recording) imports all seven libraries. The bridge
# shares this installation but only loads codec, util, scale and resample.
BINARIES = (
    "ffmpeg.exe", "ffprobe.exe", "avcodec-63.dll", "avdevice-63.dll", "avfilter-12.dll",
    "avformat-63.dll", "avutil-61.dll", "swresample-7.dll", "swscale-10.dll",
)
BRIDGE = "channel-video.dll"
NOTICES = {"LICENSE": "FFmpeg-LICENSE.txt", "README.txt": "FFmpeg-README.txt"}


def verified(path):
    if not path.is_file():
        return False
    digest = hashlib.sha256()
    with path.open("rb") as src:
        for chunk in iter(lambda: src.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest() == ARCHIVE_SHA256


def cache_archive(archive, tmp):
    cache = ROOT / "target" / f"{RELEASE}.7z"
    if archive is None and verified(cache):
        return cache
    candidate = tmp / cache.name
    if archive is None:
        subprocess.run([
            "curl", "--fail", "--silent", "--show-error", "--location",
            "--proto", "=https", "--retry", "2", "--connect-timeout", "20",
            "--max-time", "300", "--output", str(candidate), URL,
        ], check=True)
    else:
        shutil.copyfile(archive, candidate)
    if not verified(candidate):
        raise SystemExit(f"FFmpeg archive failed SHA-256 verification. Expected {cache.name}.")
    candidate.replace(cache)
    return cache


def check_abi(folder):
    exports = {}
    imports = []
    for name in (*BINARIES, BRIDGE):
        data = subprocess.check_output(
            ["x86_64-w64-mingw32-objdump", "-p", folder / name], text=True, errors="replace"
        )
        if "file format coff-x86-64" not in data:
            raise SystemExit(f"Expected x64 Windows binary for {name}")
        exports[name] = set(re.findall(r"^\s*\d+\s+0x[\da-f]+\s+(\S+)", data, re.M))
        for block in data.split("DLL Name: ")[1:]:
            dll = block.splitlines()[0].strip().lower()
            if dll.startswith(("av", "sw")) and re.search(r"-\d+\.dll$", dll):
                symbols = set(re.findall(r"^\s*\d+\s+(\w+)$", block, re.M))
                imports.append((name, dll, symbols))
    for name, dll, symbols in imports:
        missing = symbols - exports.get(dll, set())
        if not symbols or missing:
            raise SystemExit(f"Unresolved FFmpeg imports in {name} from {dll}: {sorted(missing)}")
    required = set(re.findall(r'b"(video_\w+)"', (ROOT / "src/video.rs").read_text()))
    if not imports or not required or required - exports[BRIDGE]:
        raise SystemExit(f"Decoder ABI check failed. Missing exports: {required - exports[BRIDGE]}")
    print(f"Verified {len(required)} decoder exports and {sum(len(s) for _, _, s in imports)} "
          "FFmpeg imports.", file=sys.stderr)


def stage(archive):
    extractor = shutil.which("7zz") or shutil.which("7z")
    if not extractor:
        raise SystemExit("Install 7-Zip (7zz or 7z) to extract the Windows FFmpeg build.")
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    dist = ROOT / "dist" / "libav"
    dist.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as folder:
        tmp = Path(folder)
        cached = cache_archive(archive, tmp)
        subprocess.run([extractor, "x", "-y", f"-o{tmp}", cached], check=True, stdout=subprocess.DEVNULL)
        sdk = tmp / RELEASE
        binaries = sdk / "bin"
        subprocess.run([
            os.environ.get("CC_x86_64_pc_windows_gnullvm", "x86_64-w64-mingw32-clang"),
            "-std=c11", "-O3", "-Wall", "-Wextra", "-shared", ROOT / "native/video.c",
            "-I", sdk / "include", "-L", sdk / "lib", "-lavcodec", "-lavutil", "-lswscale",
            "-o", binaries / BRIDGE,
        ], check=True)
        check_abi(binaries)
        for name in (*BINARIES, BRIDGE):
            (binaries / name).replace(dist / name)
            print(f"libav/{name}")
        for source, name in NOTICES.items():
            (sdk / source).replace(dist / name)
            print(f"libav/{name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, help=f"path to {RELEASE}.7z")
    stage(parser.parse_args().archive)
