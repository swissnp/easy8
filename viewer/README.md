# Channel One for macOS and Windows

Open [Channel One](../Channel%20One.app) in Finder (or run `env/bin/python viewer.py` from this folder). The launcher uses the local viewer environment under `/Users/swiss/tiandy-poc`.

## Viewing on a Mac

1. Open **+ EasyLive** and sign in once. **Also sync Easy7 P2P(A) recorders** uses the same account and region for both lists. **Keep me signed in on this Mac** saves the V3 session in macOS Keychain. When A sync succeeds, it also saves the account password in a separate Keychain item so the Easy7 helper can sign in again. Uncheck it for a temporary login. Stream keys stay in memory. Only random sign-in references go in `settings.json`.
2. Choose **Add recorders to sidebar**. Click a channel or select a recorder and choose **Fill grid**. On later launches the app verifies saved sessions and syncs recorders in the background. It restores the last grid and resumes previously live cameras by default.
3. Choose **Fit** to see the whole frame or **Fill** to cover each tile with a centered crop. The choice persists across launches. Snapshots and recordings keep the full frame. Press **F** or **F11** for a grid-only view and **Esc** to return.
4. Move the pointer over a stream to show its controls. The bar hides when the pointer leaves or after 2.2 seconds of inactivity. A red indicator remains visible while recording. Right-click a tile to access all actions in compact grids.

To remove a saved session, right-click a recorder, open **Manage EasyLive Account** and select **Sign out**. Uncheck **Keep me signed in on this Mac** to forget it while continuing to watch. If a session cannot be restored, **Saved sign-in unavailable** lets you retry or forget failed sign-ins. If EasyLive expires a session, sign in again.

### Easy7 P2P account(A) on Apple Silicon

Both lists appear together in the sidebar. If you already have a saved V3 session, use **P2P(A) only…** once to add the A list without disconnecting V3. Check the account and region first. Older V3 sessions contain no password.

After discovery, Channel One prepares the A recorder sessions while you choose a camera. This step requests no video. Opening a tile, resuming a saved grid or prefetching a rotation page starts the requested streams.

Each A recorder learns its own camera startup timing during the current sign-in. Channel One starts at 150 ms between camera requests. A slow or failed group start increases that recorder’s interval to 300 ms. Three consecutive clean group starts restore 150 ms. Switching away and back keeps the timing. Signing in again resets it.

The first camera opens immediately on initial connection. The rest start in sequence once the first sends video or three seconds have passed. After leaving a recorder, Channel One waits 550 ms before opening a replacement A session so rapid selections cancel intermediate requests. With auto-reconnect enabled, Channel One retries silent cameras independently. If the A helper exits during direct-only playback and relay is off, the viewer can use your saved sign-in to restore the A grid. Automatic recovery attempts are limited to one per minute.

Choose the P2P(A) transport **before signing in**. The sidebar’s **Allow relay fallback** checkbox is off by default and remembers your choice across launches. It also controls V3 fallback.

- **Off** starts a direct-only session. Channel One uses a private player with RTMP networking disabled and verifies it before login. Easy7 still uses cloud services for login, device discovery and peer negotiation. Cameras without a working peer connection may stay offline. The viewer never retries those cameras over RTMP in this mode.
- **On** allows Easy7 to use cloud relay, including at startup. The header shows **RELAY POSSIBLE**. Unchecking the box stops playback for relay-capable A sessions. With a saved sign-in, the app restarts A in direct-only mode automatically. For a temporary session, sign out of A and back in to change the mode. Checking the box during a direct-only session leaves that session direct only.

Hover over a **Mainstream** tile to see Easy7’s latest **DIRECT** or **RELAY** report. Channel One checks about every two seconds after video arrives. If no recent report is available, the tile shows its policy, **DIRECT ONLY** or **P2P(A)**. Substream always shows the policy because the Easy7 route query checks Mainstream only.

One A account can be active at a time. Signing out of a combined account removes both saved sign-ins. **Sign out of Easy7 P2P(A)** forgets A alone. If one list cannot sync, you can still use the other. A saved grid and colors return as each list becomes available.

Keep Easy7 VMS 8.20 for Apple Silicon installed at `/Applications/Easy7 VMS.app`. Its Intel media helper requires Rosetta. First use needs [the installer image](../vms820/vms.dmg) and `7zz` (Homebrew `sevenzip`) to prepare the factory profile under `~/Library/Application Support/ChannelOneA`. Easy7 itself can stay closed. The adapter checks the tested SDK binaries before loading them.

## Arranging and saving cameras

Drag a channel from the sidebar onto a tile. Drag one tile onto another to swap their positions, including between recorders. Dropping a camera pauses automatic rotation.

Open **Views** and choose **Save current view** to name the grid. A view remembers the layout, camera positions, orientation, quality choices and Fit or Fill setting. Select a name to reopen that view and start its cameras. Turn off **Resume live streams on startup** to reopen the last grid paused. A saved camera can return to its position after its recorder finishes syncing. Sources that need a password or stream decrypt key may need those details again.

Each camera keeps a compact channel and source label in the upper-left corner. On Mac, right-click a recorder and choose **Source color** to change its default accent. On Windows use its color swatch. The same color follows that source across views.

## Rotation and quality

Choose **Auto quality** for automatic Mainstream and Substream switching. Maximizing a tile or enlarging it to the area of 640 × 360 logical pixels selects Mainstream. Shrinking below the area of 560 × 315 switches back to Substream. The gap keeps quality stable during small resizes. Select **Mainstream** or **Substream** to lock the grid, or click the quality button on one tile to override it until reassignment. Right-click the tile and choose **Auto quality** to switch it back. RTSP URLs keep their original stream.

For a tour across recorders, open the interval menu next to **Rotate**, choose **All configured sources**, select the interval and click **Rotate**. To limit rotation to recorders already in the grid, choose **Active source(s) in grid**.

**Always fill grid** continues from the beginning of the camera list when the last page is short. With six cameras and four tiles, the pages show 1–4, then 5, 6, 1, 2, then 3–6. With fewer cameras than tiles, cameras repeat.

**Prefetch next page** starts receiving new cameras up to three seconds before an automatic switch, capped at half the rotation interval. This is on by default. It temporarily uses extra bandwidth and decoding capacity. Turn it off in the rotation menu if the recorder limits simultaneous streams. Stopping rotation releases the extra streams.

Direct V3 streams start decoding at the next keyframe supplied by the recorder. A slow connection or a recorder that delays the first frame can still leave a tile blank briefly.

Enable **Skip inactive cameras in rotation** in the sidebar or interval menu. The setting persists across launches. Rotation tries unseen cameras and fills gaps from the next available channels. It allows 25 seconds for the initial connection and 5 seconds for decoded frames after connection or a quality switch. In Auto quality, a failing Mainstream gets a Substream trial. A failed source or inactive feed becomes eligible again after one minute. The filter uses decoded video, so a static scene or a recorder-generated “No signal” image still counts as live. Manual camera selection stays available.

## Viewing on Windows

Extract the [Windows x64 ZIP](windows-rust/ChannelOne-Windows-x64.zip) into a writable folder. Keep the bundled DLLs next to `channel-one.exe`. For H.264, HEVC, RTSP and MP4 recording, place `ffmpeg.exe` next to the viewer or install FFmpeg on the Windows PATH. FFmpeg is separate from this download.

Open **+ EasyLive** and leave **Also sync Easy7 P2P(A)** checked for both recorder lists. Existing V3-only users can enter their account once more here to add A. **Keep me signed in on this PC** saves the V3 token in Windows Credential Manager. When A sync succeeds it also saves the original account name, region and password there. Uncheck it for a temporary sign-in. **Sign Out** removes the paired entry. On startup the app restores the V3 session and then starts the A helper. If the server expires V3, sign in again.

**Windows A support is experimental.** Keep the bundled `p2pa` folder next to the viewer. The Rust viewer verifies the Easy7 8.18.1 runtime, then runs a private helper with a clean factory profile. A playback is direct only on Windows. The cloud relay switch applies to V3. Windows live playback and Windows Credential Manager still need verification on a Windows PC.

Keep `settings.json` when upgrading to preserve views, colors and saved session references. Use **Views** to manage layouts, **Rotation** for the three rotation options, and **Auto-Rotate** to start. Choose **All Sources** or **Selected Src** to set the scope.

## Mac features

- **Multi-source simultaneous connections**: Mix channels from multiple sources in the same live grid at once:
  - **EasyLive P2P V3 accounts** (`+ EasyLive`): Sign in with one or more EasyLive accounts (249 countries / 15 cloud clusters, mTLS + SHA-256 request signing, no captcha). All synced recorders and their channels appear in the sidebar; manual SN and optional stream decrypt key are also supported.
  - **Custom Tiandy LAN Recorders** (`+ LAN / RTSP`): Connect to any LAN recorder IP/port (`NetClient_Login_V40`) with auto-detected channel count, optional in-memory credentials or `private/viewer.txt`, and no confirmation popups or hardcoded IP limits.
  - **RTSP / Direct Stream URLs** (`+ LAN / RTSP`): Open any H.264 / HEVC / MJPEG RTSP or media URL via PyAV alongside Tiandy recorders.
- **Flexible multi-channel grids (square, non-square, and asymmetric)**:
  - Quick toolbar presets: **`1` (`1×1`), `4` (`2×2`), `6` (`1+5`), `9` (`3×3`), `12` (`4×3`), `16` (`4×4`)**, plus **Layouts ▾** for **`2×1`**, **`3×2`**, **`4×2`**, **`1+7` (8)**, **`3×4` (12)**, **`1+11` (12 featured)**, **`1+12` (13 featured)**, **`5×4` (20)**, **`5×5` (25)**, and **Custom (`Cols × Rows`, up to `8×8`)**.
  - Click any channel in the sidebar to assign it to the selected tile; double-click or click **Add to grid** to place it into the next empty tile (auto-expanding `1 → 4 → 6 → 9 → 12 → 16 → 20 → 25` when full).
  - **Fill grid** populates all tiles from a source, with **◀ / ▶** paging across 20+ channels.
  - **Auto-rotate (`Rotate` + `15s ▾`)**: Automatically cycles through camera pages across active source(s) or all configured sources every `5s / 10s / 15s / 30s / 60s / 120s`, automatically pausing while a tile is maximized.
  - **Per-tile orientation**: Right-click any tile → **Rotate View 90°** (`0° / 90° / 180° / 270°`, also applied to snapshots).
  - **Double-click** any tile to maximize (`1×1`) and double-click again (or press `Esc`) to restore the grid.
  - Dynamic `OPEN` / `CLOSE` stream switching on active connections without reconnecting.
- **EasyLive V3 direct-first transport with optional relay fallback**:
  - Always attempts direct P2P hole-punching first (`proxy_url = NULL`, signaling WebSocket closed before media).
  - **Allow relay fallback** (OFF by default): When off, relayed media fails closed. When explicitly enabled by the user, if NAT blocks hole-punching, Channel One requests `/relayweb/rest/vision/play` and clearly marks the tile and header badge as `RELAY` (amber) vs `DIRECT` (green).
- **No artificial limits**:
  - Per-tile and global **Substream / Mainstream** switch.
  - **Auto-reconnect** (ON by default) with no client-side session duration cutoffs.
  - **Snapshots** (PNG saved to `~/Pictures/ChannelOne/`), **Local MP4 recording** (saved to `~/Movies/ChannelOne/`), and **Fullscreen** (`F` / `F11` / `Esc`).

## Build, package, and test

```bash
cd /Users/swiss/tiandy-poc/viewer
bash build.sh                 # Builds ChannelOneA, direct, p2p_direct and Linux remote.tgz
bash package.sh               # Rebuilds and codesigns ../Channel One.app
env/bin/python tests.py       # Runs offline protocol, policy, helper, decoder, and UI tests
```

Never release the Singapore VPS address while the recorder still points at it.
