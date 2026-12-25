//! Portable, offline smoke test. Run beside an extracted channel-one.exe.
//! Only the demo viewer opens a window. No accounts, network or user footage.
#[allow(dead_code)]
#[path = "../src/decoder.rs"]
mod decoder;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "../src/easylive.rs"]
mod easylive;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "../src/p2pa.rs"]
mod p2pa;
#[allow(dead_code)]
#[path = "../src/recorder.rs"]
mod recorder;

use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::{mpsc, Arc},
    thread,
    time::{Duration, Instant},
};

fn check_grid(viewer: &Path, work: &Path) -> Result<String, String> {
    let shot = work.join("grid.png");
    let mut child = Command::new(viewer)
        .args(["--demo", "--demo-shot"])
        .arg(&shot)
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| format!("Viewer launch failed. {e}"))?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err(format!("Viewer exited with {status}"));
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(35) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Demo window did not finish rendering in 35 seconds.".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    let image = image::open(&shot)
        .map_err(|_| "No readable demo screenshot.")?
        .to_rgb8();
    // Check the four calibration bars so a blank window cannot pass.
    let mut counts = [0usize; 4];
    for pixel in image.pixels() {
        for (idx, color) in [
            [72, 181, 164],
            [87, 151, 212],
            [179, 142, 215],
            [225, 159, 96],
        ]
        .iter()
        .enumerate()
        {
            if pixel.0.iter().zip(color).all(|(&a, &b)| a.abs_diff(b) <= 5) {
                counts[idx] += 1;
            }
        }
    }
    if counts.iter().any(|&n| n < 80) {
        return Err(format!("Missing demo bars. Pixel counts {counts:?}"));
    }
    Ok(format!(
        "{} x {} window with four simulated feeds",
        image.width(),
        image.height()
    ))
}

fn check_codec(hevc: bool) -> Result<String, String> {
    let mut cmd = Command::new(decoder::find_ffmpeg().ok_or("FFmpeg unavailable")?);
    decoder::configure_hidden_command(&mut cmd);
    cmd.args([
        "-nostdin",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=red:s=320x180",
        "-frames:v",
        "1",
        "-c:v",
    ]);
    if hevc {
        cmd.args([
            "libx265",
            "-x265-params",
            "bframes=0:pools=1:log-level=error",
            "-f",
            "hevc",
        ]);
    } else {
        cmd.args(["libx264", "-tune", "zerolatency", "-f", "h264"]);
    }
    let result = cmd.arg("pipe:1").output().map_err(|e| e.to_string())?;
    if !result.status.success() || result.stdout.is_empty() {
        return Err(format!("Sample encoding failed. {}", result.status));
    }
    let (tx, rx) = mpsc::channel();
    let mut dec = decoder::StreamDecoder::new(Arc::new(move |frame| {
        let _ = tx.send(frame);
    }));
    dec.push_packet(
        if hevc {
            decoder::CODEC_HEVC
        } else {
            decoder::CODEC_H264
        },
        &result.stdout,
    )?;
    let frame = rx
        .recv_timeout(Duration::from_secs(8))
        .map_err(|_| "No decoded frame")?;
    if (frame.width, frame.height) != (320, 180)
        || !frame
            .rgba
            .chunks_exact(4)
            .all(|p| p[0] > 225 && p[1] < 30 && p[2] < 30 && p[3] == 255)
    {
        return Err("Unexpected frame dimensions or pixels".into());
    }
    Ok("Decoded 320 x 180 and verified RGBA pixels".into())
}

fn check_recording(work: &Path) -> Result<String, String> {
    let dest = work.join("synthetic.mp4");
    let recorder = recorder::Mp4Recorder::new(dest.clone());
    let start = Instant::now();
    for i in 0..60 {
        let at = start + Duration::from_secs_f64(i as f64 / 12.);
        thread::sleep(at.saturating_duration_since(Instant::now()));
        let frame = decoder::DecodedFrame {
            width: 320,
            height: 180,
            rgba: [i * 3, 64, 96, 255].repeat(320 * 180),
        };
        recorder.enqueue(Arc::new(frame), Instant::now(), 0)?;
    }
    let (_, n) = recorder
        .close()
        .recv_timeout(Duration::from_secs(15))
        .map_err(|_| "Recording did not finish")??;
    let exe = decoder::find_ffmpeg()
        .ok_or("Missing FFmpeg")?
        .with_file_name(if cfg!(windows) {
            "ffprobe.exe"
        } else {
            "ffprobe"
        });
    let mut cmd = Command::new(exe);
    decoder::configure_hidden_command(&mut cmd);
    let probe = cmd
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-count_frames",
            "-show_entries",
            "stream=duration,nb_read_frames",
            "-of",
            "json",
        ])
        .arg(&dest)
        .output()
        .map_err(|e| e.to_string())?;
    let json: serde_json::Value =
        serde_json::from_slice(&probe.stdout).map_err(|_| "Failed to inspect clip")?;
    let stream = &json["streams"][0];
    let seconds = stream["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.);
    if !probe.status.success()
        || n != 60
        || stream["nb_read_frames"] != "60"
        || !(4.8..=5.2).contains(&seconds)
    {
        return Err(format!(
            "Unexpected output. Frames {} over {seconds:.3} seconds",
            stream["nb_read_frames"]
        ));
    }
    Ok(format!("60 readable frames over {seconds:.3} seconds"))
}

fn run() -> Result<bool, String> {
    let here = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = here.parent().unwrap();
    #[cfg(windows)]
    let viewer = root.join("channel-one.exe");
    #[cfg(not(windows))]
    let viewer = root.parent().unwrap().join("channel-one");
    let work = root.join(format!("test-{:016x}", rand::random::<u64>()));
    fs::create_dir(&work).map_err(|e| format!("Extract the test to a writable folder. {e}"))?;
    let mut file = File::create(work.join("results.txt")).map_err(|e| e.to_string())?;
    let mut passed = true;
    let mut log = |text: &str| {
        println!("{text}");
        writeln!(file, "{text}")
            .and_then(|_| file.flush())
            .map_err(|e| e.to_string())
    };
    log(&format!(
        "Channel One offline checks on {} {}. No real camera or sign-in tested.",
        std::env::consts::OS,
        std::env::consts::ARCH
    ))?;
    for check in ["Viewer", "H.264", "HEVC", "MP4"] {
        log(&format!("Testing {check} ..."))?;
        let result = match check {
            "Viewer" => check_grid(&viewer, &work),
            "H.264" => check_codec(false),
            "HEVC" => check_codec(true),
            _ => check_recording(&work),
        };
        match result {
            Ok(detail) => log(&format!("PASS {check} - {detail}"))?,
            Err(err) => {
                passed = false;
                log(&format!("FAIL {check} - {err}"))?;
            }
        }
    }
    log(if passed {
        "All offline checks passed."
    } else {
        "One or more offline checks failed."
    })?;
    println!("Report saved in {}", work.display());
    Ok(passed)
}
fn main() {
    #[cfg(windows)]
    if std::env::args_os().any(|a| a == "--check-p2pa") {
        println!("Checking direct-only P2P(A) startup without sign-in...");
        match p2pa::Client::check_startup() {
            Ok(_) => println!("PASS P2P(A) player ready and direct-only modules verified."),
            Err(e) => {
                println!("FAIL {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let status = match run() {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("{e}");
            2
        }
    };
    std::process::exit(status)
}
