//! Bounded, asynchronous recording. FFmpeg gets the decoder's timestamps, so
//! stalls and variable-rate cameras keep their original playback timing.

use crate::decoder::{configure_hidden_command, find_ffmpeg, rotate_rgba, DecodedFrame};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub type RecordingResult = Result<(PathBuf, u64), String>;
type Sample = (Instant, Arc<DecodedFrame>, u16);
const QUEUE_BYTES: usize = 96 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Default)]
struct State {
    queued_bytes: usize,
    writing: Option<Instant>,
    stopped: Option<Instant>,
    error: Option<String>,
    overloaded: bool,
}

pub struct Mp4Recorder {
    pub path: PathBuf,
    input: mpsc::SyncSender<Sample>,
    result: mpsc::Receiver<RecordingResult>,
    state: Arc<Mutex<State>>,
}

impl Mp4Recorder {
    pub fn new(path: PathBuf) -> Self {
        let (input, frames) = mpsc::sync_channel(96);
        let (done, result) = mpsc::channel();
        let state = Arc::new(Mutex::new(State::default()));
        let shared = state.clone();
        let dest = path.clone();
        let completion = done.clone();
        if let Err(e) = thread::Builder::new().name("mp4".into()).spawn(move || {
            let _ = completion.send(record(dest, frames, shared));
        }) {
            let _ = done.send(Err(format!("Failed to start recorder: {e}")));
        }
        Self {
            path,
            input,
            result,
            state,
        }
    }

    #[cfg(test)]
    pub fn write_frame(&self, frame: &DecodedFrame) -> Result<(), String> {
        self.write_frame_at(frame, Instant::now())
    }

    #[cfg(test)]
    pub fn write_frame_at(&self, frame: &DecodedFrame, decoded: Instant) -> Result<(), String> {
        self.write_shared_at(Arc::new(frame.clone()), decoded)
    }

    #[cfg(test)]
    pub fn write_shared_at(
        &self,
        frame: Arc<DecodedFrame>,
        decoded: Instant,
    ) -> Result<(), String> {
        self.enqueue(frame, decoded, 0)
    }

    pub fn enqueue(
        &self,
        frame: Arc<DecodedFrame>,
        decoded: Instant,
        rotation: u16,
    ) -> Result<(), String> {
        let len = frame.rgba.len();
        let mut state = self.state.lock().unwrap();
        if state.overloaded {
            return Err("Recording encoder fell behind".into());
        }
        if let Some(error) = &state.error {
            return Err(error.clone());
        }
        if frame.width < 2
            || frame.height < 2
            || frame
                .width
                .checked_mul(frame.height)
                .and_then(|n| n.checked_mul(4))
                != Some(len)
        {
            return Err(state
                .error
                .insert("Invalid RGBA recording frame".into())
                .clone());
        }
        if len > QUEUE_BYTES - state.queued_bytes {
            state.overloaded = true;
            return Err("Recording exceeded its frame memory limit".into());
        }
        state.queued_bytes += len;
        drop(state);
        self.input
            .try_send((decoded, frame, rotation))
            .map_err(|e| {
                let mut state = self.state.lock().unwrap();
                state.queued_bytes -= len;
                match e {
                    mpsc::TrySendError::Full(_) => {
                        state.overloaded = true;
                        "Recording encoder fell behind".into()
                    }
                    mpsc::TrySendError::Disconnected(_) => state
                        .error
                        .insert("Recording encoder stopped".into())
                        .clone(),
                }
            })
    }

    pub fn try_result(&self) -> Option<RecordingResult> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Recording worker stopped".into())),
        }
    }

    /// Close input immediately. Finalization and validation happen on the worker.
    pub fn close(self) -> mpsc::Receiver<RecordingResult> {
        self.state.lock().unwrap().stopped = Some(Instant::now());
        drop(self.input);
        self.result
    }
}

fn record(
    path: PathBuf,
    frames: mpsc::Receiver<Sample>,
    state: Arc<Mutex<State>>,
) -> RecordingResult {
    let ffmpeg = find_ffmpeg().ok_or("FFmpeg is required for MP4 recording")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create recording folder: {e}"))?;
    }
    if path.try_exists().map_err(|e| e.to_string())? {
        return Err(format!(
            "Recording destination already exists: {}",
            path.display()
        ));
    }
    let temp = path.with_file_name(format!(".channel-one-{:016x}.mp4", rand::random::<u64>()));
    let probe = ffmpeg.with_file_name(if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    });
    if !probe.is_file() {
        return Err(
            "FFprobe is required to verify recordings. Extract the complete package.".into(),
        );
    }
    let mut cmd = Command::new(ffmpeg);
    configure_hidden_command(&mut cmd);
    cmd.args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-n",
        "-xerror",
        "-filter_threads",
        "1",
        "-probesize",
        "32",
        "-analyzeduration",
        "0",
        "-f",
        "matroska",
        "-i",
        "pipe:0",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-threads",
        "2",
        "-crf",
        "23",
        "-enc_time_base",
        "1/1000",
        "-fps_mode",
        "passthrough",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        "-abort_on",
        "empty_output",
        "-f",
        "mp4",
    ])
    .arg(&temp);
    let result = encode(cmd, frames, state.clone(), TIMEOUT).and_then(|count| {
        validate_clip(&probe, &temp, count)?;
        // Two tiles can finish at the same destination. Reserve it atomically
        // after validation so neither can replace the other's completed video.
        fs::File::create_new(&path).map_err(|e| format!("Failed to reserve MP4 filename: {e}"))?;
        if let Err(e) = fs::rename(&temp, &path) {
            let _ = fs::remove_file(&path);
            return Err(format!("Failed to save MP4: {e}"));
        }
        if state.lock().unwrap().overloaded {
            return Err(format!("The encoder fell behind. Recording stopped early. The first {count} frames are playable at {}",path.display()));
        }
        Ok((path, count))
    });
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

// Read the video track's sample count and actually decode the first picture.
// Limiting the read keeps verification independent of the clip's duration.
fn validate_clip(probe: &Path, file: &Path, count: u64) -> Result<(), String> {
    let mut cmd = Command::new(probe);
    configure_hidden_command(&mut cmd);
    let mut child = cmd
        .args([
            "-v",
            "error",
            "-threads",
            "1",
            "-select_streams",
            "v:0",
            "-read_intervals",
            "%+#1",
            "-show_entries",
            "stream=nb_frames:frame=width",
            "-of",
            "json",
        ])
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start MP4 verification. {e}"))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err("FFprobe could not read the completed MP4.".into()),
            Ok(None) if started.elapsed() < Duration::from_secs(4) => {
                thread::sleep(Duration::from_millis(10))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("MP4 verification did not complete.".into());
            }
        }
    }
    let data: serde_json::Value = serde_json::from_reader(child.stdout.take().unwrap().take(4096))
        .map_err(|_| "Invalid MP4 verification result")?;
    let actual = data["streams"][0]["nb_frames"]
        .as_str()
        .and_then(|n| n.parse::<u64>().ok());
    if actual != Some(count) || count == 0 || data["frames"][0]["width"].as_u64().unwrap_or(0) == 0
    {
        return Err("The completed video was unreadable or missing frames.".into());
    }
    Ok(())
}

// Keep the Child handle outside the pipe writer. A full, blocked OS pipe cannot
// react to channel closure, but killing its reader unblocks write_all.
fn encode(
    mut cmd: Command,
    frames: mpsc::Receiver<Sample>,
    state: Arc<Mutex<State>>,
    limit: Duration,
) -> Result<u64, String> {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to launch recording encoder: {e}"))?;
    let pipe = child.stdin.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let shared = state.clone();
    let writer = thread::Builder::new()
        .name("mp4-pipe".into())
        .spawn(move || {
            let mut pipe = pipe;
            let _ = tx.send(
                write_stream(&mut pipe, frames, &shared)
                    .map_err(|e| format!("Recording failed: {e}")),
            );
        });
    let result = match writer {
        Ok(_) => supervise(&mut child, rx, state, limit),
        Err(e) => Err(format!("Failed to start recording pipe: {e}")),
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn supervise(
    child: &mut Child,
    rx: mpsc::Receiver<Result<u64, String>>,
    state: Arc<Mutex<State>>,
    limit: Duration,
) -> Result<u64, String> {
    let mut written = None;
    loop {
        if written.is_none() {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(result) => written = Some((result?, Instant::now())),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("Recording pipe stopped".into())
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        } else {
            thread::sleep(Duration::from_millis(10));
        }
        let guard = state.lock().unwrap();
        if let Some(error) = &guard.error {
            return Err(error.clone());
        }
        if guard
            .stopped
            .or(guard.writing)
            .is_some_and(|start| start.elapsed() > limit)
            || written.is_some_and(|(_, start)| start.elapsed() > limit)
        {
            return Err("Recording encoder timed out".into());
        }
        drop(guard);
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err(format!(
                    "FFmpeg recording failed ({status}). Check free space and encoder support."
                ));
            }
            // The writer sends its count before dropping stdin. Completion can
            // race the 50 ms poll above, so check the channel one last time.
            return match written {
                Some((count, _)) => Ok(count),
                None => rx
                    .try_recv()
                    .map_err(|_| "Recording encoder exited early")?,
            };
        }
    }
}

fn write_stream(
    out: &mut impl Write,
    frames: mpsc::Receiver<Sample>,
    state: &Mutex<State>,
) -> io::Result<u64> {
    let (start, mut previous, mut rotation) = frames
        .recv()
        .map_err(|_| io::Error::other("No video frames received"))?;
    let size = if rotation % 180 == 90 {
        (previous.height & !1, previous.width & !1)
    } else {
        (previous.width & !1, previous.height & !1)
    };
    {
        let mut guard = state.lock().unwrap();
        guard.queued_bytes -= previous.rgba.len();
        guard.writing = Some(Instant::now());
    }
    out.write_all(&header(size))?;
    state.lock().unwrap().writing = None;
    let (mut pts, mut duration, mut count) = (0, 40, 0);
    // Wait for the next frame to determine the duration of the current one.
    for (decoded, frame, angle) in frames {
        {
            let mut guard = state.lock().unwrap();
            guard.queued_bytes -= frame.rgba.len();
            guard.writing = Some(Instant::now());
        }
        let next = (decoded.saturating_duration_since(start).as_millis() as u64).max(pts + 1);
        duration = next - pts;
        write_sample(out, size, pts, duration, &previous, rotation)?;
        state.lock().unwrap().writing = None;
        count += 1;
        pts = next;
        previous = frame;
        rotation = angle;
    }
    let stop = {
        let mut guard = state.lock().unwrap();
        guard.writing = Some(Instant::now());
        guard.stopped.unwrap_or_else(Instant::now)
    };
    let elapsed = stop.saturating_duration_since(start).as_millis() as u64;
    // A long gap before the last frame must not repeat itself after stop.
    duration = duration.min(250).max(elapsed.saturating_sub(pts));
    write_sample(out, size, pts, duration, &previous, rotation)?;
    Ok(count + 1)
}

// A minimal streaming Matroska muxer: one top-down RGBA track, millisecond
// timestamps and explicit durations. Rawvideo stdin has no timestamp field.
fn prefix(id: u32, len: usize) -> Vec<u8> {
    let mut bytes = id.to_be_bytes()[(id.leading_zeros() / 8) as usize..].to_vec();
    // EBML variable-length size. The all-ones value is reserved for unknown size.
    let n = (1..=8)
        .find(|n| (len as u64) < (1u64 << (7 * n)) - 1)
        .unwrap();
    bytes.extend_from_slice(&((len as u64) | (1u64 << (7 * n))).to_be_bytes()[8 - n..]);
    bytes
}

fn element(id: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = prefix(id, data.len());
    bytes.extend_from_slice(data);
    bytes
}

fn number(id: u32, value: u64) -> Vec<u8> {
    element(
        id,
        &value.to_be_bytes()[(value.leading_zeros() / 8).min(7) as usize..],
    )
}

fn header((w, h): (usize, usize)) -> Vec<u8> {
    let ebml = element(
        0x1a45dfa3,
        &[
            number(0x4286, 1),
            number(0x42f7, 1),
            number(0x42f2, 4),
            number(0x42f3, 8),
            element(0x4282, b"matroska"),
            number(0x4287, 4),
            number(0x4285, 2),
        ]
        .concat(),
    );
    let segment = vec![
        0x18, 0x53, 0x80, 0x67, 0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ];
    let info = element(
        0x1549a966,
        &[
            number(0x2ad7b1, 1_000_000),
            element(0x4d80, b"Channel One"),
            element(0x5741, b"Channel One"),
        ]
        .concat(),
    );
    let video = element(
        0xe0,
        &[number(0xb0, w as u64), number(0xba, h as u64)].concat(),
    );
    let mut bitmap = [0u8; 40]; // little-endian BITMAPINFOHEADER
    bitmap[0] = 40;
    bitmap[4..8].copy_from_slice(&(w as i32).to_le_bytes());
    bitmap[8..12].copy_from_slice(&(-(h as i32)).to_le_bytes());
    bitmap[12] = 1;
    bitmap[14] = 32;
    bitmap[16..20].copy_from_slice(b"RGBA");
    bitmap[20..24].copy_from_slice(&((w * h * 4) as u32).to_le_bytes());
    let track = element(
        0xae,
        &[
            number(0xd7, 1),
            number(0x73c5, 1),
            number(0x83, 1),
            element(0x86, b"V_MS/VFW/FOURCC"),
            element(0x63a2, &bitmap),
            video,
        ]
        .concat(),
    );
    [ebml, segment, info, element(0x1654ae6b, &track)].concat()
}

fn write_sample(
    out: &mut impl Write,
    (w, h): (usize, usize),
    pts: u64,
    duration: u64,
    frame: &DecodedFrame,
    rotation: u16,
) -> io::Result<()> {
    let rotated;
    let frame = if rotation % 360 == 0 {
        frame
    } else {
        rotated = rotate_rgba(frame, rotation);
        &rotated
    };
    let scaled;
    let pixels = if (frame.width, frame.height) == (w, h) {
        &frame.rgba
    } else {
        // Keep the entire camera view when auto quality switches resolution.
        let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
            frame.width as u32,
            frame.height as u32,
            frame.rgba.as_slice(),
        )
        .unwrap();
        scaled = image::imageops::resize(
            &source,
            w as u32,
            h as u32,
            image::imageops::FilterType::Nearest,
        )
        .into_raw();
        &scaled
    };
    let timestamp = number(0xe7, pts);
    let duration = number(0x9b, duration);
    let block = prefix(0xa1, 4 + pixels.len());
    let group_len = block.len() + 4 + pixels.len() + duration.len();
    let group = prefix(0xa0, group_len);
    let cluster = prefix(0x1f43b675, timestamp.len() + group.len() + group_len);
    out.write_all(&[cluster, timestamp, group, block, vec![0x81, 0, 0, 0]].concat())?;
    out.write_all(pixels)?;
    out.write_all(&duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "channel-rec-test-{:016x}.mp4",
            rand::random::<u64>()
        ))
    }

    fn sample() -> Arc<DecodedFrame> {
        Arc::new(DecodedFrame {
            width: 128,
            height: 72,
            rgba: [220, 120, 40, 255].repeat(128 * 72),
        })
    }

    fn finish(rec: Mp4Recorder) -> RecordingResult {
        rec.close()
            .recv_timeout(TIMEOUT + Duration::from_secs(2))
            .unwrap()
    }

    // Check timing independently of the production FFprobe verification.
    fn atom_field(mp4: &[u8], atom: &[u8; 4], offset: usize) -> u32 {
        let i = mp4.windows(4).position(|bytes| bytes == atom).unwrap() + 4 + offset;
        u32::from_be_bytes(mp4[i..i + 4].try_into().unwrap())
    }

    #[test]
    fn sixty_frames_at_twelve_fps_last_five_seconds() {
        let rec = Mp4Recorder::new(path());
        let start = Instant::now();
        let frame = sample();
        for index in 0..60 {
            rec.write_shared_at(
                frame.clone(),
                start + Duration::from_millis(index * 1000 / 12),
            )
            .unwrap();
        }
        let (dest, count) = finish(rec).unwrap();
        let mp4 = fs::read(&dest).unwrap();
        fs::remove_file(dest).unwrap();
        assert_eq!(count, 60);
        assert_eq!(atom_field(&mp4, b"stsz", 8), 60);
        let scale = atom_field(&mp4, b"mvhd", 12);
        let duration = atom_field(&mp4, b"mvhd", 16);
        assert!((duration as f64 / scale as f64 - 5.0).abs() <= 0.002);
    }

    #[test]
    fn midstream_stall_keeps_its_original_duration() {
        let rec = Mp4Recorder::new(path());
        let start = Instant::now();
        for millis in [0, 40, 1040, 1080] {
            rec.write_frame_at(&sample(), start + Duration::from_millis(millis))
                .unwrap();
        }
        let (dest, count) = finish(rec).unwrap();
        let mp4 = fs::read(&dest).unwrap();
        fs::remove_file(dest).unwrap();
        assert_eq!(count, 4);
        assert_eq!(atom_field(&mp4, b"stts", 4), 3);
        let timescale = atom_field(&mp4, b"mdhd", 12);
        assert_eq!(atom_field(&mp4, b"stts", 20), timescale);
    }

    #[test]
    fn never_report_empty_invalid_or_unwritable_recordings_as_saved() {
        let dest = path();
        assert!(finish(Mp4Recorder::new(dest.clone())).is_err());
        assert!(!dest.exists());
        let rec = Mp4Recorder::new(dest.clone());
        rec.write_frame(&sample()).unwrap();
        let malformed = DecodedFrame {
            width: usize::MAX,
            height: 2,
            rgba: vec![],
        };
        assert!(rec.write_frame(&malformed).is_err());
        assert!(finish(rec).is_err());
        assert!(!dest.exists());

        fs::create_dir(&dest).unwrap();
        let rec = Mp4Recorder::new(dest.clone());
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(result) = rec.try_result() {
                assert!(result.is_err());
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        fs::remove_dir(&dest).unwrap();
        fs::write(&dest, b"original").unwrap();
        assert!(finish(Mp4Recorder::new(dest.clone())).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"original");
        fs::remove_file(dest).unwrap();
    }

    #[test]
    fn two_recorders_cannot_overwrite_each_other() {
        let dest = path();
        let first = Mp4Recorder::new(dest.clone());
        let second = Mp4Recorder::new(dest.clone());
        first.write_frame(&sample()).unwrap();
        second.write_frame(&sample()).unwrap();
        let results = [first.close(), second.close()];
        let successes = results
            .into_iter()
            .map(|rx| rx.recv_timeout(TIMEOUT).unwrap())
            .filter(Result::is_ok)
            .count();
        assert_eq!(successes, 1);
        assert!(fs::metadata(&dest).unwrap().len() > 500);
        fs::remove_file(dest).unwrap();
    }

    #[test]
    fn encoder_exit_while_waiting_for_frames_is_an_error() {
        for arg in ["-version", "-invalid_option"] {
            let mut cmd = Command::new(find_ffmpeg().unwrap());
            configure_hidden_command(&mut cmd);
            cmd.arg(arg);
            let (tx, rx) = mpsc::channel();
            assert!(encode(cmd, rx, Arc::default(), TIMEOUT).is_err());
            drop(tx);
        }
    }

    #[test]
    fn overloaded_writer_preserves_accepted_rotated_frames_with_warning() {
        let dest = path();
        let rec = Mp4Recorder::new(dest.clone());
        let start = Instant::now();
        for i in 0..4 {
            rec.enqueue(sample(), start + Duration::from_millis(40 * i), 90)
                .unwrap();
        }
        // Account for a full backlog without allocating 96 MiB in the test.
        rec.state.lock().unwrap().queued_bytes = QUEUE_BYTES;
        // Larger than the four accepted frames combined, even if the worker
        // drains all of them between setting the counter and enqueueing.
        let extra = Arc::new(DecodedFrame {
            width: 512,
            height: 288,
            rgba: vec![0; 512 * 288 * 4],
        });
        assert!(rec.enqueue(extra, start, 90).is_err());
        let warning = finish(rec).unwrap_err();
        assert!(
            warning.contains("stopped early") && warning.contains("4 frames"),
            "{warning}"
        );
        let mp4 = fs::read(&dest).unwrap();
        assert_eq!(atom_field(&mp4, b"stsz", 8), 4);
        let probe = find_ffmpeg().unwrap().with_file_name(if cfg!(windows) {
            "ffprobe.exe"
        } else {
            "ffprobe"
        });
        assert!(validate_clip(&probe, &dest, 7).is_err());
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        crate::decoder::run_rtsp_ffmpeg(dest.to_str().unwrap(), &stop, &|frame| {
            assert_eq!((frame.width, frame.height), (72, 128));
        })
        .unwrap();
        fs::remove_file(dest).unwrap();
    }

    #[test]
    fn invalid_mp4_header_alone_cannot_pass_verification() {
        let dest = path();
        fs::write(&dest, b"\0\0\0\x0cftypisom").unwrap();
        let probe = find_ffmpeg().unwrap().with_file_name(if cfg!(windows) {
            "ffprobe.exe"
        } else {
            "ffprobe"
        });
        assert!(validate_clip(&probe, &dest, 1).is_err());
        fs::remove_file(dest).unwrap();
    }

    #[test]
    fn queue_limit_fails_immediately_and_stays_failed() {
        let (input, _rx) = mpsc::sync_channel(1);
        let (_, result) = mpsc::channel();
        let rec = Mp4Recorder {
            path: path(),
            input,
            result,
            state: Arc::default(),
        };
        rec.write_frame(&sample()).unwrap();
        assert!(rec.write_frame(&sample()).is_err());
        assert!(rec.write_frame(&sample()).is_err());
        assert_eq!(rec.state.lock().unwrap().queued_bytes, sample().rgba.len());
    }

    #[cfg(unix)]
    #[test]
    fn blocked_encoder_is_killed_even_when_pipe_writer_is_stuck() {
        let mut cmd = Command::new("/bin/sleep");
        cmd.arg("30");
        let frame = Arc::new(DecodedFrame {
            width: 1024,
            height: 1024,
            rgba: vec![0; 1024 * 1024 * 4],
        });
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(State {
            queued_bytes: frame.rgba.len() * 2,
            ..State::default()
        }));
        for _ in 0..2 {
            tx.send((Instant::now(), frame.clone(), 0)).unwrap();
        }
        let start = Instant::now();
        let error = encode(cmd, rx, state, Duration::from_millis(150)).unwrap_err();
        assert!(error.contains("timed out"), "{error}");
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
