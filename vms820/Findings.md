# Easy7 VMS 8.20.0 for Apple Silicon

The [vendor download catalog](https://help.tiandycloud.com/software.html?page=Easy7) listed MD5 36CE41C37488ACA3E5D9DA4294EEBA44 for the downloaded archive. The digest matched. Inspection was offline, with the disk image mounted read-only.

## Using the client

[Manual](Easy7-manual.pdf), printed pages 10–11 (PDF 23–24), covers P2P account login and device sync. Printed page 23 (PDF 36) describes a separate device-ID option. Neither page promises a relay-free media path.

## Native implementation

### Shared sign-in and Auto Login

In the Apple Silicon 8.20 login module, enabling **Auto Login** checks **Save Password** (`on_qchkAutoLogin_stateChanged`, 0x18cec). Clearing **Save Password** turns off automatic login. On success, `DealP2PLoginRes` (around 0x17030) supplies the password or an empty field to `UpdateP2PLoginInfo`. The presenter stores the region and account information per user in `P2PLoginInfo`.

The startup path (0x3a8c0) calls `GetP2pLoginInfo`, resolves the region URL and calls `LoginP2pServerByAccount`. The shared account callback invokes `LoginP2pA` (0x338d4 and 0x33930). This explains why the two device lists require only one prompt. These observations come from the installed code and factory schema. No signed-in Easy7 profile was needed.

Channel One keeps the V3 session and the A login separate in macOS Keychain. Only the A login needs the original account name and password on restart. The V3 display caption can differ from the typed login.

### P2P account(A) and P2P account(V3)

The Easy7 device list supplied on 24 December 2026 shows six NVRs. Two use **P2P account(A)** and four use **P2P account(V3)**. This matches the four recorders previously visible in Channel One.

The Mac 8.20 installer contains separate `libP2PSDK_A.dylib`, `libP2PSDK_T.dylib` and `libP2PSDK_V3.dylib` components plus a `P2P_AEx` helper. The login module has distinct `LoginP2pA` and `PraseP2PADevList` routines. The Windows Easy7 distribution also includes `P2PSDK_A.dll` and `P2P_AEx.exe`. The screenshot points specifically to the A integration. There is no evidence here that these two recorders use the T adapter.

Channel One now uses a separate [A client](../viewer/p2pa.py) on Apple Silicon. The [native adapter](../viewer/p2pa_native/bridge.mm) runs the installed 8.20 plugin in a helper process with its own factory profile. It uses the SDK sign-in and device-list callbacks. A discovery returned two recorders with 8 and 10 channels. Channel IDs come from the child records in `chanlist.data`. Easy7 reads the last four hexadecimal digits of the child device name to obtain its channel number.

The window-based decoder returned no frames without a playback window. The adapter instead subscribes to the SDK's local stream callback, matches recorder, channel and connection, and passes compressed video to Channel One's existing decoder. With relay permitted, channel 1 on both recorders decoded at 704 × 576 on Substream and 1920 × 1080 on Mainstream. Channels 2 and 3 streamed simultaneously on both recorders at 704 × 576. Switching back to channel 1 also worked. Testing used frame counts and dimensions without displaying or saving footage.

Easy7's AEx helper queries the main player for `GetPlayLinkType` and maps `LV_STREAM_CONNECT_TYPE_RELAY` to 1 and the other player responses to 0. The underlying library also uses relay as its fallback when a peer connection has yet to form. The A plugin caches that flag on the channel. The adapter registers the host for asynchronous replies, marks the local cache unknown before querying, and reads the result after a short delay. The tile requires both a recent report and recent decoded frames. The default cache value of zero alone cannot establish a direct route. This query cannot distinguish LAN, NAT traversal or IPv6, or tell us the route of a substream.

During a live test of the first main stream on each recorder, both reported direct at the 4, 7, 12, 18 and 25 second samples. On two short grid tests one recorder stayed on relay while the other switched to direct. In a separate 45-second grid test both reported relay with decoded frames at two seconds, direct by three seconds, and direct through the final sample at 1920 × 1080. Disabling relay closed both streams.

### Direct-only P2P(A) on macOS

The 8.20 media SDK starts RTMP while it negotiates a peer connection. Its receive loop can continue on P2P when RTMP setup fails. For direct-only sign-ins Channel One stages unchanged copies of the helper and media SDK in a private temporary directory with a [network-free RTMP backend](../viewer/p2pa_native/no_relay.c). This backend returns failure during RTMP URL setup. Its only external dependencies are memory allocation, free and abort. The adapter validates the tested binaries and checks the helper process group's loaded player and backend paths before sign-in. The installed Easy7 files remain unchanged.

With this backend, channel 1 on each recorder delivered 1920 × 1080 video, with 570 and 591 decoded frames at the 25-second sample. Both reported direct after negotiation. The grid also switched both players to 704 × 576 and back. The initial connection flag can say relay before any video arrives even with no RTMP implementation. Route sampling now starts after the first video packet. Substream uses the same RTMP restriction, but the SDK exposes no separate substream route report. These checks establish the behavior of the tested 8.20 transport, not independence from cloud login or signaling.

The [V3 client](../viewer/easylive.py) handles the other cloud account type. The Windows Rust viewer has a separate [A client](../viewer/windows-rust/src/p2pa.rs) and [x64 adapter](../viewer/windows-rust/native/bridge.cpp). It targets the Easy7 8.18.1 factory files in [the manifest](../viewer/windows-rust/native/easy7.sha256). The Windows DLL exports the task interface and host factory. Its MSVC object layout differs from the Mac SDK. The adapter uses version-specific callback layouts and host and channel methods in an isolated process. It checks for the private player and network-free RTMP backend before accepting sign-in data. Offline tests cover the Rust pipe protocol and the Windows imports. The Windows plugin, live video and Credential Manager require testing on Windows.

### A camera startup on 25 December

After discovery the adapters now initialize recorder sessions before a tile requests playback. The camera itself opens only on a stream request. Each camera has a bounded packet queue and an independent decoder. A failed camera in a grid can retry without reopening healthy channels.

In a direct-only Mac test of one A recorder, startup and discovery took 11.63 seconds. A substream request immediately after discovery delivered its first compressed packet in 1.56 seconds and first decoded frame in 1.57 seconds. The check decoded 45 frames at 704 × 576 without displaying or saving video. This is one measurement, with no comparable pre-change timing.

### Switching between A recorders on 25 December

I checked the installed Mac 8.20 playback binaries using focused decompilation and ARM64 disassembly. Addresses below are local to each library. The Windows adapter uses a different Easy7 release.

- In `libModuleRealplay.dylib`, `CLS_RealplayPresenter::BatchPlay` (0xf04f4) sets `BatchPlayStream`. The checked-camera handler `CLS_FrmVideoPage::SlotCheckedStatusChangedQueue` (0xb894c) binds an action UUID and a tree node before submitting `StartVideo` through `TaskRequest` (0xba534–0xba56c). It also submits `stopVideo` (0xba758–0xba778). In `libModuleVideo.dylib`, `StartPlayVideoResultHandler` (0x3fa70) checks the result and passes the successful request to the video widget (0x40798).
- A separate tree-change task (0xdece4, 0xdef60) has a 100 ms interval. Its loop (0xdfadc) invokes `SlotStartOrStopPlay`, which is just a return instruction at 0xeba48. This timer gives no evidence of a delay between camera opens.
- In `libP2PSDK_A.dylib`, `StartPlay` (0xedf4) looks up the stream's connection ID and records connection information. `StopPlay` (0x12944) removes channel, video header, start time and connection records. `StartCheckStreamThream` (vendor spelling, 0x5df54) registers `ThreadCheckStream` (0x5a198) with an interval of 9,000 ms at 0x5e234. The check considers elapsed time and channel state. For a qualifying connection it calls `DealPlayLimitTimeOut` with `stop` and then `play` for that connection ID (0x5a588–0x5a694). The interval alone does not predict a camera's recovery time.

Channel One starts the first camera immediately, waits for a video packet or up to three seconds, then spaces further requests to that recorder. The initial test used a 300 ms interval. Changing the grid cancels remaining opens. With auto-reconnect enabled, a camera that sends no initial packet for seven seconds gets an individual retry after a short pause. Subsequent attempts and established streams use the existing 25-second silence timeout.

I drove the Mac recorder list and Fill grid button with Qt mouse events in an offscreen 16-tile window. Relay was disabled. With simultaneous starts, the eight-channel recorder delivered 0, 0 and 5 live tiles on three visits. The ten-channel recorder delivered 4 and 7. Spacing alone improved startup but one later grid stalled. With the bounded first-camera wait, all seven sustained visits filled the grid, including the return after two 450 ms switches. Each visit ended with every assigned tile receiving decoded frames within the preceding 1.5 seconds. The measured first-frame range was 1.48–2.56 seconds and the last tile started in 4.88–7.65 seconds. These timings include the sidebar click and a 90 ms pause before Fill grid. Account discovery was separate. No footage was saved.

#### 150 ms trial

For the fixed 150 ms trial, I repeated the same direct-only Mac test with the same first-camera wait and two rapid switches. All seven sustained visits ended with fresh frames on every assigned tile. The table shows seconds from selecting a recorder until every assigned camera had produced a decoded frame, in visit order.

| Recorder | 300 ms | 150 ms |
|---|---|---|
| 8 channels | 7.65, 4.88, 7.19, 7.35 | 8.17, 11.46, 11.12, 5.86 |
| 10 channels | 5.43, 5.29, 5.50 | 4.35, 4.36, 4.55 |

The 10-channel recorder filled faster in all three visits. On the 8-channel recorder, channel 5 needed a retry on the second visit and channel 8 on the third. The two tests ran in separate sessions, so network conditions could also have affected the results. The 150 ms interval is a Channel One experiment. Windows live timing remains unverified.

#### Adaptive timing per recorder

Both viewers now start at 150 ms. When opening at least two new cameras, they time the first packet from each camera’s individual request. If the first camera on a new connection takes two seconds, the remaining requests can already use 300 ms. A later camera taking three seconds or a startup failure also triggers 300 ms. The recorder returns to 150 ms after three consecutive clean group starts. Single-camera requests, retries and cancelled pages cannot count toward recovery. The initial implementation kept this history in memory for each signed-in recorder.

In an intermediate Mac run, Easy7’s A helper aborted in `CStreamUnit::ProcessStreamCallback` during rapid source changes. The initial safeguard waited 550 ms after leaving an A session before opening a replacement. This lets short-lived selections expire before any media request. The saved direct-only login also allows a fresh helper to replace one that exits when auto-reconnect is on. These measures reduce exposure to the vendor failure and provide recovery. The underlying vendor code is unchanged.

The final Mac run used the same grid test with relay disabled. The eight-channel recorder moved to 300 ms before its second request. Its four grids filled in 5.39, 8.69, 7.95 and 7.40 seconds. The ten-channel recorder stayed at 150 ms and filled in 5.10, 5.09 and 6.58 seconds. Neither intervening 450 ms selection opened a camera. All assigned cameras were still receiving fresh frames at the end of each sustained visit. After a controlled helper exit, the replacement session passed the direct-only check and delivered fresh frames on all eight assigned channels. Recovery after an actual crash and live Windows playback remain unverified.

### V3 receiver crash on 25 December

The Mac crash reports showed `p2p_direct` terminating with SIGSEGV (reported to Python as exit status `-11`) inside the SDK's `p2p_cli_force_key_frame_ctx_new_` during the explicit keyframe request after opening a channel. The receiver and Windows Rust client now let the recorder supply its next keyframe. The Mac helper ignores the obsolete command from older running viewers. The EasyLive REST login error with the same numeric value is independent.

A direct-only Mac check using one saved V3 session connected in 0.94 seconds and decoded its first substream frame in 1.38 seconds from starting the recorder connection. The check counted 60 frames at 704 × 576 and did not display or save video. These timings exclude account discovery and describe a single connection.

### V3 transport

- libP2PSDK_V3.dylib links libp2pv3client.dylib. The StartPlay method selects between StartRealPlayByHole and StartRealPlayByProxy. See [observed call sites](live-paths.txt). These branches establish support for alternative paths, without proving automatic retry or how a particular recorder is routed.
- The V3 client contains relay handling. The separate T adapter imports STUN configuration and live preview from libp2pclientsdk.dylib, which includes ICE and TURN support. The active adapter for TC-R3120 remains unverified.
- No documented app integration headers or supported pre-stream relay prohibition were identified for these components. A named symbol does not establish a supported API or permission to redistribute the libraries.

## Direct-only requirement

Before any preview, obtain confirmation of a supported direct-only policy that survives reconnects and fails closed. Ask Tiandy for the arm64 V3 client integration kit, model and firmware compatibility, transport selection callbacks, and licensing terms. Account synchronization and advertised connection labels alone do not meet this requirement. No app launch, account login, playback or network setting changes were performed.

## Decompiled selection path

[Focused pseudocode](Selection.c.txt) lines 30–68 cover the live selection block, verified against ARM64 instructions. StartPlay.c.txt is a partial whole-function lift with type warnings and incomplete control flow. Use the focused extract for this decision. Both are analysis outputs, not compilable source.

When a client exists, this block selects StartRealPlayByHole for host connection states 1, 3 or 5, provided either the net4G capability is absent or GetDevNetWorkState returns zero. Other combinations select StartRealPlayByProxy. A missing client takes an error path. State numbers are internal runtime observations, unrelated to the public NetSDK preview mode number. This is a branch decision, not a guarantee about subsequent packets or reconnection. No observed session establishes which path this recorder takes.

## Follow-up on transport

The focused offline decompilation in ByProxy.c.txt shows proxy URL selection. RelayCallback.c.txt shows a relay registration call in the lower-level RTMP stream callback. ByHole.c.txt and Stream.c.txt show portions of separate stream setup logic. These results do not prove automatic fallback during any specific session.

## Reverse-engineered EasyLive P2P V3 account login

Disassembly and decompilation of `libP2PSDK_V3.dylib`, `libp2pv3client.dylib`, `libModuleP2pLogin.dylib`, and `Easy7 VMS.app/Contents/MacOS/UpgradeDb/{NvSmart.db,NvLang.db}` established the full account login and direct P2P V3 signaling protocol:

1. **Mutual TLS (mTLS)**: All `*.myviewcloud.com` P2P V3 API and broker hosts present certificates chained to `CN=myviewcloud` and require client authentication using `Easy7 VMS.app/Contents/MacOS/p2pCA/{p2pv3-client-trust-chain.pem,p2pv3-client-cert.pem,p2pv3-client-key.pem}` (`p2pCA/TKM/` for Turkmenistan `TM`).
2. **App identity & signing (`CLS_P2PWebUtil::InitAppKeySecret`, `CreateHttpHeader`)**:
   - International (`Easy7VMS EN`): `AppKey = s11d6kpu7v`, `AppSecret = ce6deolsizm44jnv`, `soft_type = 101`.
   - Domestic (`Easy7VMS CN`): `AppKey = dmwgbhh5hm`, `AppSecret = 02pszqpz4x76mzl1`, `soft_type = 100`.
   - Signature: `SHA256("Content=<md5(body)>&AppSecret=<secret>&Timestamp=<ms>&Nonce=<rand>&AppKey=<key>" [+ "&Token=<token>"])` (lowercase hex) sent in `API-Sign` with `API-AppKey`, `API-Timestamp`, `API-Nonce`, `API-Token` (when authenticated), `phoneType: 3`, `phoneModel: MacOS_default`, `phoneName: MacOS_VMS`, `versionName: 1.0.0`, and `phoneUUID`.
3. **REST lifecycle**:
   - Region clusters: `POST /p2ppro/rest/system/getAreaConfigList` (live-verified against `sg-api.myviewcloud.com`: returns `ret: 0` and 15 regional clusters).
   - Login: `POST /p2ppro/rest/user/login` (`CreateLoginBodyString`: `sCaption`, `verifyOrder = 77d94f48289ac57d5b2f573e2de605a7`, lowercase MD5 `password`, `language: 1`, `soft_type`, `phoneUUID`, `phoneName`, `phoneType: 3`, `phoneModel`, `phoneSysVersion: "13"`, `phoneAPPVersion: "1.0.0"`, `areaCode: str(cluster_type)`, `domainAbbreviation: country_abbr`, `phoneLocationCode: "" if CN else dial_code`) -> returns `loginId`, `token`, `SId`.
   - Client registration: `POST /p2ppro/rest/client/registerClient` and `/p2ppro/rest/client/confirmClientSecret` with `{"deviceUUID", "appKey"}` -> returns `relayWeb` and `mqttWeb`.
   - Device sync & online check: `POST /p2ppro/rest/device/getHostListEx` (`{"loginId", "userId"}`) and `POST https://<mqttWeb>/mqttweb/rest/mqtt/getDeviceStatus` (`{"deviceSN"}`).
   - Logout: `POST /p2ppro/rest/user/logOut` (`{"phoneUUID", "softType"}`).
4. **Direct-first P2P V3 & opt-in relay fallback**:
   - Signaling uses `wss://<relayWeb>/relayweb/rest/p2p/broker/req?sn=<sn>&clientid=<uuid>` (mTLS) to exchange `startP2P` (`session`, `token`, `natserver`), `p2pMessage` (`description`), and `finishP2P` (`{"result": 1, "useProxy": 0}`).
   - In `libp2pv3client.dylib`, `p2p_cli_create(..., mode=1)` (`STREAM_FROM_CONNECT`) + `p2p_cli_open_stream(client, ch, stream, NULL, ...)` uses `_p2p__s__real_stream` directly over the hole-punched peer connection without invoking RTMP relay.
   - `P2PClientCmdCallBack` jump table (`0xd9f68` / `0x117660`) defines: `1 = P2P_CLI_CMD_CONNECTED`, `2 = P2P_CLI_CMD_ERROR`, `3 = P2P_CLI_STREAM_RELAY_2_HOLE`, `4 = P2P_CLI_STREAM_RELAY`, `5 = P2P_CLI_STREAM_HOLE`.
   - **Relay endpoint (`CLS_P2PV3Channel::GetRealPlayProxyUrl`)**: `POST https://<relayWeb>/relayweb/rest/vision/play` (signed with `API-Token`) accepts `{"sn": "<sn>", "params": [{"channel": <1-based>, "stream": <0|1>, "IsVIP": "0"}]}` and returns `content.params[].{channel, stream, endpoint, duration, errorCode}` where `endpoint` is an `rtmp://...` URL passed as `proxy_url` to `p2p_cli_open_stream`. Easy7 enforces `duration` client-side; Channel One attempts direct hole-punching first, blocks relay fail-closed by default, only queries `/relayweb/rest/vision/play` if the user explicitly enables **Allow relay fallback**, ignores client-side duration cutoffs, and clearly indicates `DIRECT` vs `RELAY`.



#### Standby and decoded frame recovery

Channel One now saves the remaining clean starts under an opaque recorder key. Cold A switches retain a 550 ms cancellation window after healthy starts and use 800 ms after slow or unfinished starts. Both viewers keep up to 16 recently replaced direct feeds for 12 seconds by default. The foreground grid takes priority when opening channels on a recorder. With auto-reconnect enabled, an established camera that stops producing decoded frames for eight seconds gets a targeted restart. These are Channel One settings.

In one direct-only Mac run on a 16-tile grid, the first visits to the eight- and ten-camera recorders took 13.13 and 5.66 seconds respectively to receive fresh frames from all assigned channels. The first visit needed one additional stream open. The return visits took 0.06 and 0.04 seconds after the grid selection completed. Both had immediate previews, and neither sent a new play request. The timer counted only decoded frames arriving after the selection. Standby expiration reduced 18 active slots to the ten visible ones. Stop All released all ten. Network conditions can change these times. The Windows viewer was tested with simulated sources on the build host.
