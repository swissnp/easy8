# Tiandy direct video investigation

Tested TC-R3120 SPEC I/B/V3.0 with Linux x86-64 NetSDK 5.5.0.0 build 20250325.
The SHA-256 digest of libnvssdk.so was
`8861f7b4c607de95443e0399fd5917c986815f31670a7c4db825939d11a72611`.

## Why the mode 5 request failed

The CLIENTINFO documentation lists P2P as mode 5. The packaged PreviewCtrlDemo omits it. Static inspection of the unmodified library confirmed that both NetClient_StartRecv_V4 and NetClient_StartRecv_V5 reach CLS_ServerList::StartRecv and then CLS_Server::StartRecvVideo for the tested live stream. For modes at or below 5, that routine accepts modes 1 through 3. Modes 4 and 5 return RET_INVALIDPARA (-3) before a video data channel is opened. Higher modes use a separate RTP path. The P2P-named exports in this SDK concern retrieving the vendor app URL. This finding is specific to this SDK build and live receive path.

The authenticated channel 1 substream test returned -3 and 0x1000000C for both mode 5 calls. The TCP control received 560,888 bytes in mode 1. This confirms data reception on the server. It does not establish decoded playback or a direct path to a remote user.

## Directory-assisted callback

The manual's Active Mode guide describes SERVER_REG_ACTIVE with a reachable viewer listener. This is a different connection method from automatic NAT traversal. The test used direct.cpp and callback_test.py with separate directory and viewer processes on one Singapore Droplet. The recorder and viewer each contacted the directory on 6400. The viewer advertised port 6401. Both processes were restricted to the recorder address, loopback and the Droplet's own IP. Only channel 1 substream was requested. No footage was stored.

| Directory address | Peak received on recorder registration socket | Peak received on directory socket from viewer | Viewer result |
| --- | --- | --- | --- |
| Loopback | 272 bytes | 1,120 bytes | Retry after 30 polls |
| Public IPv4 | 272 bytes | 1,136 bytes | Retry after 30 polls |

No recorder-to-viewer connection was observed on 6401. These measurements are per-socket maxima sampled at 250 ms intervals. Both processes shared one public address. The result does not rule out a viewer on a separate reachable network. Neither test validated a phone behind NAT.

## Practical next step

For automatic NAT traversal, ask Tiandy for its client P2P SDK for the target operating system, support for this NVR firmware, direct versus relay status reporting and a relay-disabled policy. For a self-hosted callback experiment, the viewer needs a separate externally reachable listener. A second receiver on the same VPS cannot prove a direct path to the user's device. Until then, only the on-demand TCP route to the VPS has been demonstrated.

The recorder retains its registration target and Guest account. Do not release the VPS IP without first changing or disabling Register Center. No permanent streaming service was installed.

## Follow-up on direct access

The later role 1 directory tests supersede the earlier callback failures above. Two login-only tests authenticated on TCP 6401 with both processes on the VPS. On the Mac the lookup and assignment succeeded but the listener received no TCP connection. The exact point of failure remains unknown. No UDP traversal was demonstrated.

Both public catalog links below served the same English SDK selection from this location. Device Network SDK 5.5.0.0 and Video Playback SDK 5.1.0.0 were listed for Windows and Linux in 32-bit and 64-bit editions. No separate P2P client package was listed. Registration type constants alone do not establish support for initiating a direct session.

- https://abroad.help.tiandycloud.com/server.html
- https://help.tiandycloud.com/server.html

### Question for Tiandy support

Does TC-R3120 SPEC I/B/V3.0 support third-party direct live preview over NAT using the EasyLive P2P service or a self-hosted signaling server? We need a documented client API for macOS arm64 or Linux x86-64 that disables all media relay before login, reports the selected transport and peer, and fails closed when a direct connection is unavailable. Please provide the required firmware versions, SDK package, licensing terms and a minimal example for one live channel. NetSDK 5.5.0.0 build 20250325 rejected NETMODE_P2P in StartRecv_V4 and StartRecv_V5 with -3.
