//! In-process camera decoding, RTSP playback, rotation and snapshots.
use image::{ImageBuffer, ImageFormat, Rgba};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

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
    let img: ImageBuffer<Rgba<u8>, _> = ImageBuffer::from_raw(
        frame.width as u32,
        frame.height as u32,
        frame.rgba.as_slice(),
    )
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

/// PAM gives us both the actual dimensions and an RGBA buffer in display order.
/// Read the payload directly into the texture buffer, including on resolution changes.
fn read_frame(input: &mut impl BufRead) -> Option<DecodedFrame> {
    let mut header = String::new();
    let mut limited = input.take(512);
    let (mut width, mut height, mut depth, mut maxval) = (0usize, 0usize, 0usize, 0usize);
    if limited.read_line(&mut header).ok()? == 0 || header.trim() != "P7" {
        return None;
    }
    loop {
        header.clear();
        if limited.read_line(&mut header).ok()? == 0 || !header.ends_with('\n') {
            return None;
        }
        let mut fields = header.split_ascii_whitespace();
        match fields.next()? {
            "WIDTH" => width = fields.next()?.parse().ok()?,
            "HEIGHT" => height = fields.next()?.parse().ok()?,
            "DEPTH" => depth = fields.next()?.parse().ok()?,
            "MAXVAL" => maxval = fields.next()?.parse().ok()?,
            "ENDHDR" => break,
            _ => {}
        }
    }
    if !(1..=8192).contains(&width)
        || !(1..=8192).contains(&height)
        || width * height > 4096 * 4096
        || depth != 4
        || maxval != 255
    {
        return None;
    }
    let mut rgba = vec![0; width * height * 4];
    input.read_exact(&mut rgba).ok()?;
    Some(DecodedFrame {
        width,
        height,
        rgba,
    })
}

fn video_command() -> Result<Command, String> {
    let Some(ffmpeg) = find_ffmpeg() else {
        return Err(
            "FFmpeg missing. Extract the complete Channel One package, including FFmpeg.".into(),
        );
    };
    let mut cmd = Command::new(ffmpeg);
    configure_hidden_command(&mut cmd);
    // Do not let each grid tile start a full CPU-sized decoder and filter pool.
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-filter_threads",
        "1",
        "-threads:v",
        "2",
        "-flags",
        "low_delay",
    ]);
    Ok(cmd)
}

fn start_video(mut cmd: Command) -> Result<Child, String> {
    cmd.args([
        "-map",
        "0:v:0",
        "-fps_mode",
        "passthrough",
        "-threads:v",
        "1",
        "-f",
        "image2pipe",
        "-c:v",
        "pam",
        "-pix_fmt",
        "rgba",
        "-flush_packets",
        "1",
        "pipe:1",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|e| format!("Failed to start FFmpeg: {e}"))
}

/// Locate `ffmpeg` / `ffmpeg.exe`: next to executable first, then common paths / PATH.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(windows)]
            {
                let bundled = dir.join("libav").join(exe_name);
                if bundled.is_file() {
                    return Some(bundled);
                }
            }
            let local = dir.join(exe_name);
            if local.is_file() {
                return Some(local);
            }
            #[cfg(target_os = "macos")]
            if dir.ends_with("Contents/MacOS") {
                let resource = dir.parent()?.join("Resources/ffmpeg");
                if resource.is_file() {
                    return Some(resource);
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        for candidate in [
            "/opt/homebrew/bin/ffmpeg",
            "/usr/local/bin/ffmpeg",
            "/usr/bin/ffmpeg",
        ] {
            let p = PathBuf::from(candidate);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var).filter(|p| p.is_absolute()) {
            let p = dir.join(exe_name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

pub(crate) fn configure_hidden_command(cmd: &mut Command) {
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

#[path = "video.rs"]
mod video;

/// Load the bridge in parallel with UI startup and account restoration.
/// Missing libraries are reported through the normal per-stream error path.
pub fn preload_video() {
    let _ = thread::Builder::new()
        .name("video-startup".into())
        .spawn(|| {
            let _ = video::Codec::new(false);
        });
}

/// A bounded, independent decoder per camera. The SDK supplies complete
/// Annex-B access units, while byte-stream inputs can use the parser.
pub struct StreamDecoder {
    kind: u32,
    packets: Option<mpsc::SyncSender<(Vec<u8>, bool)>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    on_frame: Arc<dyn Fn(DecodedFrame) + Send + Sync>,
}

impl StreamDecoder {
    pub fn new(on_frame: Arc<dyn Fn(DecodedFrame) + Send + Sync>) -> Self {
        Self {
            kind: 0,
            packets: None,
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
            on_frame,
        }
    }

    pub fn push_packet(&mut self, kind: u32, data: &[u8]) -> Result<(), String> {
        self.enqueue(kind, data, false)
    }

    fn enqueue(&mut self, kind: u32, data: &[u8], fragmented: bool) -> Result<(), String> {
        if data.len() > 16 * 1024 * 1024 {
            return Err("Video packet exceeds 16 MiB.".into());
        }
        if kind == CODEC_MJPEG {
            if self.worker.is_some() {
                self.stop_worker();
            }
            if let Ok(frame) = decode_mjpeg(data) {
                (self.on_frame)(frame);
            }
            return Ok(());
        }
        if !matches!(kind, CODEC_H264 | CODEC_HEVC) || data.is_empty() {
            return Ok(());
        }
        if self.kind != kind || self.worker.as_ref().is_none_or(|w| w.is_finished()) {
            self.start_worker(kind)?;
        }
        match self
            .packets
            .as_ref()
            .unwrap()
            .try_send((data.to_owned(), fragmented))
        {
            // Skip overload on this feed only. A later keyframe resynchronizes it.
            Ok(()) | Err(mpsc::TrySendError::Full(_)) => Ok(()),
            Err(_) => Err("Camera decoder stopped.".into()),
        }
    }

    fn start_worker(&mut self, kind: u32) -> Result<(), String> {
        self.stop_worker();
        let mut codec = video::Codec::new(kind == CODEC_HEVC)?;
        let (tx, rx) = mpsc::sync_channel::<(Vec<u8>, bool)>(12);
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let cb = self.on_frame.clone();
        let worker = thread::Builder::new()
            .name("camera-decode".into())
            .spawn(move || {
                for (packet, fragmented) in rx {
                    if cancelled.load(Ordering::Acquire) {
                        break;
                    }
                    if codec
                        .decode(&packet, fragmented, |frame| {
                            if !cancelled.load(Ordering::Acquire) {
                                cb(frame);
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|e| format!("Could not start decoder. {e}"))?;
        self.kind = kind;
        self.packets = Some(tx);
        self.stop = stop;
        self.worker = Some(worker);
        Ok(())
    }

    pub fn stop_worker(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.packets.take();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        self.kind = 0;
    }
}

impl Drop for StreamDecoder {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

/// Stream an RTSP or HTTP media URL via FFmpeg.
pub fn run_rtsp_ffmpeg(
    url: &str,
    stop: &Arc<AtomicBool>,
    on_frame: &dyn Fn(DecodedFrame),
) -> Result<(), String> {
    if stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let mut cmd = video_command()?;
    if url.trim().to_ascii_lowercase().starts_with("rtsp") {
        // Bound probing without nobuffer, which can discard the first keyframe.
        cmd.args([
            "-rtsp_transport",
            "tcp",
            "-timeout",
            "8000000",
            "-analyzeduration",
            "250000",
            "-probesize",
            "131072",
        ]);
    }
    cmd.args(["-i", url]).stdin(Stdio::null());
    read_rtsp_child(start_video(cmd)?, stop, on_frame)
}

fn read_rtsp_child(
    mut child: Child,
    stop: &AtomicBool,
    on_frame: &dyn Fn(DecodedFrame),
) -> Result<(), String> {
    let mut out = BufReader::new(child.stdout.take().expect("piped stdout"));
    // A camera can go silent indefinitely. Keep the blocking pipe read off the
    // session thread so Stop can always kill and reap the child.
    let (tx, rx) = mpsc::sync_channel(1);
    let reader = thread::spawn(move || {
        while let Some(frame) = read_frame(&mut out) {
            if tx.send(frame).is_err() {
                break;
            }
        }
    });
    let mut got_any = false;
    while !stop.load(Ordering::Acquire) {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(frame) => {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                got_any = true;
                on_frame(frame);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(rx);
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    if !stop.load(Ordering::Acquire) && !got_any {
        return Err("RTSP stream closed without delivering video frames.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::Mp4Recorder;
    use std::io::Write;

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
    fn read_rgba_frames_with_resolution_change() {
        let mut bytes = Vec::new();
        for width in [2, 3] {
            write!(
                bytes,
                "P7\nWIDTH {width}\nHEIGHT 1\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
            )
            .unwrap();
            bytes.extend_from_slice(&[1, 2, 3, 255].repeat(width));
        }
        let mut input = BufReader::with_capacity(3, bytes.as_slice());
        for width in [2, 3] {
            let f = read_frame(&mut input).unwrap();
            assert_eq!((f.width, f.height), (width, 1));
            assert_eq!(f.rgba, [1, 2, 3, 255].repeat(width));
        }
        assert!(read_frame(&mut input).is_none());
    }

    #[test]
    fn reject_truncated_or_invalid_frames() {
        for (w, h, depth) in [(1, 1, 4), (8192, 8192, 4), (0, 1, 4), (1, 1, 3)] {
            let header =
                format!("P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH {depth}\nMAXVAL 255\nENDHDR\nabc");
            assert!(read_frame(&mut header.as_bytes()).is_none());
        }
        assert!(read_frame(&mut format!("P7\n{}", "a".repeat(1024)).as_bytes()).is_none());
    }

    #[test]
    fn stop_silent_rtsp_child() {
        let mut cmd = video_command().unwrap();
        cmd.args(["-f", "h264", "-i", "pipe:0"])
            .stdin(Stdio::piped());
        let child = start_video(cmd).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let worker = thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            signal.store(true, Ordering::Release);
        });
        let start = std::time::Instant::now();
        read_rtsp_child(child, &stop, &|_| panic!("unexpected frame")).unwrap();
        worker.join().unwrap();
        assert!(start.elapsed() < Duration::from_secs(2));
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
            // Exercise the Annex-B parser with arbitrarily fragmented input.
            for chunk in output.stdout.chunks(4096) {
                dec.enqueue(codec_id, chunk, true).unwrap();
            }
            // Let the worker drain its queue.
            dec.packets.take();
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
        let (saved_path, written) = rec
            .close()
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .unwrap();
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
        assert!(
            count.load(Ordering::Relaxed) >= 5,
            "expected decoded MP4 frames"
        );
        let _ = std::fs::remove_file(&mp4_path);
    }

    #[test]
    fn complete_sdk_packets_release_first_picture_and_handle_resolution_changes() {
        let (tx, rx) = mpsc::channel();
        let mut stream = StreamDecoder::new(Arc::new(move |frame| {
            let _ = tx.send(frame);
        }));
        for (w, h) in [(160, 120), (320, 180), (160, 120)] {
            let input = Command::new(find_ffmpeg().unwrap())
                .args([
                    "-loglevel",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("color=red:s={w}x{h}"),
                    "-frames:v",
                    "1",
                    "-c:v",
                    "libx264",
                    "-tune",
                    "zerolatency",
                    "-f",
                    "h264",
                    "pipe:1",
                ])
                .output()
                .unwrap();
            assert!(input.status.success());
            stream.push_packet(CODEC_H264, &input.stdout).unwrap();
            let frame = rx.recv_timeout(Duration::from_secs(3)).unwrap();
            assert_eq!((frame.width, frame.height), (w, h));
            assert_eq!(frame.rgba.len(), w * h * 4);
            assert!(frame
                .rgba
                .chunks_exact(4)
                .all(|p| p[0] > 240 && p[1] < 16 && p[2] < 16 && p[3] == 255));
        }
        stream.stop_worker();
        assert!(stream.worker.is_none());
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

        // 1. Feed H.264 without closing the input -> must emit frames live before EOF!
        for chunk in h264.stdout.chunks(2048) {
            dec.enqueue(CODEC_H264, chunk, true).unwrap();
        }
        let h264_frame = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("live H.264 StreamDecoder must emit frames before EOF");
        assert_eq!((h264_frame.width, h264_frame.height), (128, 96));

        // Switch SAME decoder mid-stream to HEVC (wait for 160x120 frame, skipping any
        // residual 128x96 H.264 frame already queued before start_worker stopped the worker)
        for chunk in hevc.stdout.chunks(2048) {
            dec.enqueue(CODEC_HEVC, chunk, true).unwrap();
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
        assert!(
            dec.worker.is_none(),
            "HEVC decoder should be stopped on MJPEG switch"
        );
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
        let (saved, written) = rec
            .close()
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .unwrap();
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
