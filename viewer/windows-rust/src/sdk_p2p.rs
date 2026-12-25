//! Dynamic FFI bindings to Tiandy P2P V3 (`p2pv3client.dll` / `libp2pv3client.dylib`)
//! and optional PlaySDK (`PlaySdkM4.dll` / `libplaysdk.dylib`), plus a pure-Rust SDV
//! packet parser fallback.

use crate::decoder::{CODEC_H264, CODEC_HEVC, CODEC_MJPEG};
use crate::sdk_lan::{RawFrameInfo, RawFrameNotify, RawVideoPacket};
use libloading::Library;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_short, c_uchar, c_uint, c_void, CString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

// P2PClientCmdCallBack enum values verified from Easy7 VMS P2P V3 library
pub const P2P_CLI_CMD_CONNECTED: c_int = 1;
pub const P2P_CLI_CMD_ERROR: c_int = 2;
#[allow(dead_code)]
pub const P2P_CLI_STREAM_RELAY_2_HOLE: c_int = 3;
pub const P2P_CLI_STREAM_RELAY: c_int = 4;
pub const P2P_CLI_STREAM_HOLE: c_int = 5;

const PLAY_VIDEO_HEADER_LEN: usize = 88;
const CTRL_REGIST_RAW_FRAME_NOTIFY: c_int = 6;
const RAW_NOTIFY_FORBID_DECODE: c_int = 1;

#[repr(C)]
struct RawFrameNotifyInfo {
    cbk_raw_frame_notify: Option<RawFrameNotify>,
    user_data: *mut c_void,
    forbid_decode_enable: c_int,
}

type FnP2pCliInit = unsafe extern "C" fn(*const c_char) -> c_int;
type FnP2pCliSetNatserver = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnP2pAddrListNew = unsafe extern "C" fn() -> *mut c_void;
type FnP2pAddrListFree = unsafe extern "C" fn(*mut c_void);
type FnP2pAddrFromString = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type FnP2pAddrSetPort = unsafe extern "C" fn(*mut c_void, u16) -> c_int;
type FnP2pAppendAddr = unsafe extern "C" fn(*mut c_void, *const c_void) -> c_int;

type FnSendMsgCb = unsafe extern "C" fn(*mut c_void, *const c_char, usize, *mut c_void) -> c_int;
type FnCmdCb = unsafe extern "C" fn(*mut c_void, c_int, *mut c_void, *mut c_void, usize) -> c_int;
type FnFrameCb = unsafe extern "C" fn(c_short, c_short, *mut c_void, usize, *mut c_void) -> c_int;
type FnInfoCb = unsafe extern "C" fn(c_short, c_short, *mut c_void, usize, *mut c_void) -> c_int;

type FnP2pCliCreate =
    unsafe extern "C" fn(*const c_char, FnSendMsgCb, FnCmdCb, c_char, *mut c_void) -> *mut c_void;
type FnP2pCliConnect = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> c_int;
type FnP2pCliIncomingMsg = unsafe extern "C" fn(*mut c_void, *const c_char, usize) -> c_int;
type FnP2pCliOpenStream = unsafe extern "C" fn(
    *mut c_void,
    u16,
    u32,
    *const c_char,
    FnFrameCb,
    FnInfoCb,
    *mut c_void,
) -> c_int;
type FnP2pCliCloseStream = unsafe extern "C" fn(*mut c_void, u16, u32) -> c_int;
type FnP2pCliFree = unsafe extern "C" fn(*mut c_void);

type FnTcCreatePlayer = unsafe extern "system" fn(*mut c_void, *mut c_uchar, c_int, c_int) -> c_int;
type FnTcPlayerControl =
    unsafe extern "system" fn(c_int, c_int, *mut c_void, c_int, *mut c_void) -> c_int;
type FnTcPutStream = unsafe extern "system" fn(c_int, *mut c_uchar, c_int) -> c_int;
type FnTcDeletePlayer = unsafe extern "system" fn(c_int) -> c_int;
type FnTcSetDecryptKey = unsafe extern "system" fn(c_int, *mut c_char, c_int) -> c_int;

#[derive(Debug)]
pub enum P2pEvent {
    SendMsg(Vec<u8>),
    Connected,
    StreamHole,
    StreamRelay,
    CmdError,
    Frame(RawVideoPacket),
}

struct PlaySdk {
    _lib: Library,
    create_player: FnTcCreatePlayer,
    player_control: FnTcPlayerControl,
    put_stream: FnTcPutStream,
    delete_player: FnTcDeletePlayer,
    set_decrypt_key: Option<FnTcSetDecryptKey>,
}

unsafe impl Send for PlaySdk {}
unsafe impl Sync for PlaySdk {}

pub struct P2pSdk {
    _deps: Vec<Library>,
    _lib: Library,
    play: Option<PlaySdk>,
    cli_init: FnP2pCliInit,
    cli_set_natserver: FnP2pCliSetNatserver,
    addr_list_new: FnP2pAddrListNew,
    addr_list_free: FnP2pAddrListFree,
    addr_from_string: FnP2pAddrFromString,
    addr_set_port: FnP2pAddrSetPort,
    append_addr: FnP2pAppendAddr,
    cli_create: FnP2pCliCreate,
    cli_connect: FnP2pCliConnect,
    cli_incoming_msg: FnP2pCliIncomingMsg,
    cli_open_stream: FnP2pCliOpenStream,
    cli_close_stream: FnP2pCliCloseStream,
    cli_free: FnP2pCliFree,
    inited: Mutex<bool>,
}

unsafe impl Send for P2pSdk {}
unsafe impl Sync for P2pSdk {}

static GLOBAL_P2P: OnceLock<Result<P2pSdk, String>> = OnceLock::new();

fn candidate_paths(names: &[&str], subdirs: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.to_path_buf());
            if let Some(p) = dir.parent() {
                roots.push(p.to_path_buf());
                if let Some(pp) = p.parent() {
                    roots.push(pp.to_path_buf());
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.clone());
        if let Some(p) = cwd.parent() {
            roots.push(p.to_path_buf());
        }
    }
    for root in roots {
        for sub in subdirs {
            let base = if sub.is_empty() {
                root.clone()
            } else {
                root.join(sub)
            };
            for n in names {
                out.push(base.join(n));
            }
        }
    }
    for n in names {
        out.push(PathBuf::from(n));
    }
    out
}

fn load_play_sdk() -> Option<PlaySdk> {
    let names: &[&str] = if cfg!(windows) {
        &["PlaySdkM4.dll", "playsdk.dll", "libplaysdk.dll"]
    } else if cfg!(target_os = "macos") {
        &["libplaysdk.dylib"]
    } else {
        &["libplaysdk.so"]
    };
    for path in candidate_paths(names, &["", "p2plib"]) {
        unsafe {
            if let Ok(lib) = Library::new(&path) {
                let create_player = lib.get::<FnTcCreatePlayer>(b"TC_CreatePlayerFromStreamEx\0").ok().map(|s| *s);
                let player_control = lib.get::<FnTcPlayerControl>(b"TC_PlayerControl\0").ok().map(|s| *s);
                let put_stream = lib.get::<FnTcPutStream>(b"TC_PutStreamToPlayer\0").ok().map(|s| *s);
                let delete_player = lib.get::<FnTcDeletePlayer>(b"TC_DeletePlayer\0").ok().map(|s| *s);
                let set_decrypt_key = lib.get::<FnTcSetDecryptKey>(b"TC_SetVideoDecryptKey\0").ok().map(|s| *s);
                if let (Some(create_player), Some(player_control), Some(put_stream), Some(delete_player)) =
                    (create_player, player_control, put_stream, delete_player)
                {
                    return Some(PlaySdk {
                        _lib: lib,
                        create_player,
                        player_control,
                        put_stream,
                        delete_player,
                        set_decrypt_key,
                    });
                }
            }
        }
    }
    None
}

impl P2pSdk {
    pub fn global() -> Result<&'static P2pSdk, String> {
        GLOBAL_P2P
            .get_or_init(Self::load)
            .as_ref()
            .map_err(Clone::clone)
    }

    fn load() -> Result<Self, String> {
        let names: &[&str] = if cfg!(windows) {
            &["p2pv3client.dll", "libp2pv3client.dll"]
        } else if cfg!(target_os = "macos") {
            &["libp2pv3client.dylib"]
        } else {
            &["libp2pv3client.so"]
        };
        let mut existing_err: Option<String> = None;
        let mut last_err = String::new();
        let mut loaded = None;
        let mut deps: Vec<Library> = Vec::new();
        for path in candidate_paths(names, &["", "p2plib"]) {
            if path.is_file() {
                if let Some(dir) = path.parent() {
                    let preload_names: &[&str] = if cfg!(windows) {
                        &["ucrtbased.dll", "vcruntime140d.dll", "libcurl-x64.dll"]
                    } else if cfg!(target_os = "macos") {
                        &["libcrypto.1.1.dylib", "libssl.1.1.dylib", "libcurl.dylib"]
                    } else {
                        &[]
                    };
                    for dep_name in preload_names {
                        let dep_path = dir.join(dep_name);
                        if dep_path.is_file() {
                            if let Ok(dl) = unsafe { Library::new(&dep_path) } {
                                deps.push(dl);
                            }
                        }
                    }
                }
            }
            unsafe {
                match Library::new(&path) {
                    Ok(lib) => {
                        loaded = Some(lib);
                        break;
                    }
                    Err(e) => {
                        let msg = format!("{}: {e}", path.display());
                        if path.is_file() && existing_err.is_none() {
                            existing_err = Some(msg.clone());
                        }
                        last_err = msg;
                    }
                }
            }
        }
        let lib = loaded.ok_or_else(|| {
            let detail = existing_err.unwrap_or(last_err);
            if cfg!(windows) {
                format!(
                    "Missing p2pv3client.dll for EasyLive P2P V3 (place p2pv3client.dll next to channel-one.exe). Error: {detail}"
                )
            } else {
                format!("Missing libp2pv3client library. Error: {detail}")
            }
        })?;

        unsafe {
            macro_rules! sym {
                ($name:literal, $ty:ty) => {
                    *lib.get::<$ty>($name)
                        .map_err(|e| format!("Missing P2P symbol: {e}"))?
                };
            }
            let cli_init = sym!(b"p2p_cli_init\0", FnP2pCliInit);
            let cli_set_natserver = sym!(b"p2p_cli_set_natserver\0", FnP2pCliSetNatserver);
            let addr_list_new = sym!(b"p2p_address_list_new\0", FnP2pAddrListNew);
            let addr_list_free = sym!(b"p2p_address_free_list\0", FnP2pAddrListFree);
            let addr_from_string = sym!(b"p2p_address_from_string\0", FnP2pAddrFromString);
            let addr_set_port = sym!(b"p2p_address_set_port\0", FnP2pAddrSetPort);
            let append_addr = sym!(b"p2p_append_address\0", FnP2pAppendAddr);
            let cli_create = sym!(b"p2p_cli_create\0", FnP2pCliCreate);
            let cli_connect = sym!(b"p2p_cli_connect\0", FnP2pCliConnect);
            let cli_incoming_msg = sym!(b"p2p_cli_incoming_msg\0", FnP2pCliIncomingMsg);
            let cli_open_stream = sym!(b"p2p_cli_open_stream\0", FnP2pCliOpenStream);
            let cli_close_stream = sym!(b"p2p_cli_close_stream\0", FnP2pCliCloseStream);
            let cli_free = sym!(b"p2p_cli_free\0", FnP2pCliFree);

            Ok(Self {
                _deps: deps,
                _lib: lib,
                play: load_play_sdk(),
                cli_init,
                cli_set_natserver,
                addr_list_new,
                addr_list_free,
                addr_from_string,
                addr_set_port,
                append_addr,
                cli_create,
                cli_connect,
                cli_incoming_msg,
                cli_open_stream,
                cli_close_stream,
                cli_free,
                inited: Mutex::new(false),
            })
        }
    }

    pub fn ensure_initialized(&self, local_id: &str) -> Result<(), String> {
        let mut guard = self.inited.lock().map_err(|_| "P2P init lock poisoned")?;
        if !*guard {
            let c_id = CString::new(local_id).map_err(|_| "Invalid client_id")?;
            let rc = unsafe { (self.cli_init)(c_id.as_ptr()) };
            if rc != 0 {
                return Err(format!("p2p_cli_init failed (code {rc})."));
            }
            *guard = true;
        }
        Ok(())
    }
}

struct ChannelState {
    channel: u16,
    stream: u8,
    via_relay: bool,
    player_id: c_int,
    sdv_codec: u32,
}

struct ClientContext {
    sdk: &'static P2pSdk,
    events_tx: mpsc::SyncSender<P2pEvent>,
    allow_relay: AtomicBool,
    connected: AtomicBool,
    relay_seen: AtomicBool,
    cmd_error: AtomicBool,
    stopping: AtomicBool,
    decrypt_key: Mutex<String>,
    channels: Mutex<HashMap<u32, ChannelState>>,
}

static CLIENT_REGISTRY: OnceLock<Mutex<HashMap<usize, Arc<ClientContext>>>> = OnceLock::new();
static PLAY_ROUTES: OnceLock<Mutex<HashMap<usize, (Arc<ClientContext>, u16)>>> = OnceLock::new();
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn client_registry() -> &'static Mutex<HashMap<usize, Arc<ClientContext>>> {
    CLIENT_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn play_routes() -> &'static Mutex<HashMap<usize, (Arc<ClientContext>, u16)>> {
    PLAY_ROUTES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn make_key(ch: u16, stream: u8) -> u32 {
    ((ch as u32) << 16) | (stream as u32)
}

pub fn codec_from_sdv_mode(mode: u16) -> u32 {
    if mode == 23 {
        CODEC_HEVC
    } else if mode == 41 {
        CODEC_MJPEG
    } else {
        CODEC_H264
    }
}

/// Inspect Annex-B NAL unit headers (or JPEG SOI) to reliably distinguish HEVC, H.264, and MJPEG.
pub fn detect_codec_from_annexb(bytes: &[u8], fallback: u32) -> u32 {
    if bytes.len() >= 3 && bytes[0] == 0xff && bytes[1] == 0xd8 && bytes[2] == 0xff {
        return CODEC_MJPEG;
    }
    let limit = bytes.len().min(4096);
    let mut i = 0usize;
    while i + 4 < limit {
        if bytes[i] == 0 && bytes[i + 1] == 0 {
            let pos = if bytes[i + 2] == 1 {
                i + 3
            } else if bytes[i + 2] == 0 && bytes[i + 3] == 1 {
                i + 4
            } else {
                i += 1;
                continue;
            };
            if pos + 1 < bytes.len() {
                let b0 = bytes[pos];
                let b1 = bytes[pos + 1];
                let hevc_nal = (b0 >> 1) & 0x3f;
                if (b0 & 0x81) == 0 && (b1 & 0x07) >= 1 && matches!(hevc_nal, 32..=34) {
                    return CODEC_HEVC;
                }
                let avc_nal = b0 & 0x1f;
                if (b0 & 0x80) == 0 && matches!(avc_nal, 7 | 8) {
                    return CODEC_H264;
                }
            }
            i = pos;
        } else {
            i += 1;
        }
    }
    fallback
}

/// Pure-Rust fallback parser for unencrypted Tiandy SDV frames when PlaySDK is unavailable.
pub fn parse_sdv_direct(sdv_codec: &mut u32, bytes: &[u8]) -> Option<(u32, Vec<u8>)> {
    if (bytes.len() == 53 || bytes.len() == 88) && bytes.get(8) == Some(&0xff) {
        let mode = u16::from_le_bytes([bytes[6], bytes[7]]);
        *sdv_codec = codec_from_sdv_mode(mode);
        return None;
    }
    if bytes.len() <= 32 {
        return None;
    }
    let frame_id = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if frame_id != 0x0200_0000 {
        return None;
    }
    let frame_type = bytes[8];
    if frame_type > 2 {
        return None;
    }
    let vlen = u32::from_le_bytes([bytes[0x14], bytes[0x15], bytes[0x16], bytes[0x17]]) as usize;
    let flags = u16::from_le_bytes([bytes[0x1e], bytes[0x1f]]);
    let mut offset = 32usize;
    if (flags & 0x0c) == 0x08 && bytes.len() > 36 {
        let ext_len = u32::from_le_bytes([bytes[32], bytes[33], bytes[34], bytes[35]]) as usize;
        if ext_len <= bytes.len() - 32 {
            offset += ext_len;
        }
    }
    if vlen == 0 || vlen > 8_388_608 || offset + vlen > bytes.len() {
        return None;
    }
    let payload = &bytes[offset..offset + vlen];
    *sdv_codec = detect_codec_from_annexb(payload, *sdv_codec);
    Some((*sdv_codec, payload.to_vec()))
}

unsafe extern "system" fn on_play_raw_frame(
    _id: c_uint,
    data: *mut c_uchar,
    len: c_int,
    info: *mut RawFrameInfo,
    user: *mut c_void,
) {
    if data.is_null() || info.is_null() || len < 1 || len > 8_388_608 {
        return;
    }
    let rf = &*info;
    if rf.frame_type > 2 {
        return;
    }
    let enc = rf.encoder;
    if enc != CODEC_H264 && enc != CODEC_HEVC && enc != CODEC_MJPEG {
        return;
    }
    let route_id = user as usize;
    let route = play_routes()
        .lock()
        .ok()
        .and_then(|g| g.get(&route_id).cloned());
    if let Some((ctx, ch)) = route {
        if ctx.stopping.load(Ordering::Relaxed) {
            return;
        }
        if !ctx.allow_relay.load(Ordering::Relaxed)
            && (ctx.relay_seen.load(Ordering::Relaxed) || ctx.cmd_error.load(Ordering::Relaxed))
        {
            return;
        }
        let slice = std::slice::from_raw_parts(data, len as usize);
        let codec = detect_codec_from_annexb(slice, enc);
        let _ = ctx.events_tx.try_send(P2pEvent::Frame(RawVideoPacket {
            channel: ch,
            codec,
            data: slice.to_vec(),
        }));
    }
}

unsafe extern "C" fn on_send_msg(
    _client: *mut c_void,
    data: *const c_char,
    len: usize,
    user: *mut c_void,
) -> c_int {
    if data.is_null() || len == 0 || len > 1_048_576 {
        return -1;
    }
    let cid = user as usize;
    let ctx = client_registry()
        .lock()
        .ok()
        .and_then(|g| g.get(&cid).cloned());
    if let Some(ctx) = ctx {
        let slice = std::slice::from_raw_parts(data as *const u8, len);
        let _ = ctx.events_tx.try_send(P2pEvent::SendMsg(slice.to_vec()));
        return 0;
    }
    -1
}

unsafe extern "C" fn on_cmd(
    _client: *mut c_void,
    cmd: c_int,
    user: *mut c_void,
    _data: *mut c_void,
    _len: usize,
) -> c_int {
    let cid = user as usize;
    let ctx = client_registry()
        .lock()
        .ok()
        .and_then(|g| g.get(&cid).cloned());
    if let Some(ctx) = ctx {
        match cmd {
            P2P_CLI_CMD_CONNECTED => {
                ctx.connected.store(true, Ordering::Relaxed);
                let _ = ctx.events_tx.try_send(P2pEvent::Connected);
            }
            P2P_CLI_STREAM_HOLE => {
                let _ = ctx.events_tx.try_send(P2pEvent::StreamHole);
            }
            P2P_CLI_STREAM_RELAY => {
                ctx.relay_seen.store(true, Ordering::Relaxed);
                let _ = ctx.events_tx.try_send(P2pEvent::StreamRelay);
            }
            P2P_CLI_CMD_ERROR => {
                ctx.cmd_error.store(true, Ordering::Relaxed);
                let _ = ctx.events_tx.try_send(P2pEvent::CmdError);
            }
            _ => {}
        }
    }
    0
}

unsafe extern "C" fn on_info(
    _ch: c_short,
    _stream: c_short,
    _data: *mut c_void,
    _len: usize,
    _user: *mut c_void,
) -> c_int {
    0
}

unsafe extern "C" fn on_frame(
    ch_arg: c_short,
    stream_arg: c_short,
    data: *mut c_void,
    len: usize,
    user: *mut c_void,
) -> c_int {
    let cid = user as usize;
    let ctx = match client_registry()
        .lock()
        .ok()
        .and_then(|g| g.get(&cid).cloned())
    {
        Some(c) => c,
        None => return -1,
    };
    if ctx.stopping.load(Ordering::Relaxed) {
        return -1;
    }
    if !ctx.allow_relay.load(Ordering::Relaxed)
        && (ctx.relay_seen.load(Ordering::Relaxed) || ctx.cmd_error.load(Ordering::Relaxed))
    {
        return -1;
    }
    if data.is_null() || len == 0 || len > 8_388_608 {
        return 0;
    }
    let ch = if ch_arg > 0 { ch_arg as u16 } else { 1 };
    let st_no = if stream_arg >= 0 { stream_arg as u8 } else { 1 };
    let key = make_key(ch, st_no);
    let bytes = std::slice::from_raw_parts(data as *const u8, len);

    let mut ch_guard = match ctx.channels.lock() {
        Ok(g) => g,
        Err(_) => return 0,
    };
    let Some(st) = ch_guard.get_mut(&key) else {
        return 0;
    };

    if st.player_id < 0 && (len == 53 || len == 88) {
        if let Some(play) = &ctx.sdk.play {
            let mut hdr = [0u8; PLAY_VIDEO_HEADER_LEN];
            let copy_len = len.min(PLAY_VIDEO_HEADER_LEN);
            hdr[..copy_len].copy_from_slice(&bytes[..copy_len]);
            let pid = (play.create_player)(
                std::ptr::null_mut(),
                hdr.as_mut_ptr(),
                PLAY_VIDEO_HEADER_LEN as c_int,
                0,
            );
            if pid >= 0 {
                if let (Some(set_key), Ok(k)) = (play.set_decrypt_key, ctx.decrypt_key.lock()) {
                    if !k.is_empty() {
                        if let Ok(ck) = CString::new(k.as_str()) {
                            let _ = set_key(pid, ck.as_ptr() as *mut c_char, k.len() as c_int);
                        }
                    }
                }
                let route_id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                if let Ok(mut pr) = play_routes().lock() {
                    pr.insert(route_id, (ctx.clone(), st.channel));
                }
                let mut rfn = RawFrameNotifyInfo {
                    cbk_raw_frame_notify: Some(on_play_raw_frame),
                    user_data: route_id as *mut c_void,
                    forbid_decode_enable: RAW_NOTIFY_FORBID_DECODE,
                };
                if (play.player_control)(
                    pid,
                    CTRL_REGIST_RAW_FRAME_NOTIFY,
                    &mut rfn as *mut _ as *mut c_void,
                    std::mem::size_of::<RawFrameNotifyInfo>() as c_int,
                    std::ptr::null_mut(),
                ) == 0
                {
                    st.player_id = pid;
                    return 0;
                }
                if let Ok(mut pr) = play_routes().lock() {
                    pr.remove(&route_id);
                }
                let _ = (play.delete_player)(pid);
            }
        }
    }

    if st.player_id >= 0 {
        if let Some(play) = &ctx.sdk.play {
            let _ = (play.put_stream)(st.player_id, data as *mut c_uchar, len as c_int);
            return 0;
        }
    }

    if let Some((codec, payload)) = parse_sdv_direct(&mut st.sdv_codec, bytes) {
        let _ = ctx.events_tx.try_send(P2pEvent::Frame(RawVideoPacket {
            channel: st.channel,
            codec,
            data: payload,
        }));
    }
    0
}

pub struct P2pClient {
    sdk: &'static P2pSdk,
    client_id: usize,
    device_sn: String,
    direct_handle: *mut c_void,
    relay_handle: *mut c_void,
    nat_list: *mut c_void,
    has_nat: bool,
    ctx: Arc<ClientContext>,
}

unsafe impl Send for P2pClient {}

impl P2pClient {
    pub fn new(
        local_uuid: &str,
        device_sn: &str,
        allow_relay: bool,
        decrypt_key: &str,
    ) -> Result<(Self, mpsc::Receiver<P2pEvent>), String> {
        let sdk = P2pSdk::global()?;
        sdk.ensure_initialized(local_uuid)?;

        let (tx, rx) = mpsc::sync_channel(512);
        let client_id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let ctx = Arc::new(ClientContext {
            sdk,
            events_tx: tx,
            allow_relay: AtomicBool::new(allow_relay),
            connected: AtomicBool::new(false),
            relay_seen: AtomicBool::new(false),
            cmd_error: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
            decrypt_key: Mutex::new(decrypt_key.to_string()),
            channels: Mutex::new(HashMap::new()),
        });

        if let Ok(mut reg) = client_registry().lock() {
            reg.insert(client_id, ctx.clone());
        }

        let c_sn = CString::new(device_sn).map_err(|_| "Invalid device SN")?;
        // mode = 1 (STREAM_FROM_CONNECT): direct hole-punch peer mode
        let direct_handle = unsafe {
            (sdk.cli_create)(
                c_sn.as_ptr(),
                on_send_msg,
                on_cmd,
                1,
                client_id as *mut c_void,
            )
        };
        if direct_handle.is_null() {
            if let Ok(mut reg) = client_registry().lock() {
                reg.remove(&client_id);
            }
            return Err(format!("p2p_cli_create failed for {device_sn}."));
        }

        let nat_list = unsafe { (sdk.addr_list_new)() };
        Ok((
            Self {
                sdk,
                client_id,
                device_sn: device_sn.to_string(),
                direct_handle,
                relay_handle: std::ptr::null_mut(),
                nat_list,
                has_nat: false,
                ctx,
            },
            rx,
        ))
    }

    pub fn add_nat_server(&mut self, ip: &str, port: u16) {
        if self.nat_list.is_null() || ip.is_empty() || port == 0 {
            return;
        }
        let Ok(c_ip) = CString::new(ip) else {
            return;
        };
        #[repr(align(16))]
        struct AlignedAddr([u8; 64]);
        let mut addr = AlignedAddr([0u8; 64]);
        unsafe {
            if (self.sdk.addr_from_string)(addr.0.as_mut_ptr() as *mut c_void, c_ip.as_ptr()) == 0 {
                (self.sdk.addr_set_port)(addr.0.as_mut_ptr() as *mut c_void, port);
                if (self.sdk.append_addr)(self.nat_list, addr.0.as_ptr() as *const c_void) == 0 {
                    self.has_nat = true;
                }
            }
        }
    }

    pub fn connect(&mut self, session_id: &str, token: &str) -> Result<(), String> {
        let c_sess = CString::new(session_id).map_err(|_| "Invalid P2P session")?;
        let c_tok = CString::new(token).map_err(|_| "Invalid P2P token")?;
        unsafe {
            if self.has_nat && !self.nat_list.is_null() {
                (self.sdk.cli_set_natserver)(self.nat_list);
            }
            if (self.sdk.cli_connect)(self.direct_handle, c_sess.as_ptr(), c_tok.as_ptr()) != 0 {
                return Err("p2p_cli_connect failed.".into());
            }
        }
        Ok(())
    }

    pub fn incoming_msg(&self, raw: &[u8]) {
        if raw.is_empty() {
            return;
        }
        unsafe {
            (self.sdk.cli_incoming_msg)(
                self.direct_handle,
                raw.as_ptr() as *const c_char,
                raw.len(),
            );
        }
    }

    pub fn open_direct_stream(&self, ch: u16, stream: u8) -> Result<(), String> {
        if !self.ctx.connected.load(Ordering::Relaxed) {
            return Err("Direct P2P peer not connected.".into());
        }
        let key = make_key(ch, stream);
        {
            let mut guard = self.ctx.channels.lock().map_err(|_| "Channel lock")?;
            if guard.contains_key(&key) {
                return Ok(());
            }
            guard.insert(
                key,
                ChannelState {
                    channel: ch,
                    stream,
                    via_relay: false,
                    player_id: -1,
                    sdv_codec: CODEC_H264,
                },
            );
        }
        let rc = unsafe {
            (self.sdk.cli_open_stream)(
                self.direct_handle,
                ch,
                stream as u32,
                std::ptr::null(),
                on_frame,
                on_info,
                self.client_id as *mut c_void,
            )
        };
        if rc != 0 {
            if let Ok(mut guard) = self.ctx.channels.lock() {
                guard.remove(&key);
            }
            return Err(format!("Failed to open direct P2P stream Ch {ch}."));
        }
        Ok(())
    }

    pub fn open_relay_stream(&mut self, ch: u16, stream: u8, url: &str) -> Result<(), String> {
        if !self.ctx.allow_relay.load(Ordering::Relaxed) {
            return Err("Cloud relay blocked by direct-only policy.".into());
        }
        if self.relay_handle.is_null() {
            let c_sn = CString::new(self.device_sn.as_str()).map_err(|_| "Invalid device SN")?;
            let h = unsafe {
                (self.sdk.cli_create)(
                    c_sn.as_ptr(),
                    on_send_msg,
                    on_cmd,
                    0,
                    self.client_id as *mut c_void,
                )
            };
            if h.is_null() {
                return Err("Failed to create P2P relay client.".into());
            }
            self.relay_handle = h;
        }
        let key = make_key(ch, stream);
        {
            let mut guard = self.ctx.channels.lock().map_err(|_| "Channel lock")?;
            if guard.contains_key(&key) {
                return Ok(());
            }
            guard.insert(
                key,
                ChannelState {
                    channel: ch,
                    stream,
                    via_relay: true,
                    player_id: -1,
                    sdv_codec: CODEC_H264,
                },
            );
        }
        self.ctx.relay_seen.store(true, Ordering::Relaxed);
        let c_url = CString::new(url).map_err(|_| "Invalid relay URL")?;
        let rc = unsafe {
            (self.sdk.cli_open_stream)(
                self.relay_handle,
                ch,
                stream as u32,
                c_url.as_ptr(),
                on_frame,
                on_info,
                self.client_id as *mut c_void,
            )
        };
        if rc != 0 {
            if let Ok(mut guard) = self.ctx.channels.lock() {
                guard.remove(&key);
            }
            return Err(format!("Failed to open relay stream Ch {ch}."));
        }
        Ok(())
    }

    pub fn close_stream(&self, ch: u16, stream: u8) {
        let key = make_key(ch, stream);
        let removed = self
            .ctx
            .channels
            .lock()
            .ok()
            .and_then(|mut g| g.remove(&key));
        if let Some(st) = removed {
            let cli = if st.via_relay {
                self.relay_handle
            } else {
                self.direct_handle
            };
            if !cli.is_null() {
                unsafe {
                    (self.sdk.cli_close_stream)(cli, st.channel, st.stream as u32);
                }
            }
            if st.player_id >= 0 {
                if let Some(play) = &self.sdk.play {
                    unsafe {
                        let _ = (play.delete_player)(st.player_id);
                    }
                }
            }
        }
    }
}

impl Drop for P2pClient {
    fn drop(&mut self) {
        self.ctx.stopping.store(true, Ordering::Relaxed);
        let drained: Vec<ChannelState> = self
            .ctx
            .channels
            .lock()
            .map(|mut g| g.drain().map(|(_, v)| v).collect())
            .unwrap_or_default();
        for st in drained {
            let cli = if st.via_relay {
                self.relay_handle
            } else {
                self.direct_handle
            };
            if !cli.is_null() {
                unsafe {
                    (self.sdk.cli_close_stream)(cli, st.channel, st.stream as u32);
                }
            }
            if st.player_id >= 0 {
                if let Some(play) = &self.sdk.play {
                    unsafe {
                        let _ = (play.delete_player)(st.player_id);
                    }
                }
            }
        }
        if !self.nat_list.is_null() {
            unsafe {
                (self.sdk.addr_list_free)(self.nat_list);
            }
            self.nat_list = std::ptr::null_mut();
        }
        if !self.relay_handle.is_null() {
            unsafe {
                (self.sdk.cli_free)(self.relay_handle);
            }
            self.relay_handle = std::ptr::null_mut();
        }
        if !self.direct_handle.is_null() {
            unsafe {
                (self.sdk.cli_free)(self.direct_handle);
            }
            self.direct_handle = std::ptr::null_mut();
        }
        if let Ok(mut reg) = client_registry().lock() {
            reg.remove(&self.client_id);
        }
        if let Ok(mut pr) = play_routes().lock() {
            pr.retain(|_, (c, _)| !Arc::ptr_eq(c, &self.ctx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn abi_raw_frame_notify_info_layout() {
        assert_eq!(size_of::<RawFrameNotifyInfo>(), 24);
        assert_eq!(offset_of!(RawFrameNotifyInfo, cbk_raw_frame_notify), 0);
        assert_eq!(offset_of!(RawFrameNotifyInfo, user_data), 8);
        assert_eq!(offset_of!(RawFrameNotifyInfo, forbid_decode_enable), 16);
    }

    #[test]
    fn parse_sdv_header_and_frame_payload() {
        let mut codec = CODEC_H264;
        // 88-byte SDV header marking HEVC (mode=23)
        let mut hdr = vec![0u8; 88];
        hdr[6..8].copy_from_slice(&23u16.to_le_bytes());
        hdr[8] = 0xff;
        assert!(parse_sdv_direct(&mut codec, &hdr).is_none());
        assert_eq!(codec, CODEC_HEVC);

        // 53-byte SDV header marking MJPEG (mode=41)
        let mut hdr53 = vec![0u8; 53];
        hdr53[6..8].copy_from_slice(&41u16.to_le_bytes());
        hdr53[8] = 0xff;
        assert!(parse_sdv_direct(&mut codec, &hdr53).is_none());
        assert_eq!(codec, CODEC_MJPEG);

        // Extended header flag (0x08) skips 8-byte extension before payload
        let mut pkt = vec![0u8; 32 + 8 + 5];
        pkt[0..4].copy_from_slice(&0x0200_0000u32.to_le_bytes());
        pkt[8] = 1; // P-frame
        pkt[0x14..0x18].copy_from_slice(&5u32.to_le_bytes());
        pkt[0x1e..0x20].copy_from_slice(&0x0008u16.to_le_bytes());
        pkt[32..36].copy_from_slice(&8u32.to_le_bytes());
        pkt[40..45].copy_from_slice(&[0xff, 0xd8, 0xff, 0xe0, 0x00]);

        let (c, payload) = parse_sdv_direct(&mut codec, &pkt).unwrap();
        assert_eq!(c, CODEC_MJPEG);
        assert_eq!(payload, vec![0xff, 0xd8, 0xff, 0xe0, 0x00]);

        // Audio frame (frame_type=5) must be ignored
        pkt[8] = 5;
        assert!(parse_sdv_direct(&mut codec, &pkt).is_none());

        // Truncated packet must be ignored safely
        assert!(parse_sdv_direct(&mut codec, &pkt[..20]).is_none());
    }

    #[test]
    fn detect_codec_from_annexb_identifies_hevc_h264_mjpeg() {
        // Real Tiandy HEVC keyframe prefix: SEI + VPS (0x40 0x01)
        let hevc = [0x00, 0x00, 0x00, 0x01, 0x4e, 0x01, 0xf0, 0x00, 0x00, 0x00, 0x01, 0x40, 0x01, 0x0c, 0x01];
        assert_eq!(detect_codec_from_annexb(&hevc, CODEC_H264), CODEC_HEVC);

        // H.264 SPS (0x67)
        let h264 = [0x00, 0x00, 0x00, 0x01, 0x67, 0x42, 0x00, 0x1e];
        assert_eq!(detect_codec_from_annexb(&h264, CODEC_HEVC), CODEC_H264);

        // MJPEG SOI
        let mjpeg = [0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10];
        assert_eq!(detect_codec_from_annexb(&mjpeg, CODEC_H264), CODEC_MJPEG);

        // Unknown slice keeps fallback
        let slice = [0x00, 0x00, 0x00, 0x01, 0x02, 0x01, 0xd0, 0x00];
        assert_eq!(detect_codec_from_annexb(&slice, CODEC_HEVC), CODEC_HEVC);
    }

    #[test]
    fn native_p2psdk_loads_creates_and_drops_cleanly() {
        if PathBuf::from("../p2plib/libp2pv3client.dylib").is_file()
            || PathBuf::from("p2pv3client.dll").is_file()
        {
            let (mut cli, _rx) = P2pClient::new("test-local-uuid-001", "TESTSN123456", false, "")
                .expect("P2pClient should initialize against real P2P V3 library");
            cli.add_nat_server("1.2.3.4", 3478);
            // Direct stream open before connect must be rejected cleanly
            assert!(cli.open_direct_stream(1, 1).is_err());
            // Relay stream open when allow_relay=false must fail closed
            assert!(cli
                .open_relay_stream(1, 1, "rtmp://relay.example/live/1")
                .is_err());
            drop(cli);
        }
    }
}

