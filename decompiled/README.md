# Tiandy Linux x64 live video receive path

**Finding** — This build rejects mode 5 for the ordinary live preview request before opening its data channel. This is a client-side check. Changing the VPS firewall, camera password or stream bitrate cannot change the result of this check.

## Reading the decompilation

Start with StartRecvVideo.c.txt, lines 81–84, 110 and 133–142. The original debug information identifies Realize_mini/CLS_Server_mini.cpp, lines 2685 and 2706. The file name does not establish that a different SDK edition exists. These are inferred C-like listings. Generated argument lists, signedness, pointers, and temporary names may be inaccurate. They are not buildable replacements for the SDK.

| Entry | Intermediate | Shared path |
| --- | --- | --- |
| V4 | Inner_StartRecv | ServerList_StartRecv → Server_StartRecv → StartRecvVideo |
| V5 | Inner_StartRecvEx | ServerList_StartRecv → Server_StartRecv → StartRecvVideo |

| Decompiled variable | Internal CLIENTINFO_EX field offset | Name from debug data |
| --- | --- | --- |
| v9 | 0x008 | iChanNo |
| v8 | 0x11c | iNetMode |
| v7 | 0x134 | iStreamNo |
| v6 | 0x138 | iFlag |

### Simplified decision after channel and stream support checks

```text
if network mode > 5
    route to RTP handling with further checks
else
    reject stream numbers outside 0 through 1
    reject network modes outside 1 through 3
    obtain the ordinary data channel
```

For mode 5, the second rejection returns signed -3 (0xfffffffd). The earlier V4 and V5 experiments also reported 0x1000000C, invalid argument. Modes 1–3 passing this check does not establish successful transport. Only TCP mode 1 was verified for video. Active-mode login is separate from the media transport setting.

The library is unmodified. This analysis covers seven functions from libnvssdk.so, build 5.5.0.0 (20250325), SHA-256 8861f7b4c607de95443e0399fd5917c986815f31670a7c4db825939d11a72611. Run extract.py with angr 10.0.9 and the matching binary in ../lib. The script reads the file without executing the SDK. For a second check, see mode-check.asm and debug-names.txt.

## Vendor question

Does the TC-R3120 SPEC I/B/V3.0 support a third-party P2P client on Linux, macOS, Android, iOS or the web? Please provide the supported SDK and a sample for device-ID login, NAT traversal, direct-versus-relayed status, and disabling relay fallback. Does it require Tiandy-hosted signaling, and can it use a self-hosted directory? The Linux x64 NetSDK 5.5.0.0 live-preview path rejects NETMODE_P2P with RET_INVALIDPARA in both V4 and V5.
