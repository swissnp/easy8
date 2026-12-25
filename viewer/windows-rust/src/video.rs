//! One process-wide FFmpeg bridge. Each worker owns its own codec and scaler.
use super::DecodedFrame;
use libloading::Library;
use std::{ffi::c_void, sync::OnceLock};

struct Api {
    _lib: Library,
    open: unsafe extern "C" fn(i32) -> *mut c_void,
    free: unsafe extern "C" fn(*mut c_void),
    send: unsafe extern "C" fn(*mut c_void, *const u8, i32, i32) -> i32,
    receive: unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32) -> i32,
    rgba: unsafe extern "C" fn(*mut c_void, *mut u8, usize) -> i32,
}

impl Api {
    unsafe fn load() -> Result<Self, String> {
        #[cfg(windows)]
        let lib: Library = {
            let path = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name("libav")
                .join("channel-video.dll");
            // Search the bridge folder and System32 only. The separate Easy7
            // helper uses an older FFmpeg ABI in its own process.
            libloading::os::windows::Library::load_with_flags(path, 0x100 | 0x800)
                .map_err(|e| format!("Cannot load the bundled libav folder. {e}"))?
                .into()
        };
        #[cfg(not(windows))]
        let lib = Library::new(env!("CHANNEL_VIDEO_LIB")).map_err(|e| e.to_string())?;
        unsafe fn symbol<T: Copy>(lib: &Library, name: &[u8]) -> Result<T, String> {
            lib.get::<T>(name).map(|s| *s).map_err(|e| e.to_string())
        }
        Ok(Self {
            open: symbol(&lib, b"video_open")?,
            free: symbol(&lib, b"video_free")?,
            send: symbol(&lib, b"video_send")?,
            receive: symbol(&lib, b"video_receive")?,
            rgba: symbol(&lib, b"video_rgba")?,
            _lib: lib,
        })
    }
}

pub(super) struct Codec {
    api: &'static Api,
    ctx: *mut c_void,
}

// Ownership moves once from the session to its worker. Calls are exclusive.
unsafe impl Send for Codec {}

impl Codec {
    pub fn new(hevc: bool) -> Result<Self, String> {
        static API: OnceLock<Result<Api, String>> = OnceLock::new();
        let api = API
            .get_or_init(|| unsafe { Api::load() })
            .as_ref()
            .map_err(Clone::clone)?;
        let ctx = unsafe { (api.open)(hevc as i32) };
        if ctx.is_null() {
            return Err("Unable to open video decoder.".into());
        }
        Ok(Self { api, ctx })
    }

    pub fn decode(
        &mut self,
        mut input: &[u8],
        fragmented: bool,
        mut emit: impl FnMut(DecodedFrame),
    ) -> Result<(), ()> {
        let mut stalled = false;
        while !input.is_empty() {
            let used = unsafe {
                (self.api.send)(
                    self.ctx,
                    input.as_ptr(),
                    input.len() as i32,
                    fragmented as i32,
                )
            };
            if used < 0 || used as usize > input.len() || (used == 0 && stalled) {
                return Err(());
            }
            stalled = used == 0;
            input = &input[used as usize..];
            loop {
                let (mut w, mut h) = (0, 0);
                match unsafe { (self.api.receive)(self.ctx, &mut w, &mut h) } {
                    0 => break,
                    1 if (1..=8192).contains(&w)
                        && (1..=8192).contains(&h)
                        && w * h <= 4096 * 4096 =>
                    {
                        ()
                    }
                    _ => return Err(()),
                }
                let len = (w * h * 4) as usize;
                let mut rgba = Vec::with_capacity(len + 64);
                unsafe {
                    // video_rgba succeeds only after writing every row. Extra
                    // padding is available for SIMD but never exposed as pixels.
                    if (self.api.rgba)(self.ctx, rgba.as_mut_ptr(), rgba.capacity()) != 0 {
                        return Err(());
                    }
                    rgba.set_len(len);
                }
                emit(DecodedFrame {
                    width: w as usize,
                    height: h as usize,
                    rgba,
                });
            }
        }
        Ok(())
    }
}

impl Drop for Codec {
    fn drop(&mut self) {
        unsafe { (self.api.free)(self.ctx) }
    }
}
