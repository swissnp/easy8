//! Dynamic FFI bindings to Tiandy NetSDK (`NVSSDK.dll` / `sdk.dll` on Windows,
//! `libnvssdk.dylib` on macOS) for direct LAN recorder connections.

use crate::decoder::{CODEC_H264, CODEC_HEVC, CODEC_MJPEG};
use libloading::{Library, Symbol};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_void, CString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};

pub const LOGON_SUCCESS: c_int = 0;
pub const LOGON_ING: c_int = 1;
pub const LOGON_RETRY: c_int = 2;
pub const LOGON_DSMING: c_int = 3;
pub const NETMODE_TCP: c_int = 1;

#[repr(C)]
pub struct RawFrameInfo {
    pub width: u32,
    pub height: u32,
    pub stamp: u32,
    pub frame_type: u32,
    pub encoder: u32,
    pub frame_rate: u32,
    pub abs_stamp: u32,
    pub bits_per_sample: u8,
    pub samples_per_sec: u32,
}

pub type RawFrameNotify = unsafe extern "system" fn(
    id: c_uint,
    data: *mut c_uchar,
    len: c_int,
    info: *mut RawFrameInfo,
    user: *mut c_void,
);

pub type MainNotifyV4 =
    unsafe extern "system" fn(logon_id: c_int, wparam: c_long, lparam: *mut c_void, user: *mut c_void);

#[repr(C)]
pub struct ClientInfo {
    pub server_id: c_int,
    pub channel_no: c_int,
    pub net_file: [c_char; 255],
    pub remote_ip: [c_char; 16],
    pub net_mode: c_int,
    pub timeout: c_int,
    pub ttl: c_int,
    pub buffer_count: c_int,
    pub delay_num: c_int,
    pub delay_time: c_int,
    pub stream_no: c_int,
    pub flag: c_int,
    pub position: c_int,
    pub speed: c_int,
}

#[repr(C)]
pub struct NetClientPara {
    pub size: c_int,
    pub clt_info: ClientInfo,
    pub crypt_type: c_int,
    pub crypt_key: [c_char; 32],
    pub cbk_data_arrive: *const c_void,
    pub pv_user_data: *mut c_void,
    pub pic_type: c_int,
    pub cbk_full_frm: *const c_void,
    pub pv_cbk_full_frm_usr_data: *mut c_void,
    pub cbk_raw_frm: Option<RawFrameNotify>,
    pub pv_cbk_raw_frm_usr_data: *mut c_void,
    pub is_forbid_decode: c_int,
    pub pv_wnd: *mut c_void,
    pub video_render_flag: c_int,
    pub bitrate_flag: c_int,
}

#[derive(Debug, Clone)]
pub struct RawVideoPacket {
    pub channel: u16,
    pub codec: u32,
    pub data: Vec<u8>,
}

struct StreamRoute {
    channel: u16,
    tx: mpsc::SyncSender<RawVideoPacket>,
}

static ROUTES: OnceLock<Mutex<HashMap<usize, StreamRoute>>> = OnceLock::new();
static NEXT_TOKEN: AtomicUsize = AtomicUsize::new(1);

fn routes() -> &'static Mutex<HashMap<usize, StreamRoute>> {
    ROUTES.get_or_init(|| Mutex::new(HashMap::new()))
}

unsafe extern "system" fn noop_main_notify(
    _logon_id: c_int,
    _wparam: c_long,
    _lparam: *mut c_void,
    _user: *mut c_void,
) {
}

unsafe extern "system" fn on_raw_frame(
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
    let token = user as usize;
    let slice = std::slice::from_raw_parts(data, len as usize);
    if let Ok(guard) = routes().lock() {
        if let Some(route) = guard.get(&token) {
            let _ = route.tx.try_send(RawVideoPacket {
                channel: route.channel,
                codec: enc,
                data: slice.to_vec(),
            });
        }
    }
}

type FnStartupV4 = unsafe extern "system" fn(c_int, c_int, c_int) -> c_int;
type FnSetNotifyV4 = unsafe extern "system" fn(
    Option<MainNotifyV4>,
    *const c_void,
    *const c_void,
    *const c_void,
    *const c_void,
) -> c_int;
type FnLogon = unsafe extern "system" fn(
    *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    c_int,
) -> c_int;
type FnGetLogonStatus = unsafe extern "system" fn(c_int) -> c_int;
type FnGetChannelNum = unsafe extern "system" fn(c_int, *mut c_int) -> c_int;
type FnStartRecvV5 = unsafe extern "system" fn(*mut c_uint, *mut NetClientPara, c_int) -> c_int;
type FnStartCaptureData = unsafe extern "system" fn(c_uint) -> c_int;
type FnStopRecv = unsafe extern "system" fn(c_uint) -> c_int;
type FnLogoff = unsafe extern "system" fn(c_int) -> c_int;

pub struct NetSdk {
    _lib: Library,
    logon: FnLogon,
    get_logon_status: FnGetLogonStatus,
    get_channel_num: Option<FnGetChannelNum>,
    start_recv_v5: FnStartRecvV5,
    start_capture_data: FnStartCaptureData,
    stop_recv: FnStopRecv,
    logoff: FnLogoff,
}

unsafe impl Send for NetSdk {}
unsafe impl Sync for NetSdk {}

static GLOBAL_SDK: OnceLock<Result<NetSdk, String>> = OnceLock::new();

fn candidate_library_paths() -> Vec<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["NVSSDK.dll", "sdk.dll"]
    } else if cfg!(target_os = "macos") {
        &["libnvssdk.dylib"]
    } else {
        &["libnvssdk.so"]
    };

    let mut out = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for n in names {
                out.push(dir.join(n));
            }
            if let Some(parent) = dir.parent() {
                for n in names {
                    out.push(parent.join(n));
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for n in names {
            out.push(cwd.join(n));
            out.push(cwd.join("..").join(n));
        }
    }
    for n in names {
        out.push(PathBuf::from(n));
    }
    out
}

impl NetSdk {
    pub fn global() -> Result<&'static NetSdk, String> {
        GLOBAL_SDK
            .get_or_init(Self::load_and_init)
            .as_ref()
            .map_err(Clone::clone)
    }

    fn load_and_init() -> Result<Self, String> {
        let mut last_err = String::new();
        let mut loaded = None;
        for path in candidate_library_paths() {
            unsafe {
                match Library::new(&path) {
                    Ok(lib) => {
                        loaded = Some(lib);
                        break;
                    }
                    Err(e) => {
                        last_err = format!("{}: {e}", path.display());
                    }
                }
            }
        }
        let lib = loaded.ok_or_else(|| {
            if cfg!(windows) {
                format!("Could not load Tiandy NVSSDK.dll (place NVSSDK.dll next to channel-one.exe). Last error: {last_err}")
            } else {
                format!("Could not load Tiandy libnvssdk library. Last error: {last_err}")
            }
        })?;

        unsafe {
            let startup: Symbol<FnStartupV4> = lib
                .get(b"NetClient_Startup_V4\0")
                .map_err(|e| format!("Missing NetClient_Startup_V4: {e}"))?;
            let set_notify: Symbol<FnSetNotifyV4> = lib
                .get(b"NetClient_SetNotifyFunction_V4\0")
                .map_err(|e| format!("Missing NetClient_SetNotifyFunction_V4: {e}"))?;
            let logon: FnLogon = *lib
                .get::<FnLogon>(b"NetClient_Logon\0")
                .map_err(|e| format!("Missing NetClient_Logon: {e}"))?;
            let get_logon_status: FnGetLogonStatus = *lib
                .get::<FnGetLogonStatus>(b"NetClient_GetLogonStatus\0")
                .map_err(|e| format!("Missing NetClient_GetLogonStatus: {e}"))?;
            let get_channel_num: Option<FnGetChannelNum> = lib
                .get::<FnGetChannelNum>(b"NetClient_GetChannelNum\0")
                .ok()
                .map(|s| *s);
            let start_recv_v5: FnStartRecvV5 = *lib
                .get::<FnStartRecvV5>(b"NetClient_StartRecv_V5\0")
                .map_err(|e| format!("Missing NetClient_StartRecv_V5: {e}"))?;
            let start_capture_data: FnStartCaptureData = *lib
                .get::<FnStartCaptureData>(b"NetClient_StartCaptureData\0")
                .map_err(|e| format!("Missing NetClient_StartCaptureData: {e}"))?;
            let stop_recv: FnStopRecv = *lib
                .get::<FnStopRecv>(b"NetClient_StopRecv\0")
                .map_err(|e| format!("Missing NetClient_StopRecv: {e}"))?;
            let logoff: FnLogoff = *lib
                .get::<FnLogoff>(b"NetClient_Logoff\0")
                .map_err(|e| format!("Missing NetClient_Logoff: {e}"))?;

            if startup(0, 0, 0) != 0 {
                return Err("NetClient_Startup_V4 failed.".into());
            }
            let _ = set_notify(
                Some(noop_main_notify),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
            );

            Ok(Self {
                _lib: lib,
                logon,
                get_logon_status,
                get_channel_num,
                start_recv_v5,
                start_capture_data,
                stop_recv,
                logoff,
            })
        }
    }

    pub fn logon(&self, host: &str, port: u16, user: &str, pass: &str) -> Result<c_int, String> {
        let empty = CString::new("").unwrap();
        let c_host = CString::new(host).map_err(|_| "Invalid host string")?;
        let c_user = CString::new(user).map_err(|_| "Invalid username")?;
        let c_pass = CString::new(pass).map_err(|_| "Invalid password")?;
        let id = unsafe {
            (self.logon)(
                empty.as_ptr(),
                c_host.as_ptr(),
                c_user.as_ptr(),
                c_pass.as_ptr(),
                empty.as_ptr(),
                port as c_int,
            )
        };
        if id < 0 {
            return Err(format!("LAN recorder logon failed for {host}:{port}."));
        }
        Ok(id)
    }

    pub fn logon_status(&self, logon_id: c_int) -> c_int {
        unsafe { (self.get_logon_status)(logon_id) }
    }

    pub fn channel_count(&self, logon_id: c_int) -> Option<usize> {
        let f = self.get_channel_num?;
        let mut count: c_int = 0;
        let rc = unsafe { f(logon_id, &mut count) };
        if rc == 0 && count > 0 && count <= 256 {
            Some(count as usize)
        } else {
            None
        }
    }

    pub fn open_channel(
        &self,
        logon_id: c_int,
        channel: u16,
        stream: u8,
        tx: mpsc::SyncSender<RawVideoPacket>,
    ) -> Result<(c_uint, usize), String> {
        let token = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut guard) = routes().lock() {
            guard.insert(token, StreamRoute { channel, tx });
        }

        let mut para: NetClientPara = unsafe { std::mem::zeroed() };
        para.size = std::mem::size_of::<NetClientPara>() as c_int;
        para.clt_info.server_id = logon_id;
        para.clt_info.channel_no = (channel.saturating_sub(1)) as c_int;
        para.clt_info.stream_no = stream as c_int;
        para.clt_info.net_mode = NETMODE_TCP;
        para.clt_info.timeout = 10;
        para.cbk_raw_frm = Some(on_raw_frame);
        para.pv_cbk_raw_frm_usr_data = token as *mut c_void;
        para.is_forbid_decode = 1;
        para.video_render_flag = 1;

        let mut recv_id: c_uint = 0;
        let res = unsafe { (self.start_recv_v5)(&mut recv_id, &mut para, para.size) };
        if (res == 0 || res == 1) && unsafe { (self.start_capture_data)(recv_id) } >= 0 {
            Ok((recv_id, token))
        } else {
            if let Ok(mut guard) = routes().lock() {
                guard.remove(&token);
            }
            Err(format!("Failed to start LAN stream for Ch {channel}."))
        }
    }

    pub fn close_channel(&self, recv_id: c_uint, token: usize) {
        if let Ok(mut guard) = routes().lock() {
            guard.remove(&token);
        }
        unsafe {
            (self.stop_recv)(recv_id);
        }
    }

    pub fn logoff(&self, logon_id: c_int) {
        unsafe {
            (self.logoff)(logon_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn abi_struct_sizes_and_offsets_match_tiandy_headers() {
        assert_eq!(size_of::<RawFrameInfo>(), 36);
        assert_eq!(offset_of!(RawFrameInfo, width), 0);
        assert_eq!(offset_of!(RawFrameInfo, encoder), 16);
        assert_eq!(offset_of!(RawFrameInfo, bits_per_sample), 28);
        assert_eq!(offset_of!(RawFrameInfo, samples_per_sec), 32);

        assert_eq!(size_of::<ClientInfo>(), 320);
        assert_eq!(offset_of!(ClientInfo, server_id), 0);
        assert_eq!(offset_of!(ClientInfo, channel_no), 4);
        assert_eq!(offset_of!(ClientInfo, net_file), 8);
        assert_eq!(offset_of!(ClientInfo, remote_ip), 263);
        assert_eq!(offset_of!(ClientInfo, net_mode), 280);
        assert_eq!(offset_of!(ClientInfo, stream_no), 304);
        assert_eq!(offset_of!(ClientInfo, speed), 316);

        assert_eq!(size_of::<NetClientPara>(), 440);
        assert_eq!(offset_of!(NetClientPara, size), 0);
        assert_eq!(offset_of!(NetClientPara, clt_info), 4);
        assert_eq!(offset_of!(NetClientPara, crypt_type), 324);
        assert_eq!(offset_of!(NetClientPara, crypt_key), 328);
        assert_eq!(offset_of!(NetClientPara, cbk_data_arrive), 360);
        assert_eq!(offset_of!(NetClientPara, cbk_raw_frm), 400);
        assert_eq!(offset_of!(NetClientPara, pv_cbk_raw_frm_usr_data), 408);
        assert_eq!(offset_of!(NetClientPara, is_forbid_decode), 416);
        assert_eq!(offset_of!(NetClientPara, pv_wnd), 424);
        assert_eq!(offset_of!(NetClientPara, video_render_flag), 432);
        assert_eq!(offset_of!(NetClientPara, bitrate_flag), 436);
    }

    #[test]
    fn native_netsdk_loads_and_initializes_when_present() {
        if PathBuf::from("../libnvssdk.dylib").is_file() || PathBuf::from("NVSSDK.dll").is_file() {
            let sdk = NetSdk::global().expect("Tiandy NetSDK should load and initialize");
            // Invalid logon id should return non-zero / NOT_LOGON status without crashing
            let st = sdk.logon_status(-1);
            assert_ne!(st, LOGON_SUCCESS);
        }
    }
}

