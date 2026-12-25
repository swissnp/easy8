# Channel One playback review

The independent follow-up reviewer found the six original causes addressed. Their assessment was 8.9/10 for Mac Qt, 8.6/10 for Rust, 9/10 for visual similarity, 8.5/10 for feature parity and 9/10 for Rust decoder optimization. These are subjective scores. The reviewer evaluated the implementation before the last recording safeguards and final packaging checks.

## What changed

- Mac Qt and Rust surface recording failures, including failures during implicit stops. Both check the video track's sample count and decode the first picture before confirming a save.
- Rust queues timestamped frames for an independent writer. An overloaded queue stops accepting new frames, drains the accepted portion and reports the shorter clip. Actual write, verification and encoder failures are errors. Rotated recordings are transformed by the writer.
- Rust monitors the first packet per P2P(A) camera. Continuous unusable traffic can no longer postpone recovery indefinitely. If auto-reconnect is enabled, a missing first picture triggers a channel retry after 30 seconds. The preference updates running workers.
- Every playback event carries its session's identity. A retired session cannot overwrite status, change transport or channel count, supply frames or remove its replacement.
- Rust uses in-process FFmpeg for H.264 and HEVC from the recorder SDKs. Each camera has its own codec, scaler and bounded input queue. RTSP and recording use the bundled command-line tools.
- Duplicate tiles, cached previews and the recording queue share decoded frames. The GPU rotates the displayed image through texture coordinates. A hidden camera keeps its latest frame without a texture upload.
- The Mac rotation menu now supports selected recorders and saved cross-recorder camera lists. The two interfaces still differ in typography, scrolling, disabled controls and picker presentation.

## Decoder measurements

Each feed received the same 60 synthetic H.264 access units at 640 × 360 and 12 fps over five seconds with 250 ms to drain. Both viewers ran on one Apple Silicon Mac. Each row shows the median of three runs. Startup measures time from scheduled first input until all feeds have decoded a picture. The harness exercises decoding and pixel conversion without network negotiation, UI rendering, recording or Windows SDK execution.

| Feeds | Viewer | All started | CPU time | Peak summed RSS | Frames before stop |
|---:|---|---:|---:|---:|---:|
| 8 | Previous Rust | 98 ms | 1.623 s | 188.8 MiB | 472/480 |
| 8 | Updated Rust | 30 ms | 0.842 s | 43.2 MiB | 480/480 |
| 8 | Mac Qt rerun | 17 ms | 1.209 s | 122.6 MiB | 480/480 |
| 16 | Previous Rust | 98 ms | 2.934 s | 376.4 MiB | 944/960 |
| 16 | Updated Rust | 34 ms | 1.192 s | 58.9 MiB | 960/960 |
| 16 | Mac Qt rerun | 23 ms | 1.933 s | 168.8 MiB | 960/960 |

The first updated eight-feed Rust trial took **453 ms** to start. Subsequent trials took 14 and 30 ms. All three results are included. The exact cause of that first spike is unconfirmed. The live Rust application now starts loading the decoder in the background while initializing the interface. The standalone benchmark measures loading on demand.

CPU time includes harness startup and shutdown. Sampling summed resident memory at roughly 350 ms intervals can miss short peaks and count shared pages multiple times in the old multiprocess build. The old decoder could buffer the last frame until shutdown. These short runs cannot establish a long-term drop rate or live network latency.

[Original 8 feeds](benchmarks/before-8.json) · [Original 16 feeds](benchmarks/before-16.json) · [Updated 8 feeds](benchmarks/after-8.json) · [Updated 16 feeds](benchmarks/after-16.json)

## Recording and packaging checks

A real-time synthetic 320 × 180 recording with 60 frames at 12 fps produced [60 readable frames over 5.015 seconds](benchmarks/recording.json). The previous Rust build produced 3.000 seconds. The final run's slowest enqueue took 16.125 microseconds. Requesting stop took 1.042 microseconds, excluding asynchronous finalization. An existing directory at the destination was correctly rejected.

The Mac regression suite passed. The Rust host suite passed 64 tests with one external cloud test excluded. Tests include blocked encoders, overload, malformed files, destination collisions, simulated reconnects, mixed-source playlists and same-codec resolution changes. The Mac launcher and simulated Rust preview passed code-signature checks.

The Windows x64 ZIP contains 80 files. A clean extraction passed CRC, x64 architecture and packaged dependency checks. Checks covered 47 pinned P2P(A) runtime files, five bridge exports and 1,889 FFmpeg imports. The package omits local settings, recordings and the optional vendor relay library. SHA-256 is `7680f4759d124652561bca6992ad4460e63020264b6a3c22828f831336df5d97`.

Native Windows startup, Windows Credential Manager persistence and live V3 and P2P(A) playback remain unverified in this run. Verify these on Windows before release, including sustained 16-camera playback, a recording during quality changes and repeated cold and warm switches. The ZIP is approximately 123 MiB and exceeds GitHub's regular 100 MiB file limit.
