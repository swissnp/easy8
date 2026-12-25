//! One isolated Windows Easy7 worker serves all channels on an A account.
//! Only direct playback is enabled. Never stage the vendor RTMP library.
use crate::easylive::{load_countries, Country};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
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
        let mut remaining = self.clean_starts_needed.lock().unwrap();
        *remaining = if clean {
            remaining.saturating_sub(1)
        } else {
            3
        };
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
            if list["total"].as_u64().unwrap_or(0) > 0 {
                continue;
            }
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
struct Route {
    host: String,
    cam: String,
    connection: Option<u32>,
    sink: mpsc::SyncSender<Vec<u8>>,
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
    if len > 4194304 + 65536 || kind > 5 || (kind == 5 && len != 0) {
        return Err(io::Error::other("Invalid Easy7 packet"));
    }
    let mut data = vec![0; len as usize];
    r.read_exact(&mut data)?;
    Ok((kind, arg, data))
}
fn route(routes: &Routes, kind: u32, arg: u32, mut data: Vec<u8>) {
    if kind == 3 {
        let mut map = routes.lock().unwrap();
        if let Ok(id) = data.as_slice().try_into() {
            if let Some(r) = map.get_mut(&arg) {
                r.connection = Some(u32::from_le_bytes(id))
            }
        } else {
            map.remove(&arg);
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
        for r in routes.lock().unwrap().values() {
            if r.connection == Some(id)
                && r.host == text(&meta["hostId"])
                && r.cam == text(&meta["channelId"])
            {
                let _ = r.sink.try_send(data.split_off(arg as usize));
                break;
            }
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
    child: Child,
    switch_until: Mutex<Option<Instant>>,
    pipe: Mutex<ChildStdin>,
    next: AtomicU32,
    routes: Routes,
    closed: Arc<AtomicBool>,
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
        if let Ok(p) = self.pipe.get_mut() {
            let _ = word(p, 5);
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(40));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Client {
    pub fn login(creds: &Login, cancelled: &AtomicBool) -> Result<Arc<Self>, String> {
        let country = creds.country()?;
        let (runtime, child) = launch()?;
        Self::connect(runtime, child, creds, country, cancelled)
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
                        status = self.child.try_wait().ok().flatten();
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
    ) -> Result<(Self, mpsc::Receiver<Message>), String> {
        let mut reader = child.stdout.take().unwrap();
        let mut client = Client {
            switch_until: Mutex::new(None),
            pipe: Mutex::new(child.stdin.take().unwrap()),
            child,
            next: AtomicU32::new(1),
            routes: Default::default(),
            closed: Default::default(),
            devices: vec![],
            _runtime: runtime,
        };
        let (tx, rx) = mpsc::channel();
        let routes = client.routes.clone();
        let closed = client.closed.clone();
        thread::spawn(move || {
            while let Ok((kind, arg, data)) = read_packet(&mut reader) {
                if matches!(kind, 3 | 4) {
                    route(&routes, kind, arg, data)
                } else if tx.send((kind, arg, data)).is_err() {
                    break;
                }
            }
            closed.store(true, Ordering::Release);
            routes.lock().unwrap().clear();
        });
        let out = client.pipe.get_mut().unwrap();
        word(out, 40000 + rand::random::<u32>() % 19990)
            .map_err(|e| format!("P2P(A) could not initialize the worker pipe. {e}"))?;
        client.wait_for(&rx, 0, 30, cancelled)?;
        Ok((client, rx))
    }

    // Stop at exactly the readiness boundary used by real sign-ins.
    #[cfg(windows)]
    pub fn check_startup() -> Result<(), String> {
        let (runtime, child) = launch()?;
        let (_client, _rx) = Self::start(runtime, child, &AtomicBool::new(false))?;
        Ok(())
    }

    fn connect(
        runtime: Runtime,
        child: Child,
        creds: &Login,
        country: Country,
        cancelled: &AtomicBool,
    ) -> Result<Arc<Self>, String> {
        let (mut client, rx) = Self::start(runtime, child, cancelled)?;
        if cancelled.load(Ordering::Acquire) {
            return Err("P2P(A) cancelled.".into());
        }
        let failed = "P2P(A) worker closed the command pipe.";
        let out = client.pipe.get_mut().unwrap();
        word(out, 1).map_err(|_| failed)?;
        for s in [
            &creds.username,
            &creds.password,
            &country.abbr,
            &country.api_domain,
        ] {
            field(out, s).map_err(|_| failed)?;
        }
        if client.wait_for(&rx, 1, 40, cancelled)?.0 != 200 {
            return Err("Easy7 rejected the P2P(A) sign-in.".into());
        }
        word(client.pipe.get_mut().unwrap(), 2).map_err(|_| failed)?;
        let (_, bytes) = client.wait_for(&rx, 2, 65, cancelled)?;
        client.devices =
            parse(&serde_json::from_slice(&bytes).map_err(|_| "Invalid P2P(A) response.")?)?;
        for recorder in &client.devices {
            if cancelled.load(Ordering::Acquire) {
                return Err(failed.into());
            }
            let out = client.pipe.get_mut().unwrap();
            word(out, 6)
                .and_then(|_| field(out, &recorder.id))
                .map_err(|_| failed)?;
        }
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
    pub fn play(self: &Arc<Self>, host: &str, channel: u16, quality: u8) -> Result<Feed, String> {
        if self.closed.load(Ordering::Acquire) {
            return Err("P2P(A) worker stopped.".into());
        }
        let cam = self
            .recorder(host)
            .and_then(|d| d.cameras.iter().find(|c| c.number == channel))
            .ok_or("Unknown A camera.")?;
        let (tx, rx) = mpsc::sync_channel(16);
        let slot = self.next.fetch_add(1, Ordering::Relaxed);
        self.routes.lock().unwrap().insert(
            slot,
            Route {
                host: host.into(),
                cam: cam.id.clone(),
                connection: None,
                sink: tx,
            },
        );
        let feed = Feed {
            subscription: Subscription {
                client: self.clone(),
                slot,
            },
            rx,
        };
        let mut out = self.pipe.lock().unwrap();
        let p = &mut *out;
        let result = (|| -> io::Result<()> {
            word(p, 3)?;
            word(p, slot)?;
            field(p, host)?;
            field(p, &cam.id)?;
            word(p, cam.sdk.into())?;
            word(p, quality.into())
        })();
        drop(out);
        result.map_err(|_| "Easy7 stream request failed.")?;
        Ok(feed)
    }
}
pub struct Feed {
    pub subscription: Subscription,
    pub rx: mpsc::Receiver<Vec<u8>>,
}
pub struct Subscription {
    client: Arc<Client>,
    slot: u32,
}
impl Drop for Subscription {
    fn drop(&mut self) {
        self.client.routes.lock().unwrap().remove(&self.slot);
        let mut out = self.client.pipe.lock().unwrap();
        let _ = word(&mut *out, 4).and_then(|_| word(&mut *out, self.slot));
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
packet(5,8)
packet(5,10)
packet(0)
assert num()==1 and [field() for i in range(3)]==['sample','fake only','TH'] and field()
packet(1,200)
assert num()==2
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
        let a = client.play("a", 1, 1).unwrap();
        let b = client.play("b", 1, 1).unwrap();
        let timeout = Duration::from_secs(2);
        assert_eq!(a.rx.recv_timeout(timeout).unwrap(), b"a_p\x01");
        assert_eq!(b.rx.recv_timeout(timeout).unwrap(), b"b_p\x01");
        drop(a);
        let main = client.play("a", 1, 0).unwrap();
        assert_eq!(main.rx.recv_timeout(timeout).unwrap(), b"a_p\x00");
        drop((b, main, client));
        assert!(!folder.exists());
    }
}
