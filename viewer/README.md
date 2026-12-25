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

Channel One remembers startup timing for each A recorder across launches. Channel One starts at 150 ms between camera requests. A slow or failed group start increases that recorder’s interval to 300 ms. Three consecutive clean group starts restore 150 ms. The viewer saves the number of clean starts still needed under a hashed recorder reference in `settings.json`.

The first camera opens immediately on initial connection. The rest start in sequence once the first sends video or three seconds have passed. When switching A recorders, a new session waits 550 ms after a healthy connection or 800 ms after a slow or unfinished start. This gives rapid selections time to cancel. Returning to a camera that is still streaming skips this wait. Within each recorder, the maximized camera opens first, followed by the other grid tiles, then background requests.

**Auto-reconnect** retries an established camera after eight seconds without a decoded frame. It allows 30 seconds for a first decode on an established connection or after a retry. Other cameras stay connected. A static scene still counts as live when frames keep arriving. If the A helper exits during direct-only playback and relay is off, the viewer can use your saved sign-in to restore the A grid. Automatic recovery attempts are limited to one per minute.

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

For a tour across recorders, open the interval menu next to **Rotate**, choose **All configured sources**, select the interval and click **Rotate**. To limit rotation to recorders already in the grid, choose **Active source(s) in grid**. Use **Selected source** for one recorder or **Choose cameras** to select individual channels across recorders. Both viewers remember the selection. Select **Chosen cameras** to return to that playlist.

**Always fill grid** continues from the beginning of the camera list when the last page is short. With six cameras and four tiles, the pages show 1–4, then 5, 6, 1, 2, then 3–6. With fewer cameras than tiles, cameras repeat.

**Prefetch next page** starts receiving new cameras up to three seconds before an automatic switch, capped at half the rotation interval. This is on by default. It temporarily uses extra bandwidth and decoding capacity. Turn it off in the rotation menu if the recorder limits simultaneous streams. Stopping rotation releases prefetch streams.

**Keep recent cameras warm (12s)** keeps up to 16 recently replaced direct feeds active in memory. It is on by default. Use the interval menu next to **Rotate** to turn it off on either platform. This saves bandwidth and decoding work on limited connections. Standby never continues a tile recording. Only matching cameras and qualities with a recent frame can show an immediate preview. **Stop all** and signing out release the affected feeds.

Direct V3 streams start decoding at the next keyframe supplied by the recorder. A slow connection or a recorder that delays the first frame can still leave a tile blank briefly.

Enable **Skip inactive cameras in rotation** in the sidebar or interval menu. The setting persists across launches. Rotation tries unseen cameras and fills gaps from the next available channels. It allows 25 seconds for the initial connection and 5 seconds for decoded frames after connection or a quality switch. In Auto quality, a failing Mainstream gets a Substream trial. A failed source or inactive feed becomes eligible again after one minute. The filter uses decoded video, so a static scene or a recorder-generated “No signal” image still counts as live. Manual camera selection stays available.

## Local recording

Press **Record** to start or stop a local MP4. Recording follows the timing of incoming frames. Encoding and finalization run in the background. Switching a tile to another camera, removing it from the layout or disconnecting stops its recording. The viewer checks the saved video track’s frame count and decodes its first picture before confirming success. If the encoder falls behind, the viewer stops the recording and warns you about the shorter clip. Keep the app open until it finishes saving.

The Mac viewer saves clips in `~/Movies/ChannelOne`. On Windows, look under `Videos\ChannelOne` in your user profile.

## Viewing on Windows

Extract the [Windows x64 ZIP](windows-rust/ChannelOne-Windows-x64.zip) into a writable folder. Keep the extracted folders and DLLs together and start `channel-one.exe`. Camera feeds use in-process H.264 and HEVC decoding with a bounded queue per camera. The bundled `libav` folder includes the FFmpeg 9.1 libraries, `ffmpeg.exe` for RTSP and recording, and `ffprobe.exe` to verify completed MP4s. No separate FFmpeg install or PATH change is needed.

With **Auto-reconnect** enabled, a P2P(A) camera that keeps receiving packets without producing its first picture gets a retry after 30 seconds. Other feeds on that recorder stay connected. Changing **Auto-reconnect** also updates open sessions.

Open **+ EasyLive** and leave **Also sync Easy7 P2P(A)** checked for both recorder lists. Use **P2P(A) only…** to add A independently while V3 stays connected. The **Sync…** menu refreshes EasyLive devices and accepts an optional recorder serial. **Keep me signed in on this PC** saves the V3 token in Windows Credential Manager. When A sync succeeds it also saves the original account name, region and password there. Uncheck it for a temporary sign-in. **Sign Out** removes the paired entry. On startup the app restores the V3 session and then starts the A helper. If the server expires V3, sign in again.

**Windows A support is experimental.** Keep the bundled `p2pa` folder next to the viewer. The Rust viewer verifies the Easy7 8.18.1 runtime, then runs a private helper with a clean factory profile. A playback is direct only on Windows. The cloud relay switch applies to V3. Windows live playback and Windows Credential Manager still need verification on a Windows PC.

Keep `settings.json` when upgrading to preserve views, colors, recorder timing and saved session references. Use **Views** to manage layouts. Open the interval menu next to **Rotate** to choose active grid sources, all sources, the selected source or **Choose cameras**. Select cameras from different recorders there, then click **Rotate**. The Rust viewer remembers the selection using hashed source references.

## Comparing the Rust and Mac interfaces

The Apple Silicon development app [Channel One Rust Preview](windows-rust/Channel%20One%20Rust%20Preview.app) runs the same egui interface as the Windows build. It opens with two simulated recorders and moving test patterns. It keeps a separate profile under `~/Library/Application Support/ChannelOneRustPreview`. Use the existing Mac Channel One app for live P2P(A) playback. The Rust preview does not include a Mac A helper. The Windows build supports the same simulated grid with `channel-one.exe --demo`.

On the build Mac, install FFmpeg with `brew install ffmpeg` for headers, libraries and recording tools. Use `FFMPEG_PREFIX` for another installation. From `viewer/windows-rust`, run `bash build-preview-mac.sh` to rebuild the preview. Run `../env/bin/python -B compare-ui.py` to rebuild and render both interfaces with the same synthetic grid. The script writes `target/ui-comparison/comparison.png` and individual images without opening saved camera sessions.

For Windows packaging, install 7-Zip with `brew install sevenzip`. With LLVM-MinGW and the Windows Rust target available, `bash build.sh` verifies the pinned FFmpeg archive, builds the decoder bridge against its headers, checks the imported functions and includes the matching binaries and notices. To populate the offline cache, run `python3 package_ffmpeg.py /path/to/ffmpeg-9.1-full_build-shared.7z`. The extracted notices are in `libav/FFmpeg-LICENSE.txt` and `libav/FFmpeg-README.txt`.

See the [playback review and test results](windows-rust/PLAYBACK-REVIEW.md) for benchmark conditions and remaining Windows validation.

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
