//! One isolated Windows Easy7 worker serves all channels on an A account.
//! Only direct playback is enabled. Never stage the vendor RTMP library.
use crate::diag;
use crate::easylive::{load_countries, Country};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Login {
    pub username: String,
    pub password: String,
    pub region: String,
}
impl Login {
    fn country(&self) -> Result<Country, String> {
        load_countries()
            .into_iter()
            .find(|c| c.abbr == self.region)
            .ok_or_else(|| "Invalid saved region.".into())
    }
}
#[derive(Debug, Clone)]
pub struct Camera {
    pub number: u16,
    pub name: String,
    id: String,
    sdk: u16,
}
#[derive(Debug, Clone)]
pub struct Recorder {
    pub id: String,
    pub name: String,
    pub cameras: Vec<Camera>,
    // Shared by every grid visit during this sign-in, including cloned records.
    clean_starts_needed: Arc<Mutex<u8>>,
}
impl Recorder {
    pub fn open_interval(&self) -> Duration {
        if *self.clean_starts_needed.lock().unwrap() == 0 {
            Duration::from_millis(150)
        } else {
            Duration::from_millis(300)
        }
    }

    pub fn remaining(&self) -> u8 {
        *self.clean_starts_needed.lock().unwrap()
    }

    pub fn restore(&self, count: u8) {
        *self.clean_starts_needed.lock().unwrap() = count.min(3);
    }

    pub fn observe_startup(&self, clean: bool) {
        let (prev, next) = {
            let mut remaining = self.clean_starts_needed.lock().unwrap();
            let prev = *remaining;
            *remaining = if clean {
                remaining.saturating_sub(1)
            } else {
                3
            };
            (prev, *remaining)
        };
        if prev != next {
            diag::log(
                "p2pa.pacing",
                format!(
                    "host={} rec={} clean={} remaining={}->{} interval_ms={}",
                    diag::short_id(&self.id),
                    diag::clean_label(&self.name),
                    clean,
                    prev,
                    next,
                    if next == 0 { 150 } else { 300 }
                ),
            );
        }
    }
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default().trim()
}
fn rows(v: &Value) -> Option<&Vec<Value>> {
    v.as_array().or_else(|| v["data"].as_array())
}
fn parse(v: &Value) -> Result<Vec<Recorder>, String> {
    let mut result = Vec::new();
    let mut hosts = HashSet::new();
    for dev in rows(v).ok_or("Invalid P2P(A) device list.")? {
        let host = text(&dev["iotId"]);
        if host.is_empty() || !hosts.insert(host) {
            continue;
        }
        let mut cams = Vec::new();
        let mut ids = HashSet::new();
        let list = &dev["chanlist"];
        let mut fallback = false;
        for cam in rows(list).into_iter().flatten() {
            let id = text(&cam["iotId"]);
            if id.is_empty() || !ids.insert(id) {
                continue;
            }
            let s = text(&cam["deviceName"]);
            let sdk = s
                .len()
                .checked_sub(4)
                .and_then(|i| s.get(i..))
                .filter(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
                .and_then(|s| u16::from_str_radix(s, 16).ok())
                .filter(|n| *n <= 256)
                .unwrap_or(cams.len() as u16 + 1);
            cams.push(Camera {
                sdk,
                id: id.into(),
                number: 0,
                name: text(&cam["nickName"]).into(),
            });
            if cams.len() == 256 {
                break;
            }
        }
        if cams.is_empty() {
            let total = list["total"].as_u64().unwrap_or(0);
            if total > 0 {
                diag::log(
                    "p2pa.list",
                    format!(
                        "skip_host host={} reason=empty_chanlist_with_total total={total}",
                        diag::short_id(host)
                    ),
                );
                continue;
            }
            fallback = true;
            cams.push(Camera {
                sdk: 1,
                id: format!("{host}_p"),
                number: 1,
                name: String::new(),
            });
        }
        let offset = u16::from(cams.iter().any(|c| c.sdk == 0));
        let mut used = HashSet::new();
        for c in &mut cams {
            c.number = c.sdk + offset;
            if c.number > 256 || !used.insert(c.number) {
                c.number = (1..=256).find(|n| used.insert(*n)).unwrap();
                c.sdk = c.number - offset;
            }
            if c.name.is_empty() {
                c.name = format!("Channel {:02}", c.number)
            }
        }
        cams.sort_by_key(|c| c.number);
        let name = ["nickName", "deviceName"]
            .iter()
            .map(|k| text(&dev[*k]))
            .find(|s| !s.is_empty())
            .unwrap_or("A recorder");
        let sdk_min = cams.iter().map(|c| c.sdk).min().unwrap_or(0);
        let sdk_max = cams.iter().map(|c| c.sdk).max().unwrap_or(0);
        diag::log(
            "p2pa.list",
            format!(
                "recorder idx={} host={} rec={} cams={} mode={} offset={} sdk={}..={}",
                result.len(),
                diag::short_id(host),
                diag::clean_label(name),
                cams.len(),
                if fallback { "single_p" } else { "chanlist" },
                offset,
                sdk_min,
                sdk_max,
            ),
        );
        result.push(Recorder {
            id: host.into(),
            name: name.into(),
            cameras: cams,
            clean_starts_needed: Default::default(),
        });
    }
    if result.is_empty() {
        return Err("No P2P(A) recorders found.".into());
    }
    Ok(result)
}

struct Runtime(PathBuf);
impl Drop for Runtime {
    fn drop(&mut self) {
        for _ in 0..8 {
            if fs::remove_dir_all(&self.0).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}
fn stage(src: &Path, dir: &Path) -> io::Result<()> {
    let db = dir.join("Db");
    fs::create_dir(&db)?;
    // Easy7's libfaac needs the VC90 side-by-side runtime in the helper folder.
    let crt = dir.join("Microsoft.VC90.CRT");
    fs::create_dir(&crt)?;
    macro_rules! runtime_file {
        ($name:literal) => {
            fs::write(
                crt.join($name),
                include_bytes!(concat!("../native/Microsoft.VC90.CRT/", $name)),
            )?;
        };
    }
    runtime_file!("Microsoft.VC90.CRT.manifest");
    runtime_file!("msvcr90.dll");
    runtime_file!("msvcp90.dll");
    runtime_file!("msvcm90.dll");
    fs::write(
        dir.join("ChOneAEx.exe.config"),
        include_bytes!("../native/runtime.config"),
    )?;
    // Easy7's Windows player requires a writable log directory. A placeholder
    // file here makes it abort before it can answer the first readiness probe.
    // Keep all worker output under the per-session Runtime for cleanup.
    fs::create_dir(dir.join("log"))?;
    fs::create_dir(dir.join("UpgradeDb"))?;
    for row in include_str!("../native/easy7.sha256").lines() {
        let (sha, name) = row.split_once("  ").unwrap();
        if name.eq_ignore_ascii_case("lvrtmp.dll") {
            continue;
        }
        let file = fs::read(src.join(name))
            .map_err(|e| io::Error::new(e.kind(), format!("Cannot read {name}. {e}")))?;
        if hex::encode(Sha256::digest(&file)) != sha {
            return Err(io::Error::other(format!("Unexpected version of {name}")));
        }
        match name {
            "NvSmart.db" => {
                fs::write(dir.join("UpgradeDb/NvSmart.db"), &file)?;
                for n in ["NvSmart.db", "NvSmart-param.db"] {
                    fs::write(db.join(n), &file)?;
                }
            }
            "P2P_AEx.exe" => fs::write(dir.join("ChOneAEx.exe"), file)?,
            _ => fs::write(dir.join(name), file)?,
        }
    }
    #[cfg(windows)]
    {
        fs::write(
            dir.join("lvrtmp.dll"),
            include_bytes!("../dist/p2pa/NoRelay.dll"),
        )?;
        fs::write(
            dir.join("ChannelOneA.exe"),
            include_bytes!("../dist/p2pa/ChannelOneA.exe"),
        )?;
    }
    Ok(())
}
fn launch() -> Result<(Runtime, Child), String> {
    start_runtime().map_err(|e| format!("P2P(A) could not start. {e}"))
}
fn start_runtime() -> io::Result<(Runtime, Child)> {
    let src = std::env::current_exe()?.with_file_name("p2pa");
    let path = std::env::temp_dir().join(format!("ChannelOne-{:032x}", rand::random::<u128>()));
    fs::create_dir(&path)?;
    let runtime = Runtime(path);
    stage(&src, &runtime.0)?;
    let mut cmd = Command::new(runtime.0.join("ChannelOneA.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let child = cmd
        .current_dir(&runtime.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    Ok((runtime, child))
}
pub const WORKER_OPEN_GAP: Duration = Duration::from_millis(90);
const MAX_EARLY_FRAMES: usize = 256;
const EARLY_FRAME_TTL: Duration = Duration::from_secs(5);
const ACCOUNT_STALL_FAILURES: u32 = 6;
const ACCOUNT_STALL_IDLE: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq)]
pub enum FeedEvent {
    Acked,
    Packet(Vec<u8>),
}

struct Route {
    host: String,
    cam: String,
    channel: u16,
    quality: u8,
    requested_at: Instant,
    queue_drops: u32,
    connection: Option<u32>,
    sink: mpsc::SyncSender<FeedEvent>,
}
struct EarlyPacket {
    at: Instant,
    host: String,
    cam: String,
    connection: u32,
    payload: Vec<u8>,
}
struct RouteDiag {
    unmatched_logged: u32,
    early_overflow_logged: u32,
}
type Routes = Arc<Mutex<HashMap<u32, Route>>>;
type Message = (u32, u32, Vec<u8>);
fn read_packet(r: &mut impl Read) -> io::Result<Message> {
    let mut h = [0u8; 12];
    r.read_exact(&mut h)?;
    let mut words = h
        .chunks_exact(4)
        .map(|v| u32::from_le_bytes(v.try_into().unwrap()));
    let (kind, arg, len) = (
        words.next().unwrap(),
        words.next().unwrap(),
        words.next().unwrap(),
    );
    if len > 4194304 + 65536
        || kind > 6
        || (kind == 5 && len != 0)
        || (kind == 6 && len > 1024)
    {
        return Err(io::Error::other("Invalid Easy7 packet"));
    }
    let mut data = vec![0; len as usize];
    r.read_exact(&mut data)?;
    Ok((kind, arg, data))
}
fn route(
    routes: &Routes,
    early: &mut VecDeque<EarlyPacket>,
    route_diag: &mut RouteDiag,
    last_packet: &Mutex<Instant>,
    stall_started: &Mutex<Option<Instant>>,
    zero_packet_failures: &AtomicU32,
    stalled_channels: &Mutex<HashSet<(String, u16)>>,
    kind: u32,
    arg: u32,
    mut data: Vec<u8>,
) {
    if kind == 3 {
        let mut map = routes.lock().unwrap();
        if let Ok(id) = data.as_slice().try_into() {
            let id = u32::from_le_bytes(id);
            if let Some(r) = map.get_mut(&arg) {
                let now = Instant::now();
                let ack_ms = now.saturating_duration_since(r.requested_at).as_millis();
                r.connection = Some(id);
                let _ = r.sink.try_send(FeedEvent::Acked);
                let mut replayed = 0u32;
                let mut kept = VecDeque::with_capacity(early.len());
                while let Some(pkt) = early.pop_front() {
                    if now.saturating_duration_since(pkt.at) > EARLY_FRAME_TTL {
                        continue;
                    }
                    if pkt.connection == id && pkt.host == r.host && pkt.cam == r.cam {
                        let _ = r.sink.try_send(FeedEvent::Packet(pkt.payload));
                        replayed += 1;
                    } else {
                        kept.push_back(pkt);
                    }
                }
                *early = kept;
                diag::log(
                    "p2pa.route",
                    format!(
                        "ack slot={arg} host={} ch={} q={} conn={id} ack_ms={ack_ms} replayed={replayed}",
                        diag::short_id(&r.host),
                        r.channel,
                        r.quality
                    ),
                );
            } else {
                diag::log(
                    "p2pa.route",
                    format!("ack_orphan slot={arg} conn={id}"),
                );
            }
        } else if let Some(r) = map.remove(&arg) {
            diag::log(
                "p2pa.route",
                format!(
                    "bridge_closed slot={arg} host={} ch={} q={} had_conn={:?} after_ms={}",
                    diag::short_id(&r.host),
                    r.channel,
                    r.quality,
                    r.connection,
                    r.requested_at.elapsed().as_millis()
                ),
            );
        }
    } else if kind == 4 && arg <= 65536 && (arg as usize) < data.len() {
        let Ok(meta) = serde_json::from_slice::<Value>(&data[..arg as usize]) else {
            return;
        };
        if meta["__type__"] != "data" {
            return;
        }
        let Some(id) = meta["connectId"]
            .as_u64()
            .and_then(|i| u32::try_from(i).ok())
        else {
            return;
        };
        let host = text(&meta["hostId"]);
        let cam = text(&meta["channelId"]);
        let payload = data.split_off(arg as usize);
        let payload_len = payload.len();
        let now = Instant::now();
        *last_packet.lock().unwrap() = now;
        *stall_started.lock().unwrap() = None;
        zero_packet_failures.store(0, Ordering::Release);
        stalled_channels.lock().unwrap().clear();
        let mut map = routes.lock().unwrap();
        let active_routes = map.len();
        let mut pending_match = false;
        for (&slot, r) in map.iter_mut() {
            if r.host == host && r.cam == cam {
                if r.connection == Some(id) {
                    if let Err(mpsc::TrySendError::Full(_)) =
                        r.sink.try_send(FeedEvent::Packet(payload))
                    {
                        r.queue_drops = r.queue_drops.saturating_add(1);
                        if matches!(r.queue_drops, 1 | 10 | 100 | 1000)
                            || r.queue_drops % 2000 == 0
                        {
                            diag::log(
                                "p2pa.route",
                                format!(
                                    "queue_full slot={slot} host={} ch={} q={} drops={}",
                                    diag::short_id(&r.host),
                                    r.channel,
                                    r.quality,
                                    r.queue_drops
                                ),
                            );
                        }
                    }
                    return;
                }
                if r.connection.is_none() {
                    pending_match = true;
                }
            }
        }
        drop(map);
        if pending_match {
            while early
                .front()
                .is_some_and(|p| now.saturating_duration_since(p.at) > EARLY_FRAME_TTL)
            {
                early.pop_front();
            }
            if early.len() >= MAX_EARLY_FRAMES {
                early.pop_front();
                if route_diag.early_overflow_logged < 10 {
                    route_diag.early_overflow_logged += 1;
                    diag::log(
                        "p2pa.route",
                        format!(
                            "early_overflow host={} cam={} conn={id} max={MAX_EARLY_FRAMES}",
                            diag::short_id(host),
                            diag::short_id(cam)
                        ),
                    );
                }
            }
            early.push_back(EarlyPacket {
                at: now,
                host: host.into(),
                cam: cam.into(),
                connection: id,
                payload,
            });
        } else if route_diag.unmatched_logged < 20 {
            route_diag.unmatched_logged += 1;
            diag::log(
                "p2pa.route",
                format!(
                    "unmatched_pkt host={} cam={} conn={id} len={payload_len} active_routes={active_routes}",
                    diag::short_id(host),
                    diag::short_id(cam)
                ),
            );
        }
    }
}
fn word(out: &mut impl Write, n: u32) -> io::Result<()> {
    out.write_all(&n.to_le_bytes())
}
fn field(out: &mut impl Write, s: &str) -> io::Result<()> {
    if s.len() > 8192 {
        return Err(io::Error::other("Field too long"));
    }
    word(out, s.len() as u32)?;
    out.write_all(s.as_bytes())
}
pub struct Client {
    child: Mutex<Child>,
    switch_until: Mutex<Option<Instant>>,
    last_open: Mutex<Option<Instant>>,
    cmd_tx: mpsc::SyncSender<Vec<u8>>,
    next: AtomicU32,
    routes: Routes,
    closed: Arc<AtomicBool>,
    last_packet: Arc<Mutex<Instant>>,
    stall_started: Arc<Mutex<Option<Instant>>>,
    zero_packet_failures: Arc<AtomicU32>,
    stalled_channels: Arc<Mutex<HashSet<(String, u16)>>>,
    pub devices: Vec<Recorder>,
    _runtime: Runtime,
}
impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Easy7 P2P(A) session")
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        diag::log(
            "p2pa.worker",
            format!(
                "client_drop closed={} active_routes={}",
                self.closed.load(Ordering::Acquire),
                self.routes.lock().map(|m| m.len()).unwrap_or(0)
            ),
        );
        let _ = self.cmd_tx.try_send(5u32.to_le_bytes().to_vec());
        let start = Instant::now();
        let mut child = self.child.lock().unwrap();
        while start.elapsed() < Duration::from_secs(2) {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(40));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}
impl Client {
    pub fn login(creds: &Login, cancelled: &AtomicBool) -> Result<Arc<Self>, String> {
        let country = creds.country()?;
        diag::log(
            "p2pa.worker",
            format!("login_start region={}", country.abbr),
        );
        let (runtime, child) = launch().map_err(|e| {
            diag::log("p2pa.worker", format!("launch_err err={e}"));
            e
        })?;
        Self::connect(runtime, child, creds, country, cancelled).map_err(|e| {
            diag::log("p2pa.worker", format!("connect_err err={e}"));
            e
        })
    }
    fn send_cmd(&self, bytes: Vec<u8>) -> Result<(), ()> {
        if self.closed.load(Ordering::Acquire) {
            return Err(());
        }
        self.cmd_tx.try_send(bytes).map_err(|e| {
            let reason = match e {
                mpsc::TrySendError::Full(_) => "cmd_tx_full",
                mpsc::TrySendError::Disconnected(_) => "cmd_tx_disconnected",
            };
            self.invalidate_with(reason);
        })
    }
    fn invalidate_with(&self, reason: &str) {
        if self.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        let routes_cleared = {
            let mut map = self.routes.lock().unwrap();
            let n = map.len();
            map.clear();
            n
        };
        let exit_detail = self
            .child
            .lock()
            .ok()
            .and_then(|mut c| c.try_wait().ok().flatten())
            .and_then(|s| s.code())
            .map(|c| format!("0x{:08X}", c as u32))
            .unwrap_or_else(|| "running".into());
        diag::log(
            "p2pa.worker",
            format!(
                "invalidate reason={reason} routes_cleared={routes_cleared} child={exit_detail}"
            ),
        );
        let _ = self.cmd_tx.try_send(5u32.to_le_bytes().to_vec());
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
        }
    }
    pub fn observe_stream_failure(&self, host: &str, channel: u16, had_recent_packet: bool) {
        self.observe_stream_failure_within(host, channel, had_recent_packet, ACCOUNT_STALL_IDLE);
    }
    fn observe_stream_failure_within(
        &self,
        host: &str,
        channel: u16,
        had_recent_packet: bool,
        idle_limit: Duration,
    ) {
        if had_recent_packet {
            return;
        }
        let now = Instant::now();
        let stalled_since = {
            let mut started = self.stall_started.lock().unwrap();
            *started.get_or_insert(now)
        };
        let stalled_count = {
            let mut set = self.stalled_channels.lock().unwrap();
            set.insert((host.into(), channel));
            set.len()
        };
        let failures = self.zero_packet_failures.fetch_add(1, Ordering::AcqRel) + 1;
        let total_cameras: usize = self.devices.iter().map(|d| d.cameras.len()).sum();
        let min_channels = total_cameras.clamp(1, 2);
        let last_pkt = *self.last_packet.lock().unwrap();
        let stall_ms = now.saturating_duration_since(stalled_since).as_millis();
        let last_pkt_ms = now.saturating_duration_since(last_pkt).as_millis();
        diag::log(
            "p2pa.stall",
            format!(
                "zero_pkt_fail host={} ch={channel} fails={failures}/{ACCOUNT_STALL_FAILURES} stalled={stalled_count}/{min_channels} stall_ms={stall_ms} last_pkt_ms={last_pkt_ms}",
                diag::short_id(host),
            ),
        );
        if failures >= ACCOUNT_STALL_FAILURES
            && stalled_count >= min_channels
            && now.saturating_duration_since(stalled_since) >= idle_limit
            && now.saturating_duration_since(last_pkt) >= idle_limit
        {
            self.invalidate_with(&format!(
                "account_stall(fails={failures},stalled={stalled_count},last_pkt_ms={last_pkt_ms})"
            ));
        }
    }
    fn wait_for(
        &mut self,
        rx: &mpsc::Receiver<Message>,
        expected: u32,
        secs: u64,
        cancelled: &AtomicBool,
    ) -> Result<(u32, Vec<u8>), String> {
        let mut step = match expected {
            0 => "worker launch",
            1 => "sign-in",
            _ => "device list",
        };
        let until = Instant::now() + Duration::from_secs(secs);
        loop {
            if cancelled.load(Ordering::Acquire) {
                return Err("P2P(A) cancelled.".into());
            }
            if Instant::now() >= until {
                return Err(format!("P2P(A) timed out during {step} after {secs}s."));
            }
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok((5, arg, _)) if expected == 0 => {
                    step = match arg {
                        1 => "loading NvParam.dll",
                        2 => "loading P2PSDK_A.dll",
                        3 => "profile initialization",
                        4 => "profile configuration",
                        5 => "callback registration",
                        6 => "SDK initialization",
                        7 => "player startup",
                        8 => "direct-only player verification",
                        9 => "RPC registration",
                        10 => "stream callback registration",
                        11 => "loading NvLog.dll",
                        12 => "loading NvTaskPool.dll",
                        13 => "loading NvRpc.dll",
                        14 => "loading sqlite3.dll",
                        15 => "loading NvDaoC.dll",
                        _ => "worker startup",
                    }
                }
                Ok((kind, arg, data)) if kind == expected => return Ok((arg, data)),
                Ok(_) => return Err(format!("P2P(A) unexpected response during {step}.")),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => {
                    let mut status = None;
                    for _ in 0..10 {
                        status = self.child.lock().unwrap().try_wait().ok().flatten();
                        if status.is_some() {
                            break;
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                    let detail = match status.and_then(|s| s.code()).map(|n| n as u32) {
                        Some(code) if code >> 24 == 0xe1 => {
                            format!("Windows error {}", code & 0xffffff)
                        }
                        Some(code) => format!("exit 0x{code:08X}"),
                        None => "pipe closed".into(),
                    };
                    return Err(format!("P2P(A) stopped during {step} ({detail})."));
                }
            }
        }
    }
    fn start(
        runtime: Runtime,
        mut child: Child,
        cancelled: &AtomicBool,
    ) -> Result<(Self, mpsc::Receiver<Message>, Arc<AtomicBool>), String> {
        let start_t0 = Instant::now();
        let child_pid = child.id();
        let mut reader = child.stdout.take().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let (cmd_tx, cmd_rx) = mpsc::sync_channel::<Vec<u8>>(512);
        let closed = Arc::new(AtomicBool::new(false));
        let writer_closed = closed.clone();
        thread::spawn(move || {
            while let Ok(bytes) = cmd_rx.recv() {
                if stdin.write_all(&bytes).is_err() || stdin.flush().is_err() {
                    diag::log(
                        "p2pa.worker",
                        format!("writer_pipe_err pid={child_pid}"),
                    );
                    writer_closed.store(true, Ordering::Release);
                    break;
                }
            }
        });
        let last_packet = Arc::new(Mutex::new(Instant::now()));
        let stall_started = Arc::new(Mutex::new(None));
        let zero_packet_failures = Arc::new(AtomicU32::new(0));
        let stalled_channels = Arc::new(Mutex::new(HashSet::new()));
        let mut client = Client {
            switch_until: Mutex::new(None),
            last_open: Mutex::new(None),
            cmd_tx,
            child: Mutex::new(child),
            next: AtomicU32::new(1),
            routes: Default::default(),
            closed: closed.clone(),
            last_packet: last_packet.clone(),
            stall_started: stall_started.clone(),
            zero_packet_failures: zero_packet_failures.clone(),
            stalled_channels: stalled_channels.clone(),
            devices: vec![],
            _runtime: runtime,
        };
        let (tx, rx) = mpsc::channel();
        let routes = client.routes.clone();
        let connected = Arc::new(AtomicBool::new(false));
        let ready = connected.clone();
        thread::spawn(move || {
            let mut early = VecDeque::new();
            let mut route_diag = RouteDiag {
                unmatched_logged: 0,
                early_overflow_logged: 0,
            };
            let exit_err = loop {
                match read_packet(&mut reader) {
                    Ok((6, arg, data)) => {
                        let msg = String::from_utf8_lossy(&data);
                        diag::log("p2pa.bridge", format!("pid={child_pid} c={arg} {msg}"));
                    }
                    Ok((kind, arg, data)) if matches!(kind, 3 | 4) => route(
                        &routes,
                        &mut early,
                        &mut route_diag,
                        &last_packet,
                        &stall_started,
                        &zero_packet_failures,
                        &stalled_channels,
                        kind,
                        arg,
                        data,
                    ),
                    Ok((kind, arg, data)) => {
                        if tx.send((kind, arg, data)).is_err() && !ready.load(Ordering::Acquire) {
                            break "startup_rx_dropped".to_string();
                        }
                    }
                    Err(e) => break format!("{:?}", e.kind()),
                }
            };
            let was_closed = closed.swap(true, Ordering::AcqRel);
            let cleared = {
                let mut map = routes.lock().unwrap();
                let n = map.len();
                map.clear();
                n
            };
            diag::log(
                "p2pa.worker",
                format!(
                    "reader_exit pid={child_pid} err={exit_err} was_closed={was_closed} routes_cleared={cleared}"
                ),
            );
        });
        let port_base = 40000 + rand::random::<u32>() % 19990;
        let mut init_buf = Vec::with_capacity(4);
        word(&mut init_buf, port_base).unwrap();
        client
            .send_cmd(init_buf)
            .map_err(|_| "P2P(A) could not initialize the worker pipe.".to_string())?;
        client.wait_for(&rx, 0, 30, cancelled)?;
        diag::log(
            "p2pa.worker",
            format!(
                "worker_ready pid={child_pid} port_base={port_base} ms={}",
                start_t0.elapsed().as_millis()
            ),
        );
        Ok((client, rx, connected))
    }

    // Stop at exactly the readiness boundary used by real sign-ins.
    #[cfg(windows)]
    pub fn check_startup() -> Result<(), String> {
        let (runtime, child) = launch()?;
        let (_client, _rx, _connected) = Self::start(runtime, child, &AtomicBool::new(false))?;
        Ok(())
    }

    fn connect(
        runtime: Runtime,
        child: Child,
        creds: &Login,
        country: Country,
        cancelled: &AtomicBool,
    ) -> Result<Arc<Self>, String> {
        let (mut client, rx, connected) = Self::start(runtime, child, cancelled)?;
        if cancelled.load(Ordering::Acquire) {
            return Err("P2P(A) cancelled.".into());
        }
        let failed = "P2P(A) worker closed the command pipe.";
        let login_t0 = Instant::now();
        let mut login_buf = Vec::new();
        word(&mut login_buf, 1).map_err(|_| failed)?;
        for s in [
            &creds.username,
            &creds.password,
            &country.abbr,
            &country.api_domain,
        ] {
            field(&mut login_buf, s).map_err(|_| failed)?;
        }
        client.send_cmd(login_buf).map_err(|_| failed)?;
        let (login_code, _) = client.wait_for(&rx, 1, 40, cancelled)?;
        diag::log(
            "p2pa.worker",
            format!(
                "login_reply code={login_code} ms={}",
                login_t0.elapsed().as_millis()
            ),
        );
        if login_code != 200 {
            return Err("Easy7 rejected the P2P(A) sign-in.".into());
        }
        let list_t0 = Instant::now();
        client
            .send_cmd(2u32.to_le_bytes().to_vec())
            .map_err(|_| failed)?;
        let (list_code, bytes) = client.wait_for(&rx, 2, 65, cancelled)?;
        diag::log(
            "p2pa.worker",
            format!(
                "list_reply code={list_code} bytes={} ms={}",
                bytes.len(),
                list_t0.elapsed().as_millis()
            ),
        );
        client.devices =
            parse(&serde_json::from_slice(&bytes).map_err(|_| "Invalid P2P(A) response.")?)?;
        for recorder in &client.devices {
            if cancelled.load(Ordering::Acquire) {
                return Err(failed.into());
            }
            let mut host_buf = Vec::new();
            word(&mut host_buf, 6)
                .and_then(|_| field(&mut host_buf, &recorder.id))
                .map_err(|_| failed)?;
            client.send_cmd(host_buf).map_err(|_| failed)?;
        }
        let total_cams: usize = client.devices.iter().map(|d| d.cameras.len()).sum();
        diag::log(
            "p2pa.worker",
            format!(
                "connected recorders={} total_cams={total_cams}",
                client.devices.len()
            ),
        );
        *client.last_packet.lock().unwrap() = Instant::now();
        // Mark connected before dropping rx so any late SDK control callbacks
        // (e.g. background re-login) are ignored instead of closing the worker.
        connected.store(true, Ordering::Release);
        Ok(Arc::new(client))
    }
    pub fn recorder(&self, host: &str) -> Option<&Recorder> {
        self.devices.iter().find(|d| d.id == host)
    }
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
    pub fn switching(&self, stable: bool) {
        let until = Instant::now() + Duration::from_millis(if stable { 550 } else { 800 });
        let mut current = self.switch_until.lock().unwrap();
        *current = (*current).max(Some(until));
    }
    pub fn switch_until(&self) -> Option<Instant> {
        *self.switch_until.lock().unwrap()
    }
    /// Reserve a worker-wide open slot so sibling P2P(A) recorders sharing one
    /// ChannelOneA / ChOneAEx process stagger StartPlay calls instead of bursting.
    pub fn try_reserve_open(&self, min_gap: Duration) -> bool {
        let now = Instant::now();
        let mut last = self.last_open.lock().unwrap();
        if last.is_some_and(|at| now.saturating_duration_since(at) < min_gap) {
            return false;
        }
        *last = Some(now);
        true
    }
    pub fn play(self: &Arc<Self>, host: &str, channel: u16, quality: u8) -> Result<Feed, String> {
        if self.closed.load(Ordering::Acquire) {
            return Err("P2P(A) worker stopped.".into());
        }
        let recorder = self.recorder(host).ok_or("Unknown A camera.")?;
        let cam = recorder
            .cameras
            .iter()
            .find(|c| c.number == channel)
            .ok_or("Unknown A camera.")?;
        let (tx, rx) = mpsc::sync_channel(64);
        let slot = self.next.fetch_add(1, Ordering::Relaxed);
        let feed = Feed {
            subscription: Subscription {
                client: self.clone(),
                slot,
            },
            rx,
        };
        let (send_failed, evicted_count, active_routes) = {
            let mut map = self.routes.lock().unwrap();
            if self.closed.load(Ordering::Acquire) {
                return Err("P2P(A) worker stopped.".into());
            }
            let mut evicted = Vec::new();
            map.retain(|&old_slot, r| {
                if r.host == host && r.cam == cam.id {
                    evicted.push(old_slot);
                    false
                } else {
                    true
                }
            });
            let mut buf = Vec::new();
            let encoded = (|| -> io::Result<()> {
                for &old_slot in &evicted {
                    word(&mut buf, 4)?;
                    word(&mut buf, old_slot)?;
                }
                word(&mut buf, 3)?;
                word(&mut buf, slot)?;
                field(&mut buf, host)?;
                field(&mut buf, &cam.id)?;
                word(&mut buf, cam.sdk.into())?;
                word(&mut buf, quality.into())
            })();
            if encoded.is_err() {
                return Err("Easy7 stream request failed.".into());
            }
            map.insert(
                slot,
                Route {
                    host: host.into(),
                    cam: cam.id.clone(),
                    channel,
                    quality,
                    requested_at: Instant::now(),
                    queue_drops: 0,
                    connection: None,
                    sink: tx,
                },
            );
            (
                self.cmd_tx.try_send(buf).is_err(),
                evicted.len(),
                map.len(),
            )
        };
        if send_failed {
            self.invalidate_with("play_cmd_tx_full");
            return Err("Easy7 stream request failed.".into());
        }
        diag::log(
            "p2pa.route",
            format!(
                "play_req slot={slot} host={} rec={} ch={channel} sdk={} q={quality} evicted={evicted_count} active_routes={active_routes}",
                diag::short_id(host),
                diag::clean_label(&recorder.name),
                cam.sdk,
            ),
        );
        Ok(feed)
    }
}
pub struct Feed {
    pub subscription: Subscription,
    pub rx: mpsc::Receiver<FeedEvent>,
}
pub struct Subscription {
    client: Arc<Client>,
    slot: u32,
}
impl Drop for Subscription {
    fn drop(&mut self) {
        self.client.routes.lock().unwrap().remove(&self.slot);
        let mut buf = Vec::with_capacity(8);
        let _ = word(&mut buf, 4).and_then(|_| word(&mut buf, self.slot));
        if matches!(
            self.client.cmd_tx.try_send(buf),
            Err(mpsc::TrySendError::Full(_))
        ) {
            self.client.invalidate_with("stop_cmd_tx_full");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn runtime() -> Runtime {
        let path =
            std::env::temp_dir().join(format!("channel-test-{:032x}", rand::random::<u128>()));
        fs::create_dir(&path).unwrap();
        Runtime(path)
    }
    #[test]
    fn parse_real_channel_numbers_and_skip_invalid_hosts() {
        let devs=parse(&json!({"data":[
            {"iotId":"a","chanlist":{"data":[{"deviceName":"ch000a","iotId":"ten"},{"iotId":"one","deviceName":"ch0001"},{"iotId":"one"}]}},
            {"iotId":"b","chanlist":[{"deviceName":"0000","iotId":"zero"},{"deviceName":"0002","iotId":"two"}]},
            {"iotId":"a"},{"iotId":"bad","chanlist":{"total":12}}
        ]})).unwrap();
        assert_eq!(devs.len(), 2);
        assert_eq!(devs[0].cameras[1].number, 10);
        assert_eq!(devs[1].cameras[0].sdk, 0);
        assert_eq!(devs[1].cameras[1].number, 3);
        assert!(parse(&json!([])).is_err());
    }

    #[test]
    fn pacing_is_per_recorder_and_recovers_after_three_clean_starts() {
        let devices = parse(&json!([{"iotId":"a"}, {"iotId":"b"}])).unwrap();
        let a = devices[0].clone();
        let fast = Duration::from_millis(150);
        let slow = Duration::from_millis(300);
        assert_eq!(a.open_interval(), fast);
        a.observe_startup(false);
        assert_eq!(devices[0].open_interval(), slow);
        assert_eq!(devices[1].open_interval(), fast);
        let restored = parse(&json!([{"iotId":"a"}])).unwrap();
        restored[0].restore(a.remaining());
        assert_eq!(restored[0].open_interval(), slow);
        a.observe_startup(true);
        a.observe_startup(false);
        for expected in [slow, slow, fast, fast] {
            a.observe_startup(true);
            assert_eq!(a.open_interval(), expected);
        }
    }

    #[test]
    fn reject_oversize_and_truncated_worker_packets() {
        for n in [1, u32::MAX] {
            let mut buf = vec![0; 8];
            word(&mut buf, n).unwrap();
            assert!(read_packet(&mut &buf[..]).is_err());
        }
        let mut packet = Vec::new();
        for n in [5, 3, 1] {
            word(&mut packet, n).unwrap();
        }
        packet.push(0);
        assert!(read_packet(&mut &packet[..]).is_err());

        let mut diag_ok = Vec::new();
        for n in [6, 5, 4] {
            word(&mut diag_ok, n).unwrap();
        }
        diag_ok.extend_from_slice(b"test");
        assert_eq!(read_packet(&mut &diag_ok[..]).unwrap(), (6, 5, b"test".to_vec()));

        let mut diag_big = Vec::new();
        for n in [6, 5, 1025] {
            word(&mut diag_big, n).unwrap();
        }
        diag_big.extend(std::iter::repeat_n(b'x', 1025));
        assert!(read_packet(&mut &diag_big[..]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn profile_error_before_login_reports_stage_and_exit() {
        let child = Command::new("python3")
            .args([
                "-c",
                r#"
import struct,sys,select
assert len(sys.stdin.buffer.read(4)) == 4
sys.stdout.buffer.write(struct.pack('<III',5,3,0))
sys.stdout.buffer.flush()
assert not select.select([sys.stdin], [], [], 0.1)[0]
sys.exit(2)
"#,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let err = Client::start(runtime(), child, &AtomicBool::new(false))
            .err()
            .expect("progress must not authorize login");
        assert!(err.contains("profile initialization"), "{err}");
        assert!(err.contains("exit 0x00000002"), "{err}");
    }

    #[test]
    fn direct_runtime_excludes_relay_and_checks_inputs() {
        let dir = runtime();
        let src = Path::new("dist/p2pa");
        if !src.exists() {
            return;
        }
        stage(src, &dir.0).unwrap();
        assert!(dir.0.join("ChOneAEx.exe").is_file());
        assert!(dir.0.join("Microsoft.VC90.CRT/msvcr90.dll").is_file());
        assert!(dir.0.join("Db/NvSmart-param.db").is_file());
        assert!(dir.0.join("log").is_dir());
        assert!(!dir.0.join("myeasylog.log").exists());
        assert!(dir.0.join("UpgradeDb/NvSmart.db").is_file());
        #[cfg(not(windows))]
        assert!(!dir.0.join("lvrtmp.dll").exists());
        let empty = runtime();
        assert!(stage(&empty.0, &runtime().0).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn mock_worker_one_login_two_hosts_quality_switch_and_cleanup() {
        let rt = runtime();
        let folder = rt.0.clone();
        let child = Command::new("python3")
            .args([
                "-c",
                r#"
import sys,json,struct
r=sys.stdin.buffer
w=sys.stdout.buffer
def num():return struct.unpack('<I',r.read(4))[0]
def field():return r.read(num()).decode()
def packet(kind,arg=0,data=b''):
    w.write(struct.pack('<III',kind,arg,len(data))+data)
    w.flush()
assert 40000<=num()<60000
packet(5,3)
packet(6,8,b'ctrl name=init code=200 len=0')
packet(5,8)
packet(5,10)
packet(0)
assert num()==1 and [field() for i in range(3)]==['sample','fake only','TH'] and field()
packet(6,8,b'ctrl name=login code=200 len=0')
packet(1,200)
assert num()==2
packet(6,8,b'ctrl name=list code=200 len=32')
packet(2,200,b'[{"iotId":"a"},{"iotId":"b"}]')
assert num()==6 and field()=='a'
assert num()==6 and field()=='b'
for expected_host,expected_quality in [('a',1),('b',1),('a',0)]:
    op=num()
    if op==4:
        num()
        op=num()
    assert op==3
    slot,host,cam,channel,quality=num(),field(),field(),num(),num()
    assert (host,cam,channel,quality)==(expected_host,expected_host+'_p',1,expected_quality)
    packet(6,5,b'start_play_ok slot=1 conn=99 ms=12')
    packet(3,slot,struct.pack('<I',99))
    for cid in ('wrong',cam):
        meta=json.dumps(dict(__type__='data',hostId=host,channelId=cid,connectId=99)).encode()
        packet(4,len(meta),meta+cid.encode()+bytes([quality]))
while num()==4:num()
"#,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let login = Login {
            username: "sample".into(),
            password: "fake only".into(),
            region: "TH".into(),
        };
        let client = Client::connect(
            rt,
            child,
            &login,
            login.country().unwrap(),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(client.devices.len(), 2);
        assert!(!client.is_closed());
        assert!(client.switch_until().is_none());
        let switched = Instant::now();
        client.switching(true);
        assert!(client.switch_until().unwrap() >= switched + Duration::from_millis(550));
        client.switching(false);
        assert!(client.switch_until().unwrap() >= switched + Duration::from_millis(800));
        assert!(client.try_reserve_open(Duration::from_millis(50)));
        assert!(!client.try_reserve_open(Duration::from_millis(50)));
        let a = client.play("a", 1, 1).unwrap();
        let b = client.play("b", 1, 1).unwrap();
        let timeout = Duration::from_secs(2);
        assert_eq!(a.rx.recv_timeout(timeout).unwrap(), FeedEvent::Acked);
        assert_eq!(
            a.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"a_p\x01".to_vec())
        );
        assert_eq!(b.rx.recv_timeout(timeout).unwrap(), FeedEvent::Acked);
        assert_eq!(
            b.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"b_p\x01".to_vec())
        );
        drop(a);
        let main = client.play("a", 1, 0).unwrap();
        assert_eq!(main.rx.recv_timeout(timeout).unwrap(), FeedEvent::Acked);
        assert_eq!(
            main.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"a_p\x00".to_vec())
        );
        drop((b, main, client));
        assert!(!folder.exists());
    }

    #[cfg(unix)]
    #[test]
    fn late_control_packet_after_connect_keeps_worker_alive() {
        let rt = runtime();
        let child = Command::new("python3")
            .args([
                "-c",
                r#"
import sys,json,struct
r=sys.stdin.buffer
w=sys.stdout.buffer
def num():return struct.unpack('<I',r.read(4))[0]
def field():return r.read(num()).decode()
def packet(kind,arg=0,data=b''):
    w.write(struct.pack('<III',kind,arg,len(data))+data)
    w.flush()
assert 40000<=num()<60000
packet(0)
assert num()==1 and [field() for i in range(4)]
packet(1,200)
assert num()==2
packet(2,200,b'[{"iotId":"a"}]')
assert num()==6 and field()=='a'
# Wait for play() so connect() has definitely returned and dropped rx.
assert num()==3
slot,host,cam,channel,quality=num(),field(),field(),num(),num()
packet(1,200)
packet(3,slot,struct.pack('<I',42))
meta=json.dumps(dict(__type__='data',hostId=host,channelId=cam,connectId=42)).encode()
packet(4,len(meta),meta+b'frame')
while num()==4:num()
"#,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let login = Login {
            username: "sample".into(),
            password: "fake only".into(),
            region: "TH".into(),
        };
        let client = Client::connect(
            rt,
            child,
            &login,
            login.country().unwrap(),
            &AtomicBool::new(false),
        )
        .unwrap();
        let feed = client.play("a", 1, 1).unwrap();
        assert_eq!(
            feed.rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            FeedEvent::Acked
        );
        assert_eq!(
            feed.rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            FeedEvent::Packet(b"frame".to_vec())
        );
        assert!(!client.is_closed());
        drop((feed, client));
    }

    #[cfg(unix)]
    #[test]
    fn early_frames_replay_on_ack_and_overlap_evicts_old_route() {
        let rt = runtime();
        let child = Command::new("python3")
            .args([
                "-c",
                r#"
import sys,json,struct
r=sys.stdin.buffer
w=sys.stdout.buffer
def num():return struct.unpack('<I',r.read(4))[0]
def field():return r.read(num()).decode()
def packet(kind,arg=0,data=b''):
    w.write(struct.pack('<III',kind,arg,len(data))+data)
    w.flush()
assert 40000<=num()<60000
packet(0)
assert num()==1 and [field() for i in range(4)]
packet(1,200)
assert num()==2
packet(2,200,b'[{"iotId":"a"},{"iotId":"b"}]')
assert num()==6 and field()=='a'
assert num()==6 and field()=='b'
assert num()==3
slot1,host,cam,channel,quality=num(),field(),field(),num(),num()
meta=json.dumps(dict(__type__='data',hostId=host,channelId=cam,connectId=77)).encode()
# Send early IDR + P-frame BEFORE the kind-3 connection ack.
packet(4,len(meta),meta+b'idr')
packet(4,len(meta),meta+b'pframe')
packet(3,slot1,struct.pack('<I',77))
# Second play on same (host, cam) even with different quality must stop(slot1) first.
assert num()==4 and num()==slot1
assert num()==3
slot2,host2,cam2,channel2,quality2=num(),field(),field(),num(),num()
assert quality2==0
packet(3,slot2,struct.pack('<I',88))
meta2=json.dumps(dict(__type__='data',hostId=host2,channelId=cam2,connectId=88)).encode()
packet(4,len(meta2),meta2+b'fresh')
while num()==4:num()
"#,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let login = Login {
            username: "sample".into(),
            password: "fake only".into(),
            region: "TH".into(),
        };
        let client = Client::connect(
            rt,
            child,
            &login,
            login.country().unwrap(),
            &AtomicBool::new(false),
        )
        .unwrap();
        let timeout = Duration::from_secs(2);
        let feed1 = client.play("a", 1, 1).unwrap();
        assert_eq!(feed1.rx.recv_timeout(timeout).unwrap(), FeedEvent::Acked);
        assert_eq!(
            feed1.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"idr".to_vec())
        );
        assert_eq!(
            feed1.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"pframe".to_vec())
        );
        let feed2 = client.play("a", 1, 0).unwrap();
        assert!(matches!(
            feed1.rx.recv_timeout(timeout),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
        assert_eq!(feed2.rx.recv_timeout(timeout).unwrap(), FeedEvent::Acked);
        assert_eq!(
            feed2.rx.recv_timeout(timeout).unwrap(),
            FeedEvent::Packet(b"fresh".to_vec())
        );
        assert!(!client.is_closed());
        // A single offline camera retrying repeatedly must not kill a healthy worker.
        for _ in 0..8 {
            client.observe_stream_failure_within("a", 1, false, Duration::ZERO);
            assert!(!client.is_closed());
        }
        // Burst failures right after an idle period must not immediately kill the
        // worker before the continuous stall window elapses.
        client.observe_stream_failure_within("b", 1, false, Duration::from_secs(20));
        assert!(!client.is_closed());
        // Once the continuous stall window has elapsed across distinct cameras,
        // the worker is invalidated for recovery.
        client.observe_stream_failure_within("b", 1, false, Duration::ZERO);
        assert!(client.is_closed());
        drop((feed1, feed2, client));
    }
}
