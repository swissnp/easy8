//! Cross-platform video decoding (pure-Rust MJPEG + FFmpeg pipe for H.264/HEVC/RTSP),
//! 90-degree RGBA rotation, PNG snapshots, and local MP4 recording.

use image::{ImageBuffer, ImageFormat, Rgba};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub const CODEC_H264: u32 = 1;
pub const CODEC_HEVC: u32 = 23;
pub const CODEC_MJPEG: u32 = 41;

#[derive(Debug, Clone)]
pub struct DecodedFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// Rotate an RGBA frame clockwise by 0, 90, 180, or 270 degrees.
pub fn rotate_rgba(frame: &DecodedFrame, angle_deg: u16) -> DecodedFrame {
    let deg = angle_deg % 360;
    if deg == 0 || frame.width == 0 || frame.height == 0 {
        return frame.clone();
    }
    let w = frame.width;
    let h = frame.height;
    let src = &frame.rgba;
    if src.len() < w * h * 4 {
        return frame.clone();
    }
    match deg {
        90 => {
            let mut out = vec![0u8; w * h * 4];
            let new_w = h;
            for y in 0..h {
                for x in 0..w {
                    let si = (y * w + x) * 4;
                    let nx = h - 1 - y;
                    let ny = x;
                    let di = (ny * new_w + nx) * 4;
                    out[di..di + 4].copy_from_slice(&src[si..si + 4]);
                }
            }
            DecodedFrame {
                width: h,
                height: w,
                rgba: out,
            }
        }
        180 => {
            let mut out = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let si = (y * w + x) * 4;
                    let nx = w - 1 - x;
                    let ny = h - 1 - y;
                    let di = (ny * w + nx) * 4;
                    out[di..di + 4].copy_from_slice(&src[si..si + 4]);
                }
            }
            DecodedFrame {
                width: w,
                height: h,
                rgba: out,
            }
        }
        270 => {
            let mut out = vec![0u8; w * h * 4];
            let new_w = h;
            for y in 0..h {
                for x in 0..w {
                    let si = (y * w + x) * 4;
                    let nx = y;
                    let ny = w - 1 - x;
                    let di = (ny * new_w + nx) * 4;
                    out[di..di + 4].copy_from_slice(&src[si..si + 4]);
                }
            }
            DecodedFrame {
                width: h,
                height: w,
                rgba: out,
            }
        }
        _ => frame.clone(),
    }
}

/// Pure-Rust PNG snapshot export.
pub fn save_png_snapshot(frame: &DecodedFrame, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs_create_dir(parent)?;
    }
    let img: ImageBuffer<Rgba<u8>, _> =
        ImageBuffer::from_raw(frame.width as u32, frame.height as u32, frame.rgba.clone())
            .ok_or_else(|| "Invalid RGBA buffer dimensions".to_string())?;
    img.save_with_format(path, ImageFormat::Png)
        .map_err(|e| format!("Failed to save PNG snapshot: {e}"))
}

fn fs_create_dir(dir: &Path) -> Result<(), String> {
    if !dir.as_os_str().is_empty() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Failed to create folder: {e}"))?;
    }
    Ok(())
}

/// Pure-Rust MJPEG single-frame decoder.
pub fn decode_mjpeg(data: &[u8]) -> Result<DecodedFrame, String> {
    let img = image::load_from_memory_with_format(data, ImageFormat::Jpeg)
        .map_err(|e| format!("JPEG decode error: {e}"))?;
    let rgba = img.to_rgba8();
    Ok(DecodedFrame {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        rgba: rgba.into_raw(),
    })
}

/// Parse one uncompressed 24-bit or 32-bit BMP image from a byte buffer.
/// Returns `Ok(Some((frame, consumed_bytes)))` when a full BMP is available,
/// `Ok(None)` when more bytes are needed, or `Err` on corrupted header.
pub fn parse_bmp_frame(buf: &[u8]) -> Result<Option<(DecodedFrame, usize)>, String> {
    if buf.len() < 54 {
        return Ok(None);
    }
    if &buf[0..2] != b"BM" {
        return Err("Invalid BMP signature in decoder stream".into());
    }
    let file_size = u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]) as usize;
    let pixel_offset = u32::from_le_bytes([buf[10], buf[11], buf[12], buf[13]]) as usize;
    let width = i32::from_le_bytes([buf[18], buf[19], buf[20], buf[21]]);
    let height_signed = i32::from_le_bytes([buf[22], buf[23], buf[24], buf[25]]);
    let bpp = u16::from_le_bytes([buf[28], buf[29]]);

    if width <= 0 || width > 8192 || height_signed == 0 || height_signed.unsigned_abs() > 8192 {
        return Err(format!("Unsupported BMP dimensions {width}x{height_signed}"));
    }
    if bpp != 24 && bpp != 32 {
        return Err(format!("Unsupported BMP bit depth: {bpp}"));
    }
    let w = width as usize;
    let h = height_signed.unsigned_abs() as usize;
    let top_down = height_signed < 0;
    let bytes_per_pixel = (bpp / 8) as usize;
    let row_stride = (w * bytes_per_pixel).div_ceil(4) * 4;
    let min_size = pixel_offset + row_stride * h;
    let total = file_size.max(min_size);
    if buf.len() < total {
        return Ok(None);
    }

    let mut rgba = vec![255u8; w * h * 4];
    for row in 0..h {
        let src_row = if top_down { row } else { h - 1 - row };
        let src_off = pixel_offset + src_row * row_stride;
        let dst_off = row * w * 4;
        for x in 0..w {
            let sp = src_off + x * bytes_per_pixel;
            let dp = dst_off + x * 4;
            rgba[dp] = buf[sp + 2]; // R
            rgba[dp + 1] = buf[sp + 1]; // G
            rgba[dp + 2] = buf[sp]; // B
            rgba[dp + 3] = 255;
        }
    }

    Ok(Some((
        DecodedFrame {
            width: w,
            height: h,
            rgba,
        },
        total,
    )))
}

/// Locate `ffmpeg` / `ffmpeg.exe`: next to executable first, then common paths / PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join(exe_name);
            if local.is_file() {
                return Some(local);
            }
        }
    }
    #[cfg(not(windows))]
    {
        for candidate in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
            let p = PathBuf::from(candidate);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        let sep = if cfg!(windows) { ';' } else { ':' };
        for dir in path_var.split(sep) {
            let p = PathBuf::from(dir).join(exe_name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn configure_hidden_command(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

/// Streaming decoder that handles pure-Rust MJPEG directly and spawns an
/// `ffmpeg` `image2pipe -vcodec bmp` worker for H.264 / HEVC Annex-B streams.
pub struct StreamDecoder {
    kind: u32,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stop: Arc<AtomicBool>,
    reader: Option<JoinHandle<()>>,
    on_frame: Arc<dyn Fn(DecodedFrame) + Send + Sync>,
    ffmpeg_missing_reported: bool,
}

impl StreamDecoder {
    pub fn new(on_frame: Arc<dyn Fn(DecodedFrame) + Send + Sync>) -> Self {
        Self {
            kind: 0,
            child: None,
            stdin: None,
            stop: Arc::new(AtomicBool::new(false)),
            reader: None,
            on_frame,
            ffmpeg_missing_reported: false,
        }
    }

    pub fn push_packet(&mut self, kind: u32, data: &[u8]) -> Result<(), String> {
        if kind == CODEC_MJPEG {
            if self.child.is_some() {
                self.stop_worker();
                self.kind = 0;
            }
            if let Ok(frame) = decode_mjpeg(data) {
                (self.on_frame)(frame);
            }
            return Ok(());
        }
        if kind != CODEC_H264 && kind != CODEC_HEVC {
            return Ok(());
        }
        if self.kind != kind || self.stdin.is_none() {
            self.restart_ffmpeg(kind)?;
        }
        if let Some(stdin) = self.stdin.as_mut() {
            if stdin.write_all(data).is_err() {
                // Restart once if ffmpeg exited (e.g., resolution change)
                self.restart_ffmpeg(kind)?;
                if let Some(stdin2) = self.stdin.as_mut() {
                    let _ = stdin2.write_all(data);
                }
            }
        }
        Ok(())
    }

    fn restart_ffmpeg(&mut self, kind: u32) -> Result<(), String> {
        self.stop_worker();
        let Some(ffmpeg) = find_ffmpeg() else {
            if !self.ffmpeg_missing_reported {
                self.ffmpeg_missing_reported = true;
                return Err(
                    "ffmpeg not found. Place ffmpeg.exe next to channel-one.exe (or in PATH) to decode H.264/HEVC."
                        .into(),
                );
            }
            return Ok(());
        };
        let fmt = if kind == CODEC_HEVC { "hevc" } else { "h264" };
        let mut cmd = Command::new(ffmpeg);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-probesize",
            "32",
            "-analyzeduration",
            "0",
            "-flags",
            "low_delay",
            "-f",
            fmt,
            "-i",
            "pipe:0",
            "-f",
            "image2pipe",
            "-vcodec",
            "bmp",
            "-flush_packets",
            "1",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        configure_hidden_command(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start ffmpeg decoder: {e}"))?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_clone = stop.clone();
        let cb = self.on_frame.clone();

        let reader = stdout.map(|mut out| {
            thread::spawn(move || {
                let mut buf: Vec<u8> = Vec::with_capacity(2 * 1024 * 1024);
                let mut tmp = [0u8; 65536];
                while !stop_clone.load(Ordering::Relaxed) {
                    match out.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            buf.extend_from_slice(&tmp[..n]);
                            loop {
                                match parse_bmp_frame(&buf) {
                                    Ok(Some((frame, consumed))) => {
                                        buf.drain(..consumed);
                                        cb(frame);
                                    }
                                    Ok(None) => break,
                                    Err(_) => {
                                        // Re-sync to next "BM" header if needed
                                        if let Some(pos) =
                                            buf.windows(2).skip(1).position(|w| w == b"BM")
                                        {
                                            buf.drain(..pos + 1);
                                        } else {
                                            buf.clear();
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            })
        });

        self.kind = kind;
        self.child = Some(child);
        self.stdin = stdin;
        self.stop = stop;
        self.reader = reader;
        Ok(())
    }

    pub fn stop_worker(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.stdin.take();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(handle) = self.reader.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for StreamDecoder {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

/// Stream an RTSP or HTTP media URL directly via `ffmpeg` -> BMP frames.
pub fn run_rtsp_ffmpeg(
    url: &str,
    stop: &Arc<AtomicBool>,
    on_frame: &dyn Fn(DecodedFrame),
) -> Result<(), String> {
    let ffmpeg = find_ffmpeg().ok_or_else(|| {
        "ffmpeg not found. Place ffmpeg.exe next to channel-one.exe (or in PATH) for RTSP playback."
            .to_string()
    })?;
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error"]);
    if url.trim().to_ascii_lowercase().starts_with("rtsp") {
        cmd.args(["-rtsp_transport", "tcp", "-fflags", "nobuffer"]);
    }
    cmd.args([
        "-flags",
        "low_delay",
        "-i",
        url,
        "-f",
        "image2pipe",
        "-vcodec",
        "bmp",
        "pipe:1",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    configure_hidden_command(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start ffmpeg for RTSP: {e}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "RTSP decoder stdout unavailable".to_string())?;

    let mut buf: Vec<u8> = Vec::with_capacity(2 * 1024 * 1024);
    let mut tmp = [0u8; 65536];
    let mut got_any = false;

    while !stop.load(Ordering::Relaxed) {
        match stdout.read(&mut tmp) {
            Ok(0) => break,
            Err(_) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                loop {
                    match parse_bmp_frame(&buf) {
                        Ok(Some((frame, consumed))) => {
                            buf.drain(..consumed);
                            got_any = true;
                            on_frame(frame);
                        }
                        Ok(None) => break,
                        Err(_) => {
                            if let Some(pos) = buf.windows(2).skip(1).position(|w| w == b"BM") {
                                buf.drain(..pos + 1);
                            } else {
                                buf.clear();
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    if !stop.load(Ordering::Relaxed) && !got_any {
        return Err("RTSP stream closed without delivering video frames.".into());
    }
    Ok(())
}

/// Local MP4 recorder piping decoded RGBA frames into `ffmpeg` (`libx264` ultrafast).
pub struct Mp4Recorder {
    pub path: PathBuf,
    inner: Mutex<RecorderInner>,
}

struct RecorderInner {
    width: usize,
    height: usize,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    closed: bool,
    pub frames_written: u64,
}

impl Mp4Recorder {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            inner: Mutex::new(RecorderInner {
                width: 0,
                height: 0,
                child: None,
                stdin: None,
                closed: false,
                frames_written: 0,
            }),
        }
    }

    pub fn write_frame(&self, frame: &DecodedFrame) -> Result<(), String> {
        let mut guard = self.inner.lock().map_err(|_| "Recorder lock poisoned")?;
        if guard.closed {
            return Ok(());
        }
        let w = frame.width & !1;
        let h = frame.height & !1;
        if w < 16 || h < 16 {
            return Ok(());
        }
        if guard.stdin.is_none() {
            let ffmpeg = find_ffmpeg().ok_or_else(|| {
                "ffmpeg not found. Place ffmpeg.exe next to channel-one.exe to record MP4."
                    .to_string()
            })?;
            if let Some(parent) = self.path.parent() {
                fs_create_dir(parent)?;
            }
            let size = format!("{w}x{h}");
            let mut cmd = Command::new(ffmpeg);
            cmd.args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                &size,
                "-r",
                "20",
                "-i",
                "pipe:0",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-crf",
                "23",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(&self.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
            configure_hidden_command(&mut cmd);

            let mut child = cmd
                .spawn()
                .map_err(|e| format!("Failed to launch ffmpeg MP4 recorder: {e}"))?;
            let stdin = child.stdin.take();
            guard.width = w;
            guard.height = h;
            guard.child = Some(child);
            guard.stdin = stdin;
        }

        if guard.width == frame.width && guard.height == frame.height {
            if let Some(stdin) = guard.stdin.as_mut() {
                let _ = stdin.write_all(&frame.rgba);
                guard.frames_written += 1;
            }
        } else {
            // Crop/pad to initial even dimensions if stream changed resolution
            let mut row_buf = vec![0u8; guard.width * guard.height * 4];
            let copy_w = guard.width.min(frame.width) * 4;
            let copy_h = guard.height.min(frame.height);
            for y in 0..copy_h {
                let src_off = y * frame.width * 4;
                let dst_off = y * guard.width * 4;
                row_buf[dst_off..dst_off + copy_w]
                    .copy_from_slice(&frame.rgba[src_off..src_off + copy_w]);
            }
            if let Some(stdin) = guard.stdin.as_mut() {
                let _ = stdin.write_all(&row_buf);
                guard.frames_written += 1;
            }
        }
        Ok(())
    }

    pub fn close(&self) -> (PathBuf, u64) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.closed = true;
            guard.stdin.take();
            if let Some(mut child) = guard.child.take() {
                let _ = child.wait();
            }
            return (self.path.clone(), guard.frames_written);
        }
        (self.path.clone(), 0)
    }
}

impl Drop for Mp4Recorder {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_90_180_270_roundtrip() {
        // 2x3 image with distinct pixels
        let frame = DecodedFrame {
            width: 2,
            height: 3,
            rgba: vec![
                1, 0, 0, 255, 2, 0, 0, 255, // row 0
                3, 0, 0, 255, 4, 0, 0, 255, // row 1
                5, 0, 0, 255, 6, 0, 0, 255, // row 2
            ],
        };
        let r90 = rotate_rgba(&frame, 90);
        assert_eq!((r90.width, r90.height), (3, 2));
        // Top-left of 90 CW should be old bottom-left (5)
        assert_eq!(r90.rgba[0], 5);

        let r360 = rotate_rgba(&rotate_rgba(&rotate_rgba(&r90, 90), 90), 90);
        assert_eq!(r360.width, frame.width);
        assert_eq!(r360.height, frame.height);
        assert_eq!(r360.rgba, frame.rgba);

        let r180 = rotate_rgba(&frame, 180);
        assert_eq!(rotate_rgba(&r180, 180).rgba, frame.rgba);

        let r270 = rotate_rgba(&frame, 270);
        assert_eq!(rotate_rgba(&r270, 90).rgba, frame.rgba);
    }

    #[test]
    fn parse_24bit_bmp_frame() {
        // Construct a valid 2x2 24-bit bottom-up BMP
        let mut bmp = vec![0u8; 54 + 16]; // row stride for 2*3=6 -> padded to 8; 2 rows = 16
        bmp[0..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&(70u32).to_le_bytes());
        bmp[10..14].copy_from_slice(&(54u32).to_le_bytes());
        bmp[14..18].copy_from_slice(&(40u32).to_le_bytes());
        bmp[18..22].copy_from_slice(&(2i32).to_le_bytes());
        bmp[22..26].copy_from_slice(&(2i32).to_le_bytes());
        bmp[26..28].copy_from_slice(&(1u16).to_le_bytes());
        bmp[28..30].copy_from_slice(&(24u16).to_le_bytes());
        // Bottom row (y=1): blue (B=255,G=0,R=0), green (B=0,G=255,R=0)
        bmp[54..57].copy_from_slice(&[255, 0, 0]);
        bmp[57..60].copy_from_slice(&[0, 255, 0]);
        // Top row (y=0): red (B=0,G=0,R=255), white (255,255,255)
        bmp[62..65].copy_from_slice(&[0, 0, 255]);
        bmp[65..68].copy_from_slice(&[255, 255, 255]);

        let (frame, consumed) = parse_bmp_frame(&bmp).unwrap().unwrap();
        assert_eq!(consumed, 70);
        assert_eq!((frame.width, frame.height), (2, 2));
        // Top-left pixel should be red (255,0,0,255)
        assert_eq!(&frame.rgba[0..4], &[255, 0, 0, 255]);
        // Bottom-left pixel should be blue (0,0,255,255)
        assert_eq!(&frame.rgba[8..12], &[0, 0, 255, 255]);
    }

    #[test]
    fn parse_top_down_32bit_bmp_and_partial_buffers() {
        let mut bmp = vec![0u8; 54 + 8];
        bmp[0..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&(62u32).to_le_bytes());
        bmp[10..14].copy_from_slice(&(54u32).to_le_bytes());
        bmp[14..18].copy_from_slice(&(40u32).to_le_bytes());
        bmp[18..22].copy_from_slice(&(2i32).to_le_bytes());
        bmp[22..26].copy_from_slice(&(-1i32).to_le_bytes()); // top-down height=1
        bmp[26..28].copy_from_slice(&(1u16).to_le_bytes());
        bmp[28..30].copy_from_slice(&(32u16).to_le_bytes());
        bmp[54..58].copy_from_slice(&[10, 20, 30, 0]); // B=10, G=20, R=30
        bmp[58..62].copy_from_slice(&[40, 50, 60, 0]); // B=40, G=50, R=60

        // Partial buffer returns Ok(None)
        assert!(parse_bmp_frame(&bmp[..30]).unwrap().is_none());
        assert!(parse_bmp_frame(&bmp[..60]).unwrap().is_none());

        let (frame, consumed) = parse_bmp_frame(&bmp).unwrap().unwrap();
        assert_eq!(consumed, 62);
        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(&frame.rgba[0..4], &[30, 20, 10, 255]);
        assert_eq!(&frame.rgba[4..8], &[60, 50, 40, 255]);
    }

    #[test]
    fn mjpeg_decode_rotate_and_png_snapshot_roundtrip() {
        use std::io::Cursor;
        // Encode a real 16x8 solid-orange JPEG in memory
        let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(16, 8);
        for p in img.pixels_mut() {
            *p = Rgba([240, 120, 20, 255]);
        }
        let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
        let mut jpeg_bytes = Vec::new();
        rgb.write_to(&mut Cursor::new(&mut jpeg_bytes), ImageFormat::Jpeg)
            .unwrap();

        let decoded = decode_mjpeg(&jpeg_bytes).unwrap();
        assert_eq!((decoded.width, decoded.height), (16, 8));
        assert!(decoded.rgba[0] > 200); // strong red channel

        let rotated = rotate_rgba(&decoded, 90);
        assert_eq!((rotated.width, rotated.height), (8, 16));

        let snap_path = std::env::temp_dir().join("channel_one_test_snap.png");
        save_png_snapshot(&rotated, &snap_path).unwrap();
        let reloaded = image::open(&snap_path).unwrap().to_rgba8();
        assert_eq!((reloaded.width(), reloaded.height()), (8, 16));
        assert!(reloaded.get_pixel(0, 0)[0] > 200);
        let _ = std::fs::remove_file(&snap_path);
    }

    #[test]
    fn ffmpeg_h264_hevc_decode_and_mp4_recorder_end_to_end() {
        let Some(ffmpeg) = find_ffmpeg() else {
            return; // skip if host has no ffmpeg installed
        };
        use std::sync::mpsc;
        use std::time::Duration;

        // 1. Test real H.264 and HEVC Annex-B decoding through StreamDecoder
        for (codec_id, enc_name, out_fmt) in [
            (CODEC_H264, "libx264", "h264"),
            (CODEC_HEVC, "libx265", "hevc"),
        ] {
            let output = Command::new(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc=size=160x120:rate=10:duration=0.6",
                    "-c:v",
                    enc_name,
                    "-pix_fmt",
                    "yuv420p",
                    "-f",
                    out_fmt,
                    "pipe:1",
                ])
                .output()
                .expect("ffmpeg should synthesize Annex-B test stream");
            assert!(output.status.success(), "{enc_name} encode failed");
            assert!(!output.stdout.is_empty());

            let (tx, rx) = mpsc::channel();
            let mut dec = StreamDecoder::new(Arc::new(move |f| {
                let _ = tx.send(f);
            }));
            // Feed in chunks + flush by dropping stdin via stop_worker after wait
            for chunk in output.stdout.chunks(4096) {
                dec.push_packet(codec_id, chunk).unwrap();
            }
            // Drop stdin to flush final frames cleanly while reader drains
            dec.stdin.take();
            let first = rx
                .recv_timeout(Duration::from_secs(5))
                .unwrap_or_else(|_| panic!("expected decoded frame for {enc_name}"));
            assert_eq!((first.width, first.height), (160, 120));
            assert_eq!(first.rgba.len(), 160 * 120 * 4);
            dec.stop_worker();
        }

        // 2. Test Mp4Recorder writes a valid playable MP4 and run_rtsp_ffmpeg decodes it back
        let mp4_path = std::env::temp_dir().join("channel_one_test_rec.mp4");
        let _ = std::fs::remove_file(&mp4_path);
        let rec = Mp4Recorder::new(mp4_path.clone());
        for i in 0..10u8 {
            let frame = DecodedFrame {
                width: 160,
                height: 120,
                rgba: vec![i.wrapping_mul(25), 120, 200, 255].repeat(160 * 120),
            };
            rec.write_frame(&frame).unwrap();
        }
        let (saved_path, written) = rec.close();
        assert_eq!(written, 10);
        assert!(saved_path.is_file());
        assert!(std::fs::metadata(&saved_path).unwrap().len() > 500);

        let stop = Arc::new(AtomicBool::new(false));
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count_c = count.clone();
        run_rtsp_ffmpeg(saved_path.to_str().unwrap(), &stop, &move |f| {
            assert_eq!((f.width, f.height), (160, 120));
            count_c.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
        assert!(count.load(Ordering::Relaxed) >= 5, "expected decoded MP4 frames");
        let _ = std::fs::remove_file(&mp4_path);
    }

    #[test]
    fn live_stream_emits_before_eof_and_switches_codecs() {
        let Some(ffmpeg) = find_ffmpeg() else {
            panic!("ffmpeg must be available on PATH to run live decoder test");
        };
        use std::io::Cursor;
        use std::sync::mpsc;
        use std::time::Duration;

        // Synthesize low-latency H.264 (zerolatency, no B-frames) and HEVC streams
        let h264 = Command::new(&ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=128x96:rate=15:duration=1.0",
                "-c:v",
                "libx264",
                "-tune",
                "zerolatency",
                "-g",
                "5",
                "-pix_fmt",
                "yuv420p",
                "-f",
                "h264",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(h264.status.success() && !h264.stdout.is_empty());

        let hevc = Command::new(&ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=160x120:rate=15:duration=1.0",
                "-c:v",
                "libx265",
                "-x265-params",
                "bframes=0:keyint=5:log-level=error",
                "-pix_fmt",
                "yuv420p",
                "-f",
                "hevc",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(hevc.status.success() && !hevc.stdout.is_empty());

        let (tx, rx) = mpsc::channel();
        let mut dec = StreamDecoder::new(Arc::new(move |f| {
            let _ = tx.send(f);
        }));

        // 1. Feed H.264 WITHOUT closing stdin -> must emit frames live before EOF!
        for chunk in h264.stdout.chunks(2048) {
            dec.push_packet(CODEC_H264, chunk).unwrap();
        }
        let h264_frame = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("live H.264 StreamDecoder must emit frames before stdin EOF");
        assert_eq!((h264_frame.width, h264_frame.height), (128, 96));

        // Switch SAME decoder mid-stream to HEVC (wait for 160x120 frame, skipping any
        // residual 128x96 H.264 frame already queued before restart_ffmpeg stopped the worker)
        for chunk in hevc.stdout.chunks(2048) {
            dec.push_packet(CODEC_HEVC, chunk).unwrap();
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut got_hevc = false;
        while std::time::Instant::now() < deadline {
            if let Ok(f) = rx.recv_timeout(Duration::from_millis(200)) {
                if (f.width, f.height) == (160, 120) {
                    got_hevc = true;
                    break;
                }
            }
        }
        assert!(
            got_hevc,
            "live HEVC StreamDecoder must emit 160x120 frames after mid-stream codec switch"
        );

        // 2. Switch to MJPEG on the same StreamDecoder (must stop HEVC worker and emit 32x24)
        let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(32, 24);
        for p in img.pixels_mut() {
            *p = Rgba([10, 220, 40, 255]);
        }
        let mut jpeg = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .to_rgb8()
            .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
            .unwrap();
        dec.push_packet(CODEC_MJPEG, &jpeg).unwrap();
        assert!(dec.child.is_none(), "HEVC ffmpeg worker should be stopped on MJPEG switch");
        let mut got_mjpeg = false;
        while let Ok(f) = rx.try_recv() {
            if (f.width, f.height) == (32, 24) {
                got_mjpeg = true;
            }
        }
        assert!(got_mjpeg, "expected decoded 32x24 MJPEG frame");
        dec.stop_worker();
    }

    #[test]
    fn mp4_recorder_handles_mid_recording_resolution_change() {
        let Some(_) = find_ffmpeg() else {
            panic!("ffmpeg must be available on PATH");
        };
        let mp4_path = std::env::temp_dir().join("channel_one_test_reschange.mp4");
        let _ = std::fs::remove_file(&mp4_path);
        let rec = Mp4Recorder::new(mp4_path.clone());
        // Initial frames at 160x120
        for _ in 0..4 {
            rec.write_frame(&DecodedFrame {
                width: 160,
                height: 120,
                rgba: vec![200, 50, 50, 255].repeat(160 * 120),
            })
            .unwrap();
        }
        // Sudden switch to larger 240x180 (must crop cleanly without panic)
        for _ in 0..4 {
            rec.write_frame(&DecodedFrame {
                width: 240,
                height: 180,
                rgba: vec![50, 200, 50, 255].repeat(240 * 180),
            })
            .unwrap();
        }
        // Sudden switch to smaller 80x60 (must pad cleanly without panic)
        for _ in 0..4 {
            rec.write_frame(&DecodedFrame {
                width: 80,
                height: 60,
                rgba: vec![50, 50, 200, 255].repeat(80 * 60),
            })
            .unwrap();
        }
        let (saved, written) = rec.close();
        assert_eq!(written, 12);
        assert!(saved.is_file());

        let stop = Arc::new(AtomicBool::new(false));
        let frames = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fc = frames.clone();
        run_rtsp_ffmpeg(saved.to_str().unwrap(), &stop, &move |f| {
            assert_eq!((f.width, f.height), (160, 120));
            fc.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
        assert!(frames.load(Ordering::Relaxed) >= 8);
        let _ = std::fs::remove_file(&mp4_path);
    }
}
