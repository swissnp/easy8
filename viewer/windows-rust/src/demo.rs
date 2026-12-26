//! Exercise the actual session, grid and recording UI using synthetic video.
//! Preview builds have a separate settings profile and never restore cloud accounts.
use crate::{
    decoder::DecodedFrame,
    session::{SessionCommand, SessionEvent, SourceSpec, TransportMode},
    settings::{AppSettings, SavedSource, SavedTile, View},
};
use eframe::egui;
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, OnceLock,
    },
    time::{Duration, Instant},
};

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::args_os().any(|s| s == "--demo")
            || std::env::current_exe()
                .ok()
                .is_some_and(|p| p.file_stem().is_some_and(|s| s == "ChannelOnePreview"))
    })
}

pub fn capture_path() -> Option<PathBuf> {
    if !enabled() {
        return None;
    }
    let mut args = std::env::args_os();
    args.find(|a| a == "--demo-shot")?;
    args.next().map(PathBuf::from)
}

const RECORDERS: [(&str, &str, usize); 2] = [
    ("demo-east", "East Wing", 8),
    ("demo-west", "West Wing", 10),
];

pub fn populate(s: &mut AppSettings) {
    if let Ok(code) = std::env::var("CHANNEL_ONE_LANG") {
        s.set_lang(crate::i18n::Language::from_code(&code));
    }
    s.remembered.clear();
    s.standalone_a = None;
    s.custom_sources.clear();
    for (id, name, count) in RECORDERS {
        s.custom_sources.push(SavedSource {
            source_id: id.into(),
            name: name.into(),
            kind: "lan".into(),
            host: "demo.invalid".into(),
            port: 3000,
            username: String::new(),
            url: String::new(),
            channel_count: count,
        });
    }
    if s.last_grid.is_none() {
        let slots = (0..4)
            .map(|i| {
                Some(SavedTile {
                    source: hex::encode(Sha256::digest(RECORDERS[i % 2].0)),
                    channel: i as u16 / 2 + 1,
                    stream: 1,
                    auto: true,
                    rotation: 0,
                    live: true,
                })
            })
            .collect();
        s.last_grid = Some(View {
            layout: "2x2".into(),
            fill: true,
            stretch: false,
            slots,
        });
    }
}

pub fn is_camera(spec: &SourceSpec) -> bool {
    enabled() && spec.host == "demo.invalid" && RECORDERS.iter().any(|r| r.0 == spec.source_id)
}

fn frame(west: bool, ch: u16, quality: u8, step: usize) -> DecodedFrame {
    let (width, height) = if quality == 0 {
        (640usize, 360usize)
    } else {
        (320, 180)
    };
    let mut rgba = vec![0; 4 * width * height];
    let colors = [
        [72, 181, 164],
        [87, 151, 212],
        [179, 142, 215],
        [225, 159, 96],
        [116, 174, 121],
        [202, 125, 144],
    ];
    let tint = colors[(2 * (ch as usize - 1) + west as usize) % colors.len()];
    let unit = width / 16;
    // Moving calibration bars make stalls and swapped tiles easy to spot.
    let x = (step * unit / 4 + ch as usize * unit) % width;
    for y in 0..height {
        let row = &mut rgba[4 * y * width..4 * (y + 1) * width];
        let shade = if y % unit == 0 { 4 } else { 6 };
        let bg = [tint[0] / shade, tint[1] / shade, tint[2] / shade, 255];
        row[..4].copy_from_slice(&bg);
        let mut filled = 4;
        while filled < row.len() {
            let n = filled.min(row.len() - filled);
            row.copy_within(..n, filled);
            filled += n;
        }
        for col in (0..width).step_by(unit) {
            row[4 * col..4 * col + 3].copy_from_slice(&[tint[0] / 4, tint[1] / 4, tint[2] / 4]);
        }
        if (height / 3..height * 2 / 3).contains(&y) {
            for i in 0..ch as usize {
                let left = width / 2 + unit * i - unit * ch as usize / 2;
                for col in left..left + unit * 3 / 4 {
                    row[4 * col..4 * col + 3].copy_from_slice(&tint);
                }
            }
        }
        row[4 * x..4 * x + 3].copy_from_slice(&tint);
    }
    DecodedFrame {
        width,
        height,
        rgba,
    }
}

pub fn run(
    spec: &SourceSpec,
    mut channels: Vec<(u16, u8)>,
    rx: mpsc::Receiver<SessionCommand>,
    stop: &AtomicBool,
    tx: &crate::session::SessionSender,
    repaint: Arc<dyn Fn() + Send + Sync>,
) {
    let source_id = spec.source_id.clone();
    let _ = tx.send(SessionEvent::Transport {
        source_id: source_id.clone(),
        mode: TransportMode::Direct,
    });
    let _ = tx.send(SessionEvent::Status {
        source_id: source_id.clone(),
        text: "Simulated cameras · UI preview".into(),
    });
    let fixed = capture_path().is_some();
    let start = Instant::now();
    while !stop.load(Ordering::Acquire) {
        let step = start.elapsed().as_millis() as usize / 125;
        for &(channel, q) in &channels {
            if tx
                .send(SessionEvent::Frame {
                    delivery: None,
                    source_id: source_id.clone(),
                    channel,
                    frame: frame(
                        source_id == "demo-west",
                        channel,
                        q,
                        if fixed { 12 } else { step },
                    ),
                })
                .is_err()
            {
                return;
            }
        }
        repaint();
        let next = start + Duration::from_millis((step as u64 + 1) * 125);
        loop {
            match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
                Ok(SessionCommand::SetChannels(list)) => channels = list,
                Ok(SessionCommand::Restart(_)) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                _ => return,
            }
        }
    }
}

// Optional deterministic rendering check. Only enabled for the isolated demo.
pub fn capture(ctx: &egui::Context) {
    static SHOT: OnceLock<Option<PathBuf>> = OnceLock::new();
    let Some(path) = SHOT.get_or_init(capture_path) else {
        return;
    };
    if ctx.input(|i| i.time) < 1.0 {
        ctx.request_repaint_after(Duration::from_millis(100));
        return;
    }
    if let Some(img) = ctx.input(|i| {
        i.events.iter().find_map(|ev| match ev {
            egui::Event::Screenshot { image, .. } => Some(image.clone()),
            _ => None,
        })
    }) {
        let pixels: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
        image::save_buffer(
            path,
            &pixels,
            img.width() as u32,
            img.height() as u32,
            image::ColorType::Rgba8,
        )
        .expect("write demo image");
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_uses_only_simulated_devices() {
        let mut settings = AppSettings::default();
        settings.remembered.push("unused".into());
        populate(&mut settings);
        assert!(settings.remembered.is_empty());
        assert_eq!(settings.custom_sources.len(), 2);
        assert_eq!(settings.last_grid.unwrap().slots.len(), 4);
        assert_ne!(frame(false, 1, 1, 0).rgba, frame(true, 1, 1, 0).rgba);
        assert_ne!(frame(false, 1, 1, 0).rgba, frame(false, 1, 1, 1).rgba);
    }
}
