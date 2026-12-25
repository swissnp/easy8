# Windows x64 comparison with Linux x64

Tiandy Device Network SDK 5.5.0.0 build 20250325. Static inspection only. No Windows DLL was executed. The downloaded Windows x64 ZIP passed its internal CRC checks. No vendor-provided signature or checksum was verified.

**Conclusion** — Switching to Windows x64 will not enable mode 5 for the V4 or V5 live-preview calls tested on Linux. Both builds reject it at the same logged source location, Realize_mini/CLS_Server_mini.cpp line 2706. This establishes the behavior of the two preview paths. It does not cover the separate vendor applications or undocumented partner SDKs.

Windows NVSSDK.dll SHA-256 is f0e32dc1abf74ed32ec127e1f284d9d4146c595ea65c777ad84898ee13787aa1.

## Evidence

The Windows package defines NETMODE_P2P as 5. Its bundled manual has the same SHA-256 as the Linux manual. No named P2P session initializer appeared in the scanned Windows DLL exports.

The direct calls in both Windows paths were checked using Capstone. The addresses below are relative to the DLL image base.

| Entry | Wrapper | Shared dispatcher | Server receive | StartRecvVideo |
| --- | --- | --- | --- | --- |
| V4 0x2f8440 | 0x2f8170 | 0x2f0200 | 0x2e2b90 | 0x2e43b0 |
| V5 0x2f89b0 | 0x2f8560 | 0x2f0200 | 0x2e2b90 | 0x2e43b0 |

Read Win_StartRecvVideo.c.txt lines 98–132 with Windows-mode.asm. The mode field at offset 0x11c is copied to a stack variable at 0x2e44ff. Modes below 6 enter the ordinary video branch. After validation of the stream number, the branch permits modes 1 through 3. Mode 5 returns signed -3 at 0x2e47d7 before a data channel opens. Linux uses equivalent checks. The pseudocode is inferred, and generated types, names and arguments may be inaccurate.

## Reproduction

With the official original x64 archive under Downloads, run catalog.py then extract_windows.py in a Python environment with angr 10.0.9, pefile and capstone. The scripts read the packaged DLL without loading it into a Windows process. No binaries, recordings or credentials are in this report archive.
