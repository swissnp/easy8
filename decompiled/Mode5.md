# NETMODE_P2P (5) on Tiandy Linux x64 NetSDK 5.5.0.0

**Result** — The ordinary live preview paths through NetClient_StartRecv_V4 and NetClient_StartRecv_V5 reject network mode 5 in the client. Neither invokes a P2P connection routine for this request.

## Reconstructed branch

The following is a normalized excerpt of the decompiled logic. It assumes a supported video channel, no network file and an ordinary live preview request. Names come from the ELF debug variables and SDK headers. Logging and unrelated checks are omitted.

```cpp
// Inner_StartRecv and Inner_StartRecvEx
if (iFlag == 0x100 && iNetMode != 1 && iNetMode <= 5) {
    SetSdkLastError(0x1000000C);
    return -1;  // special third-stream flag, not used in our test
}

// CLS_Server::StartRecvVideo, ordinary preview
if (iNetMode > 5) {
    // Separate RTP handling and additional checks.
} else {
    if (iStreamNo < 0 || iStreamNo > 1) return -3;
    if (iNetMode <= 0 || iNetMode > 3) return -3;
    // Only modes 1 through 3 reach GetDataChan here.
}
```

## Trace for the actual request

The Guest requested camera 1 (zero-based channel 0), substream 1, flag 0 and network mode 5.

| ELF virtual address | Evaluation | Outcome |
| --- | --- | --- |
| 0x32768e | Read iNetMode from internal field 0x11c | 5 |
| 0x3277ea | Is the mode at most 5? | Yes, continue to the ordinary channel checks |
| 0x327882 | Is the stream number in 0 through 1? | Yes, substream 1 |
| 0x3278fd | Is the mode positive? | Yes |
| 0x327903 | Is it at most 3? | No, log the range error |
| 0x32796e | Return 0xfffffffd as a signed 32-bit value | -3, RET_INVALIDPARA |

The debug line table maps the range check to Realize_mini/CLS_Server_mini.cpp line 2706. The live test returned -3 and the SDK reported 0x1000000C. The special flag branch above was not taken.

## Two different values named 5

In Server_StartRecv.c.txt the comparison v30 == 5 selects StartRecvCap. That variable is the stream number (offset 0x134). It does not select network mode 5 (offset 0x11c). The actual mode test is in StartRecvVideo.c.txt, lines 81–84, 110 and 133–142.

## Scope

The decompilation establishes behavior for these Linux live preview paths. It cannot establish how the vendor's mobile apps connect, or whether a separate client SDK is available. The Linux binary and the receiver were not modified. No P2P handshake is reached on this path, so there is no direct connection protocol to recover from the mode-5 branch.
