//! Multi-source live session engine supporting simultaneous EasyLive P2P V3,
//! Tiandy LAN NetSDK, and RTSP sources with direct-first policy enforcement,
//! dynamic channel diffing, and unlimited auto-reconnect.

use crate::decoder::{run_rtsp_ffmpeg, DecodedFrame, StreamDecoder};
use crate::diag;
use crate::easylive::{broker_ws_url, BrokerWebSocket, CloudAccount, EasyLiveClient};
use crate::policy::permitted;
use crate::sdk_lan::{NetSdk, RawVideoPacket, LOGON_DSMING, LOGON_ING, LOGON_RETRY, LOGON_SUCCESS};
use crate::sdk_p2p::{P2pClient, P2pEvent};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    EasyLive,
    P2pa,
    Lan,
    Rtsp,
}

#[derive(Debug, Clone)]
pub struct SourceSpec {
    pub source_id: String,
    pub name: String,
    pub kind: SourceKind,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub url: String,
    pub a_client: Option<Arc<crate::p2pa::Client>>,
    pub cloud_account: Option<CloudAccount>,
    pub device_sn: String,
    pub decrypt_key: String,
    pub channels: Vec<(u16, String)>,
}

impl SourceSpec {
    pub fn channel_name(&self, ch: u16) -> String {
        self.channels
            .iter()
            .find(|(n, _)| *n == ch)
            .map(|(_, cap)| cap.clone())
            .unwrap_or_else(|| format!("Channel {ch:02}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportMode {
    None,
    Direct,
    Relay,
}

/// Each decoder owns one sender. Bound decoded RGBA frames waiting for the UI
/// independently so a busy camera cannot fill memory or stall a sibling.
struct VideoOutput {
    source_id: String,
    channel: u16,
    queued: Arc<()>,
    cancelled: Arc<AtomicBool>,
}
pub struct Delivery {
    _permit: Arc<()>,
    cancelled: Arc<AtomicBool>,
    pub decoded: Instant,
}
impl Delivery {
    pub fn valid(&self) -> bool {
        !self.cancelled.load(Ordering::Acquire) && self.decoded.elapsed() < Duration::from_secs(5)
    }
}
impl VideoOutput {
    fn new(id: &str, channel: u16, cancelled: &Arc<AtomicBool>) -> Self {
        Self {
            source_id: id.to_owned(),
            channel,
            queued: Arc::new(()),
            cancelled: cancelled.clone(),
        }
    }
    fn send(&self, tx: &SessionSender, frame: DecodedFrame) {
        // Keep up to three frames per channel (one for particularly large images).
        let limit = if frame.rgba.len() > 8 * 1024 * 1024 {
            1
        } else {
            3
        };
        if Arc::strong_count(&self.queued) > limit || self.cancelled.load(Ordering::Acquire) {
            return;
        }
        let _ = tx.send(SessionEvent::Frame {
            source_id: self.source_id.clone(),
            channel: self.channel,
            frame,
            delivery: Some(Delivery {
                _permit: self.queued.clone(),
                cancelled: self.cancelled.clone(),
                decoded: Instant::now(),
            }),
        });
    }
}

pub enum SessionEvent {
    Status {
        source_id: String,
        text: String,
    },
    Transport {
        source_id: String,
        mode: TransportMode,
    },
    ChannelCount {
        source_id: String,
        count: usize,
    },
    Frame {
        source_id: String,
        channel: u16,
        frame: DecodedFrame,
        delivery: Option<Delivery>,
    },
    Stopped {
        source_id: String,
        message: String,
    },
}

impl SessionEvent {
    pub fn source(&self) -> &str {
        match self {
            Self::Status { source_id, .. }
            | Self::Transport { source_id, .. }
            | Self::ChannelCount { source_id, .. }
            | Self::Frame { source_id, .. }
            | Self::Stopped { source_id, .. } => source_id,
        }
    }
}

// The cancellation token is unique even while the preceding connection's
// final events are still waiting in the UI queue.
pub enum AppEvent {
    Playback(Arc<AtomicBool>, SessionEvent),
    Probe(String),
}
#[derive(Clone)]
pub struct SessionSender {
    tx: mpsc::Sender<AppEvent>,
    token: Arc<AtomicBool>,
}
impl SessionSender {
    pub fn send(&self, event: SessionEvent) -> Result<(), ()> {
        self.tx
            .send(AppEvent::Playback(self.token.clone(), event))
            .map_err(|_| ())
    }
}

pub enum SessionCommand {
    SetChannels(Vec<(u16, u8)>),
    Restart((u16, u8)),
    Stop,
}

pub struct SessionHandle {
    #[allow(dead_code)]
    pub source_id: String,
    stop: Arc<AtomicBool>,
    reconnect: Arc<AtomicBool>,
    cmd_tx: mpsc::Sender<SessionCommand>,
    thread: Option<JoinHandle<()>>,
}

impl SessionHandle {
    pub fn owns(&self, token: &Arc<AtomicBool>) -> bool {
        Arc::ptr_eq(&self.stop, token) && !token.load(Ordering::Acquire)
    }
    pub fn set_auto_reconnect(&self, enabled: bool) {
        self.reconnect.store(enabled, Ordering::Release);
    }
    #[cfg(test)]
    pub fn sender(&self, tx: mpsc::Sender<AppEvent>) -> SessionSender {
        SessionSender {
            tx,
            token: self.stop.clone(),
        }
    }

    #[cfg(test)]
    pub(crate) fn mock(source_id: &str) -> Self {
        Self::mock_with_commands(source_id).0
    }

    #[cfg(test)]
    pub(crate) fn mock_with_commands(source_id: &str) -> (Self, mpsc::Receiver<SessionCommand>) {
        let (cmd_tx, rx) = mpsc::channel();
        (
            Self {
                source_id: source_id.into(),
                stop: Arc::new(AtomicBool::new(false)),
                reconnect: Arc::new(AtomicBool::new(true)),
                cmd_tx,
                thread: None,
            },
            rx,
        )
    }

    pub fn set_channels(&self, channels: Vec<(u16, u8)>) {
        let _ = self.cmd_tx.send(SessionCommand::SetChannels(channels));
    }

    pub fn restart_channel(&self, key: (u16, u8)) {
        let _ = self.cmd_tx.send(SessionCommand::Restart(key));
    }

    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.cmd_tx.send(SessionCommand::Stop);
    }

    pub fn stop(&mut self) {
        self.request_stop();
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for SessionHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn spawn_source_session(
    spec: SourceSpec,
    initial_channels: Vec<(u16, u8)>,
    allow_relay: bool,
    auto_reconnect: bool,
    events_tx: mpsc::Sender<AppEvent>,
    repaint_cb: Arc<dyn Fn() + Send + Sync>,
) -> SessionHandle {
    let source_id = spec.source_id.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_clone = stop.clone();
    let events_tx = SessionSender {
        tx: events_tx,
        token: stop.clone(),
    };
    let reconnect = Arc::new(AtomicBool::new(auto_reconnect));
    let auto_reconnect = reconnect.clone();
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let desired = Arc::new(Mutex::new(dedup_channels(initial_channels)));

    let handle = thread::spawn(move || {
        if crate::demo::is_camera(&spec) {
            crate::demo::run(
                &spec,
                desired.lock().unwrap().clone(),
                cmd_rx,
                &stop_clone,
                &events_tx,
                repaint_cb,
            );
            return;
        }
        let mut backoff = 2u64;
        loop {
            if stop_clone.load(Ordering::Relaxed) {
                break;
            }
            let res = match spec.kind {
                SourceKind::P2pa => run_a_attempt(
                    &spec,
                    &desired,
                    &cmd_rx,
                    &stop_clone,
                    &events_tx,
                    &repaint_cb,
                    &auto_reconnect,
                ),
                SourceKind::Lan => run_lan_attempt(
                    &spec,
                    &desired,
                    &cmd_rx,
                    &stop_clone,
                    &events_tx,
                    &repaint_cb,
                ),
                SourceKind::EasyLive => run_easylive_attempt(
                    &spec,
                    &desired,
                    &cmd_rx,
                    allow_relay,
                    &stop_clone,
                    &events_tx,
                    &repaint_cb,
                ),
                SourceKind::Rtsp => run_rtsp_attempt(&spec, &stop_clone, &events_tx, &repaint_cb),
            };

            if stop_clone.load(Ordering::Relaxed) {
                let _ = events_tx.send(SessionEvent::Stopped {
                    source_id: spec.source_id.clone(),
                    message: "Disconnected.".into(),
                });
                repaint_cb();
                break;
            }

            let err_msg = match res {
                Ok(()) => "Stream closed.".to_string(),
                Err(e) => e,
            };

            if !auto_reconnect.load(Ordering::Acquire) {
                let _ = events_tx.send(SessionEvent::Stopped {
                    source_id: spec.source_id.clone(),
                    message: err_msg,
                });
                repaint_cb();
                break;
            }

            let _ = events_tx.send(SessionEvent::Status {
                source_id: spec.source_id.clone(),
                text: format!("{err_msg} Reconnecting in {backoff}s…"),
            });
            repaint_cb();

            let wait_until = Instant::now() + Duration::from_secs(backoff);
            while Instant::now() < wait_until && !stop_clone.load(Ordering::Relaxed) {
                if !auto_reconnect.load(Ordering::Acquire) {
                    let _ = events_tx.send(SessionEvent::Stopped {
                        source_id: spec.source_id.clone(),
                        message: err_msg,
                    });
                    repaint_cb();
                    return;
                }
                while let Ok(cmd) = cmd_rx.try_recv() {
                    match cmd {
                        SessionCommand::SetChannels(chs) => {
                            if let Ok(mut g) = desired.lock() {
                                *g = dedup_channels(chs);
                            }
                        }
                        SessionCommand::Restart(_) => {} // Already reconnecting.
                        SessionCommand::Stop => {
                            stop_clone.store(true, Ordering::Relaxed);
                        }
                    }
                }
                thread::sleep(Duration::from_millis(120));
            }
            backoff = (backoff * 2).min(15);
        }
    });

    SessionHandle {
        source_id,
        stop,
        cmd_tx,
        reconnect,
        thread: Some(handle),
    }
}

fn dedup_channels(channels: Vec<(u16, u8)>) -> Vec<(u16, u8)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (c, s) in channels {
        if c >= 1 && seen.insert((c, s)) {
            out.push((c, s));
        }
    }
    if out.is_empty() {
        out.push((1, 1));
    }
    out
}

fn send_status(
    tx: &SessionSender,
    source_id: &str,
    text: impl Into<String>,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) {
    let _ = tx.send(SessionEvent::Status {
        source_id: source_id.to_string(),
        text: text.into(),
    });
    repaint();
}

fn run_rtsp_attempt(
    spec: &SourceSpec,
    stop: &Arc<AtomicBool>,
    events_tx: &SessionSender,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let url = spec.url.trim();
    if url.is_empty() {
        return Err("Enter an RTSP or media stream URL.".into());
    }
    send_status(events_tx, &spec.source_id, "Opening RTSP stream…", repaint);
    let _ = events_tx.send(SessionEvent::Transport {
        source_id: spec.source_id.clone(),
        mode: TransportMode::Direct,
    });
    let output = VideoOutput::new(&spec.source_id, 1, stop);
    let tx = events_tx.clone();
    let rp = repaint.clone();
    run_rtsp_ffmpeg(url, stop, &move |frame| {
        output.send(&tx, frame);
        rp();
    })
}

// The A recorder can silently lose simultaneous StartPlay requests.
const A_WARMUP_LIMIT: Duration = Duration::from_secs(3);
const A_LEAD_SLOW: Duration = Duration::from_secs(2);
const A_ACK_TIMEOUT: Duration = Duration::from_secs(10);
// Exceed P2PSDK_A ThreadCheckStream's ~9s automatic reconnect so transient
// direct P2P hole-punch glitches self-heal in-place before we drop the slot.
const A_START_TIMEOUT: Duration = Duration::from_secs(14);
const A_RETRY_START_TIMEOUT: Duration = Duration::from_secs(20);
const A_IDLE_TIMEOUT: Duration = Duration::from_secs(25);
const A_DECODE_TIMEOUT: Duration = Duration::from_secs(15);
const A_MANUAL_DECODE_TIMEOUT: Duration = Duration::from_secs(30);
const A_REOPEN_COOLDOWN: Duration = Duration::from_millis(400);

fn a_retry_delay(failures: u32) -> Duration {
    let secs = match failures {
        0 | 1 => 1,
        2 => 2,
        3 => 4,
        4 => 8,
        _ => 15,
    };
    Duration::from_secs(secs)
}

fn decode_overdue(
    first: &OnceLock<Instant>,
    last_decoded: &Mutex<Option<Instant>>,
    now: Instant,
    auto_reconnect: bool,
) -> bool {
    if let Some(decoded_at) = *last_decoded.lock().unwrap() {
        auto_reconnect && now.saturating_duration_since(decoded_at) >= A_DECODE_TIMEOUT
    } else {
        let limit = if auto_reconnect {
            A_DECODE_TIMEOUT
        } else {
            A_MANUAL_DECODE_TIMEOUT
        };
        first
            .get()
            .is_some_and(|start| now.saturating_duration_since(*start) >= limit)
    }
}

fn can_open_a(
    now: Instant,
    last_open: Option<Instant>,
    warming_up: bool,
    spacing: Duration,
) -> bool {
    let interval = if warming_up { A_WARMUP_LIMIT } else { spacing };
    last_open.is_none_or(|at| now.duration_since(at) >= interval)
}

// Each camera has its own bounded SDK queue. Decode it independently so a
// blocked FFmpeg write cannot delay a newly selected camera on the same NVR.
struct AStream {
    _subscription: crate::p2pa::Subscription,
    opened: Instant,
    slow_after: Duration,
    first_packet: Arc<OnceLock<Instant>>,
    last_packet_at: Arc<Mutex<Option<Instant>>>,
    last_decoded: Arc<Mutex<Option<Instant>>>,
    cancelled: Arc<AtomicBool>,
    worker: JoinHandle<()>,
}

impl Drop for AStream {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        // Dropping the subscription also disconnects the frame receiver.
    }
}

fn fmt_targets(targets: &[(u16, u8)]) -> String {
    targets
        .iter()
        .map(|(ch, q)| format!("{ch}:{q}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn codec_name(codec: u32) -> &'static str {
    if codec == crate::decoder::CODEC_H264 {
        "H264"
    } else if codec == crate::decoder::CODEC_HEVC {
        "HEVC"
    } else if codec == crate::decoder::CODEC_MJPEG {
        "MJPEG"
    } else {
        "OTHER"
    }
}

fn run_a_attempt(
    spec: &SourceSpec,
    desired: &Arc<Mutex<Vec<(u16, u8)>>>,
    cmd_rx: &mpsc::Receiver<SessionCommand>,
    stop: &Arc<AtomicBool>,
    events_tx: &SessionSender,
    repaint: &Arc<dyn Fn() + Send + Sync>,
    reconnect: &AtomicBool,
) -> Result<(), String> {
    let client = spec.a_client.as_ref().ok_or("No P2P(A) sign-in.")?;
    let recorder = client
        .recorder(&spec.device_sn)
        .ok_or("Unknown A recorder.")?;
    let host_short = diag::short_id(&spec.device_sn);
    let rec_label = diag::clean_label(&spec.name);
    let mut feeds: HashMap<(u16, u8), AStream> = HashMap::new();
    let mut retry: HashMap<(u16, u8), Option<Instant>> = HashMap::new();
    let mut fail_counts: HashMap<(u16, u8), u32> = HashMap::new();
    let mut last_closed: HashMap<u16, Instant> = HashMap::new();
    let mut last_open = None;
    let receiving = Arc::new(AtomicBool::new(false));
    let mut targets = desired.lock().unwrap().clone();
    let mut batch = targets.clone();
    let active = Arc::new(AtomicBool::new(false));
    let had_channel_error = Arc::new(AtomicBool::new(false));
    diag::log(
        "p2pa.sess",
        format!(
            "start host={host_short} rec={rec_label} targets=[{}]",
            fmt_targets(&targets)
        ),
    );
    send_status(
        events_tx,
        &spec.source_id,
        "Opening direct-only P2P(A) streams…",
        repaint,
    );
    while !stop.load(Ordering::Relaxed) {
        if client.is_closed() {
            diag::log(
                "p2pa.sess",
                format!("worker_closed host={host_short} rec={rec_label} feeds={}", feeds.len()),
            );
            return Err("P2P(A) worker stopped.".into());
        }
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                SessionCommand::Stop => {
                    diag::log(
                        "p2pa.sess",
                        format!("cmd_stop host={host_short} rec={rec_label} feeds={}", feeds.len()),
                    );
                    return Ok(());
                }
                SessionCommand::Restart(key) => {
                    let had_feed = feeds.remove(&key).is_some();
                    diag::log(
                        "p2pa.sess",
                        format!(
                            "cmd_restart host={host_short} rec={rec_label} ch={} q={} had_feed={had_feed}",
                            key.0, key.1
                        ),
                    );
                    if had_feed {
                        last_closed.insert(key.0, Instant::now());
                        batch.retain(|k| *k != key);
                        fail_counts.insert(key, 1);
                        retry.insert(key, Some(Instant::now() + A_REOPEN_COOLDOWN));
                    } else {
                        fail_counts.remove(&key);
                        retry.remove(&key);
                    }
                }
                SessionCommand::SetChannels(channels) => {
                    let next = dedup_channels(channels);
                    if next == targets {
                        continue;
                    }
                    // Reordering for a maximized tile leaves the startup sample intact.
                    if targets.len() != next.len() || next.iter().any(|k| !targets.contains(k)) {
                        batch = next
                            .iter()
                            .copied()
                            .filter(|k| !feeds.contains_key(k) && !retry.contains_key(k))
                            .collect();
                    }
                    targets = next;
                    *desired.lock().unwrap() = targets.clone();
                    diag::log(
                        "p2pa.sess",
                        format!(
                            "targets host={host_short} rec={rec_label} targets=[{}] feeds={}",
                            fmt_targets(&targets),
                            feeds.len()
                        ),
                    );
                }
            }
        }
        let now = Instant::now();
        feeds.retain(|key, _| {
            let keep = targets.contains(key);
            if !keep {
                last_closed.insert(key.0, now);
            }
            keep
        });
        retry.retain(|key, _| targets.contains(key));
        fail_counts.retain(|key, _| targets.contains(key));
        last_closed.retain(|_, at| now.saturating_duration_since(*at) < A_REOPEN_COOLDOWN);
        // Only fresh multi-camera opens count. A cancelled page or a
        // successful retry must not shorten the next startup interval.
        if batch.len() >= 2 {
            let now = Instant::now();
            let mut complete = true;
            let mut slow = false;
            for key in &batch {
                let Some(feed) = feeds.get(key) else {
                    complete = false;
                    continue;
                };
                let first = feed.first_packet.get().copied();
                if feed.worker.is_finished()
                    || first.unwrap_or(now).duration_since(feed.opened) >= feed.slow_after
                {
                    slow = true;
                    break;
                }
                complete &= first.is_some();
            }
            if slow || complete {
                recorder.observe_startup(!slow);
                batch.clear();
            }
        }
        let interval = recorder.open_interval();
        let auto_reconnect = reconnect.load(Ordering::Acquire);
        if auto_reconnect {
            retry.retain(|_, deadline| deadline.is_some());
        } else {
            for deadline in retry.values_mut() {
                *deadline = None;
            }
        }
        // First pass: check active streams for health/completion and clear
        // backoff counters once a channel has produced decoded video.
        for &key @ (ch, quality) in &targets {
            if let Some(stream) = feeds.get(&key) {
                let now = Instant::now();
                let last_dec_at = *stream.last_decoded.lock().unwrap();
                let decoded_once = last_dec_at.is_some();
                if decoded_once {
                    fail_counts.remove(&key);
                }
                let overdue = decode_overdue(
                    &stream.first_packet,
                    &stream.last_decoded,
                    now,
                    auto_reconnect,
                );
                if !stream.worker.is_finished() && !overdue {
                    continue;
                }
                let last_pkt_at = *stream.last_packet_at.lock().unwrap();
                let had_recent_packet = last_pkt_at
                    .is_some_and(|at| now.saturating_duration_since(at) < A_DECODE_TIMEOUT);
                if overdue {
                    let first_pkt_ago = stream
                        .first_packet
                        .get()
                        .map(|t| now.saturating_duration_since(*t).as_millis() as i64)
                        .unwrap_or(-1);
                    let last_pkt_ago = last_pkt_at
                        .map(|t| now.saturating_duration_since(t).as_millis() as i64)
                        .unwrap_or(-1);
                    let last_dec_ago = last_dec_at
                        .map(|t| now.saturating_duration_since(t).as_millis() as i64)
                        .unwrap_or(-1);
                    diag::log(
                        "p2pa.ch",
                        format!(
                            "decode_overdue host={host_short} rec={rec_label} ch={ch} q={quality} decoded_once={decoded_once} recent_pkt={had_recent_packet} first_pkt_ms={first_pkt_ago} last_pkt_ms={last_pkt_ago} last_dec_ms={last_dec_ago}"
                        ),
                    );
                    let msg = if had_recent_packet {
                        format!("P2P(A) · Channel {ch} received packets but no video.")
                    } else {
                        format!("P2P(A) · Channel {ch} stalled.")
                    };
                    had_channel_error.store(true, Ordering::Release);
                    send_status(events_tx, &spec.source_id, msg, repaint);
                }
                // A rejected channel is local to this slot. Preserve other live feeds.
                feeds.remove(&key);
                last_closed.insert(ch, now);
                client.observe_stream_failure(&spec.device_sn, ch, had_recent_packet);
                if client.is_closed() {
                    diag::log(
                        "p2pa.sess",
                        format!("worker_closed_after_fail host={host_short} rec={rec_label} ch={ch}"),
                    );
                    return Err("P2P(A) worker stopped.".into());
                }
                if !auto_reconnect && targets.len() == 1 {
                    return Err(format!("P2P(A) channel {ch} closed."));
                }
                let count = fail_counts.entry(key).or_insert(0);
                *count = count.saturating_add(1);
                let delay = a_retry_delay(*count);
                diag::log(
                    "p2pa.ch",
                    format!(
                        "retry_sched host={host_short} rec={rec_label} ch={ch} q={quality} fails={count} delay_s={} auto={auto_reconnect}",
                        delay.as_secs()
                    ),
                );
                retry.insert(key, auto_reconnect.then(|| now + delay));
            }
        }
        // Second pass: open fresh channels before retrying repeatedly-failed
        // cameras so offline ports never starve healthy foreground tiles.
        let ordered_opens: Vec<(u16, u8)> = targets
            .iter()
            .copied()
            .filter(|k| !feeds.contains_key(k) && fail_counts.get(k).copied().unwrap_or(0) == 0)
            .chain(
                targets
                    .iter()
                    .copied()
                    .filter(|k| !feeds.contains_key(k) && fail_counts.get(k).copied().unwrap_or(0) > 0),
            )
            .collect();
        for key @ (ch, quality) in ordered_opens {
            let now = Instant::now();
            let warming_up = feeds.len() == 1 && !receiving.load(Ordering::Acquire);
            if client.switch_until().is_some_and(|until| now < until)
                || !can_open_a(now, last_open, warming_up, interval)
                || last_closed
                    .get(&ch)
                    .is_some_and(|at| now.saturating_duration_since(*at) < A_REOPEN_COOLDOWN)
                || stop.load(Ordering::Acquire)
                || retry
                    .get(&key)
                    .is_some_and(|deadline| deadline.is_none_or(|t| t > now))
            {
                continue;
            }
            if !client.try_reserve_open(crate::p2pa::WORKER_OPEN_GAP) {
                break;
            }
            retry.remove(&key);
            let opened = Instant::now();
            let attempt = fail_counts.get(&key).copied().unwrap_or(0) + 1;
            let crate::p2pa::Feed { subscription, rx } =
                match client.play(&spec.device_sn, ch, quality) {
                    Ok(feed) => feed,
                    Err(e) => {
                        diag::log(
                            "p2pa.ch",
                            format!(
                                "play_err host={host_short} rec={rec_label} ch={ch} q={quality} try={attempt} err={e}"
                            ),
                        );
                        return Err(e);
                    }
                };
            last_open = Some(Instant::now());
            diag::log(
                "p2pa.ch",
                format!(
                    "open host={host_short} rec={rec_label} ch={ch} q={quality} try={attempt} feeds={} interval_ms={} warm={warming_up}",
                    feeds.len() + 1,
                    interval.as_millis()
                ),
            );
            let first_packet = Arc::new(OnceLock::new());
            let first = first_packet.clone();
            let last_packet_at = Arc::new(Mutex::new(None));
            let packet_at = last_packet_at.clone();
            let last_decoded = Arc::new(Mutex::new(None));
            let decoded_at = last_decoded.clone();
            let receiving = receiving.clone();
            let first_try = attempt == 1;
            let sid = spec.source_id.clone();
            let tx = events_tx.clone();
            let rp = repaint.clone();
            let active = active.clone();
            let had_error = had_channel_error.clone();
            let worker_error = had_channel_error.clone();
            let cancelled = Arc::new(AtomicBool::new(false));
            let done = cancelled.clone();
            let log_host = host_short.clone();
            let log_rec = rec_label.clone();
            let frame_host = host_short.clone();
            let frame_rec = rec_label.clone();
            let worker_client = client.clone();
            let pkt_count_shared = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let frame_pkt_count = pkt_count_shared.clone();
            let frame_first_pkt = first_packet.clone();
            let frame_count_shared = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let dec_frame_count = frame_count_shared.clone();
            let worker = thread::spawn(move || {
                let frame_tx = tx.clone();
                let frame_sid = sid.clone();
                let frame_rp = rp.clone();
                let frame_done = done.clone();
                let output = VideoOutput::new(&frame_sid, ch, &frame_done);
                let mut decoder = StreamDecoder::new(Arc::new(move |frame| {
                    if frame_done.load(Ordering::Acquire) {
                        return;
                    }
                    let now = Instant::now();
                    dec_frame_count.fetch_add(1, Ordering::Relaxed);
                    let first_decoded = decoded_at
                        .lock()
                        .unwrap()
                        .replace(now)
                        .is_none();
                    if first_decoded {
                        let from_open = now.saturating_duration_since(opened).as_millis();
                        let from_pkt = frame_first_pkt
                            .get()
                            .map(|t| now.saturating_duration_since(*t).as_millis() as i64)
                            .unwrap_or(-1);
                        diag::log(
                            "p2pa.ch",
                            format!(
                                "first_frame host={frame_host} rec={frame_rec} ch={ch} q={quality} from_open_ms={from_open} from_pkt_ms={from_pkt} size={}x{} pkts={}",
                                frame.width,
                                frame.height,
                                frame_pkt_count.load(Ordering::Relaxed)
                            ),
                        );
                    }
                    if !active.swap(true, Ordering::AcqRel) {
                        let _ = frame_tx.send(SessionEvent::Transport {
                            source_id: frame_sid.clone(),
                            mode: TransportMode::Direct,
                        });
                        had_error.store(false, Ordering::Release);
                        send_status(&frame_tx, &frame_sid, "P2P(A) · Direct only", &frame_rp);
                    } else if first_decoded && had_error.swap(false, Ordering::AcqRel) {
                        send_status(&frame_tx, &frame_sid, "P2P(A) · Direct only", &frame_rp);
                    }
                    output.send(&frame_tx, frame);
                    frame_rp();
                }));
                let mut codec = crate::decoder::CODEC_H264;
                let start_timeout = if !auto_reconnect {
                    A_IDLE_TIMEOUT
                } else if first_try {
                    A_START_TIMEOUT
                } else {
                    A_RETRY_START_TIMEOUT
                };
                // Wait for the bridge's StartPlay ACK before starting the
                // direct P2P hole-punch timeout so queued RPCs cannot cut it short.
                let mut timeout = A_ACK_TIMEOUT;
                let mut acked_at: Option<Instant> = None;
                let mut pkt_bytes: u64 = 0;
                let mut first_head = String::new();
                loop {
                    let event = rx.recv_timeout(timeout);
                    if done.load(Ordering::Acquire) {
                        return;
                    }
                    let result = match event {
                        Ok(crate::p2pa::FeedEvent::Acked) => {
                            let now = Instant::now();
                            acked_at = Some(now);
                            if first.get().is_none() {
                                timeout = start_timeout;
                            }
                            diag::log(
                                "p2pa.ch",
                                format!(
                                    "ack host={log_host} rec={log_rec} ch={ch} q={quality} ack_ms={} start_to_s={}",
                                    now.saturating_duration_since(opened).as_millis(),
                                    start_timeout.as_secs()
                                ),
                            );
                            continue;
                        }
                        Ok(crate::p2pa::FeedEvent::Packet(data)) => {
                            let now = Instant::now();
                            let pkts = pkt_count_shared.fetch_add(1, Ordering::Relaxed) + 1;
                            pkt_bytes = pkt_bytes.saturating_add(data.len() as u64);
                            let prev_codec = codec;
                            codec = crate::sdk_p2p::detect_codec_from_annexb(&data, codec);
                            let mut is_first = false;
                            first.get_or_init(|| {
                                is_first = true;
                                receiving.store(true, Ordering::Release);
                                now
                            });
                            if is_first {
                                first_head = diag::hex_head(&data);
                                let from_open = now.saturating_duration_since(opened).as_millis();
                                let from_ack = acked_at
                                    .map(|t| now.saturating_duration_since(t).as_millis() as i64)
                                    .unwrap_or(-1);
                                diag::log(
                                    "p2pa.ch",
                                    format!(
                                        "first_pkt host={log_host} rec={log_rec} ch={ch} q={quality} from_open_ms={from_open} from_ack_ms={from_ack} len={} codec={} head={first_head}",
                                        data.len(),
                                        codec_name(codec)
                                    ),
                                );
                            } else if codec != prev_codec {
                                diag::log(
                                    "p2pa.ch",
                                    format!(
                                        "codec_change host={log_host} rec={log_rec} ch={ch} q={quality} {}->{} pkt={pkts}",
                                        codec_name(prev_codec),
                                        codec_name(codec)
                                    ),
                                );
                            }
                            *packet_at.lock().unwrap() = Some(now);
                            timeout = A_IDLE_TIMEOUT;
                            decoder.push_packet(codec, &data).map_err(|err| {
                                diag::log(
                                    "p2pa.ch",
                                    format!(
                                        "decoder_err host={log_host} rec={log_rec} ch={ch} q={quality} pkts={pkts} bytes={pkt_bytes} frames={} codec={} head={first_head} err={err}",
                                        frame_count_shared.load(Ordering::Relaxed),
                                        codec_name(codec)
                                    ),
                                );
                                err
                            })
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            let pkts = pkt_count_shared.load(Ordering::Relaxed);
                            let frames = frame_count_shared.load(Ordering::Relaxed);
                            let kind = if acked_at.is_none() && pkts == 0 {
                                "ack_timeout"
                            } else if pkts == 0 {
                                "direct_timeout"
                            } else {
                                "idle_timeout"
                            };
                            diag::log(
                                "p2pa.ch",
                                format!(
                                    "{kind} host={log_host} rec={log_rec} ch={ch} q={quality} to_s={} elapsed_ms={} pkts={pkts} bytes={pkt_bytes} frames={frames} codec={}",
                                    timeout.as_secs(),
                                    opened.elapsed().as_millis(),
                                    codec_name(codec)
                                ),
                            );
                            Err(format!("P2P(A) · Channel {ch} unavailable."))
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            let pkts = pkt_count_shared.load(Ordering::Relaxed);
                            let frames = frame_count_shared.load(Ordering::Relaxed);
                            diag::log(
                                "p2pa.ch",
                                format!(
                                    "feed_closed host={log_host} rec={log_rec} ch={ch} q={quality} acked={} worker_closed={} elapsed_ms={} pkts={pkts} frames={frames}",
                                    acked_at.is_some(),
                                    worker_client.is_closed(),
                                    opened.elapsed().as_millis()
                                ),
                            );
                            Err(format!("P2P(A) · Channel {ch} unavailable."))
                        }
                    };
                    if let Err(reason) = result {
                        worker_error.store(true, Ordering::Release);
                        send_status(&tx, &sid, reason, &rp);
                        return;
                    }
                }
            });
            feeds.insert(
                key,
                AStream {
                    _subscription: subscription,
                    opened,
                    slow_after: if feeds.is_empty() {
                        A_LEAD_SLOW
                    } else {
                        A_WARMUP_LIMIT
                    },
                    first_packet,
                    last_packet_at,
                    last_decoded,
                    cancelled,
                    worker,
                },
            );
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

fn run_lan_attempt(
    spec: &SourceSpec,
    desired: &Arc<Mutex<Vec<(u16, u8)>>>,
    cmd_rx: &mpsc::Receiver<SessionCommand>,
    stop: &Arc<AtomicBool>,
    events_tx: &SessionSender,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    if spec.host.trim().is_empty() {
        return Err("Missing LAN recorder host.".into());
    }
    send_status(
        events_tx,
        &spec.source_id,
        format!("Connecting to {}:{}…", spec.host, spec.port),
        repaint,
    );
    let sdk = NetSdk::global()?;
    let logon_id = sdk.logon(&spec.host, spec.port, &spec.username, &spec.password)?;

    let mut logon_ok = false;
    for _ in 0..30 {
        if stop.load(Ordering::Relaxed) {
            sdk.logoff(logon_id);
            return Ok(());
        }
        let st = sdk.logon_status(logon_id);
        if st == LOGON_SUCCESS {
            logon_ok = true;
            break;
        }
        if st != LOGON_ING && st != LOGON_RETRY && st != LOGON_DSMING {
            break;
        }
        thread::sleep(Duration::from_millis(500));
    }
    if !logon_ok {
        sdk.logoff(logon_id);
        return Err(format!(
            "LAN recorder logon failed ({}:{}).",
            spec.host, spec.port
        ));
    }

    if !permitted(true, true, false, true, true, false, false) {
        sdk.logoff(logon_id);
        return Err("LAN stream blocked by policy.".into());
    }

    if let Some(count) = sdk.channel_count(logon_id) {
        let _ = events_tx.send(SessionEvent::ChannelCount {
            source_id: spec.source_id.clone(),
            count,
        });
    }
    let _ = events_tx.send(SessionEvent::Transport {
        source_id: spec.source_id.clone(),
        mode: TransportMode::Direct,
    });
    send_status(
        events_tx,
        &spec.source_id,
        format!(
            "LAN connected ({}:{}). Opening streams…",
            spec.host, spec.port
        ),
        repaint,
    );

    let (pkt_tx, pkt_rx) = mpsc::sync_channel::<RawVideoPacket>(256);
    let mut open_streams: HashMap<(u16, u8), (u32, usize)> = HashMap::new();
    let mut decoders: HashMap<u16, StreamDecoder> = HashMap::new();

    let sync_channels = |open: &mut HashMap<(u16, u8), (u32, usize)>, target_list: &[(u16, u8)]| {
        let target: HashSet<(u16, u8)> = target_list.iter().copied().collect();
        let to_close: Vec<(u16, u8)> = open
            .keys()
            .copied()
            .filter(|k| !target.contains(k))
            .collect();
        for k in to_close {
            if let Some((recv_id, tok)) = open.remove(&k) {
                sdk.close_channel(recv_id, tok);
            }
        }
        for &(ch, st) in target_list {
            if !open.contains_key(&(ch, st)) {
                if let Ok((recv_id, tok)) = sdk.open_channel(logon_id, ch, st, pkt_tx.clone()) {
                    open.insert((ch, st), (recv_id, tok));
                }
            }
        }
    };

    if let Ok(list) = desired.lock() {
        sync_channels(&mut open_streams, &list);
    }

    let mut status_check = Instant::now();
    let mut result = Ok(());

    while !stop.load(Ordering::Relaxed) {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                SessionCommand::SetChannels(chs) => {
                    let clean = dedup_channels(chs);
                    if let Ok(mut g) = desired.lock() {
                        *g = clean.clone();
                    }
                    decoders.retain(|ch, _| {
                        clean
                            .iter()
                            .any(|key| key.0 == *ch && open_streams.contains_key(key))
                    });
                    sync_channels(&mut open_streams, &clean);
                }
                SessionCommand::Restart(key) => {
                    let list = desired.lock().unwrap().clone();
                    if list.contains(&key) {
                        decoders.remove(&key.0);
                        if let Some((id, token)) = open_streams.remove(&key) {
                            sdk.close_channel(id, token);
                        }
                        sync_channels(&mut open_streams, &list);
                    }
                }
                SessionCommand::Stop => {
                    stop.store(true, Ordering::Relaxed);
                }
            }
        }

        if status_check.elapsed() > Duration::from_secs(2) {
            status_check = Instant::now();
            if sdk.logon_status(logon_id) != LOGON_SUCCESS {
                result = Err("LAN recorder connection lost.".into());
                break;
            }
        }

        match pkt_rx.recv_timeout(Duration::from_millis(80)) {
            Ok(pkt) => {
                if !open_streams.keys().any(|(ch, _)| *ch == pkt.channel) {
                    continue;
                }
                let dec = decoders.entry(pkt.channel).or_insert_with(|| {
                    let output = VideoOutput::new(&spec.source_id, pkt.channel, stop);
                    let tx = events_tx.clone();
                    let rp = repaint.clone();
                    StreamDecoder::new(Arc::new(move |frame| {
                        output.send(&tx, frame);
                        rp();
                    }))
                });
                if let Err(e) = dec.push_packet(pkt.codec, &pkt.data) {
                    send_status(events_tx, &spec.source_id, e, repaint);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    decoders.clear();
    for (_, (recv_id, tok)) in open_streams.drain() {
        sdk.close_channel(recv_id, tok);
    }
    sdk.logoff(logon_id);
    result
}

fn run_easylive_attempt(
    spec: &SourceSpec,
    desired: &Arc<Mutex<Vec<(u16, u8)>>>,
    cmd_rx: &mpsc::Receiver<SessionCommand>,
    allow_relay: bool,
    stop: &Arc<AtomicBool>,
    events_tx: &SessionSender,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let account = spec
        .cloud_account
        .as_ref()
        .ok_or_else(|| "Sign in to EasyLive first.".to_string())?;
    if !account.authenticated() {
        return Err("EasyLive session is not authenticated.".into());
    }
    let sn = spec.device_sn.trim();
    if sn.is_empty() {
        return Err("Missing EasyLive device serial number.".into());
    }
    if account.relay_web.is_empty() {
        return Err("EasyLive account has no P2P broker endpoint.".into());
    }

    let el_client = EasyLiveClient::default();
    if !account.mqtt_web.is_empty() {
        send_status(
            events_tx,
            &spec.source_id,
            format!("Checking {sn} status on EasyLive…"),
            repaint,
        );
        let online = el_client.device_online(account, sn)?;
        if !online {
            return Err(format!("Recorder {sn} is offline in EasyLive."));
        }
    }
    if stop.load(Ordering::Relaxed) {
        return Ok(());
    }

    send_status(
        events_tx,
        &spec.source_id,
        format!("Opening signaling broker for {sn}…"),
        repaint,
    );
    let ws_url = broker_ws_url(&account.relay_web, sn, &account.client_uuid);
    let mut broker =
        BrokerWebSocket::connect(&ws_url, &account.country.abbr, Duration::from_secs(10))?;

    let (mut p2p, p2p_rx) =
        P2pClient::new(&account.client_uuid, sn, allow_relay, &spec.decrypt_key)?;

    let hole_deadline = Instant::now() + Duration::from_secs(18);
    let mut p2p_session = String::new();
    let mut broker_off = false;
    let mut started = false;
    let mut relay_mode = false;
    let mut relay_seen = false;
    let mut peer_connected = false;
    let mut open_channels: HashSet<(u16, u8)> = HashSet::new();
    let mut decoders: HashMap<u16, StreamDecoder> = HashMap::new();

    let apply_diff = |p2p: &mut P2pClient,
                      open: &mut HashSet<(u16, u8)>,
                      target_list: &[(u16, u8)],
                      is_relay: bool|
     -> Result<(), String> {
        let target: HashSet<(u16, u8)> = target_list.iter().copied().collect();
        let to_close: Vec<(u16, u8)> = open
            .iter()
            .copied()
            .filter(|k| !target.contains(k))
            .collect();
        for (ch, st) in to_close {
            p2p.close_stream(ch, st);
            open.remove(&(ch, st));
        }
        let to_open: Vec<(u16, u8)> = target_list
            .iter()
            .copied()
            .filter(|k| !open.contains(k))
            .collect();
        if to_open.is_empty() {
            return Ok(());
        }
        if is_relay {
            let urls = el_client.get_relay_urls(account, sn, &to_open, false)?;
            for (ch, st) in to_open {
                if let Some(url) = urls.get(&(ch, st)) {
                    if p2p.open_relay_stream(ch, st, url).is_ok() {
                        open.insert((ch, st));
                    }
                }
            }
        } else {
            for (ch, st) in to_open {
                if p2p.open_direct_stream(ch, st).is_ok() {
                    open.insert((ch, st));
                }
            }
        }
        Ok(())
    };

    let switch_to_relay = |p2p: &mut P2pClient,
                           broker: &mut BrokerWebSocket,
                           broker_off: &mut bool,
                           open: &mut HashSet<(u16, u8)>,
                           reason: &str|
     -> Result<(), String> {
        if !broker.closed {
            let _ = broker.send_json(&json!({
                "method": "finishP2P",
                "param": {"result": 0, "useProxy": if allow_relay { 1 } else { 0 }}
            }));
            broker.close();
        }
        *broker_off = true;
        if !allow_relay {
            return Err(reason.to_string());
        }
        if !permitted(
            false,
            account.authenticated(),
            false,
            *broker_off,
            true,
            true,
            true,
        ) {
            return Err("Cloud relay blocked by policy.".into());
        }
        send_status(
            events_tx,
            &spec.source_id,
            format!("Direct P2P blocked by NAT — switching {sn} to cloud relay…"),
            repaint,
        );
        let _ = events_tx.send(SessionEvent::Transport {
            source_id: spec.source_id.clone(),
            mode: TransportMode::Relay,
        });
        let list = desired
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|_| vec![(1, 1)]);
        apply_diff(p2p, open, &list, true)?;
        if open.is_empty() {
            return Err("Cloud relay returned no usable endpoints.".into());
        }
        Ok(())
    };

    while !stop.load(Ordering::Relaxed) {
        // 1. Handle dynamic channel / stop commands from UI
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                SessionCommand::SetChannels(chs) => {
                    let clean = dedup_channels(chs);
                    if let Ok(mut g) = desired.lock() {
                        *g = clean.clone();
                    }
                    if started {
                        // Retire FFmpeg workers for channels that left both pages.
                        decoders.retain(|ch, _| {
                            clean
                                .iter()
                                .any(|key| key.0 == *ch && open_channels.contains(key))
                        });
                        let _ = apply_diff(&mut p2p, &mut open_channels, &clean, relay_mode);
                    }
                }
                SessionCommand::Restart(key) => {
                    let list = desired.lock().unwrap().clone();
                    if started && list.contains(&key) {
                        decoders.remove(&key.0);
                        if open_channels.remove(&key) {
                            p2p.close_stream(key.0, key.1);
                        }
                        let _ = apply_diff(&mut p2p, &mut open_channels, &list, relay_mode);
                    }
                }
                SessionCommand::Stop => {
                    stop.store(true, Ordering::Relaxed);
                }
            }
        }

        // 2. While waiting for direct hole-punch, poll broker WebSocket
        if !started && !broker_off {
            if Instant::now() > hole_deadline {
                switch_to_relay(
                    &mut p2p,
                    &mut broker,
                    &mut broker_off,
                    &mut open_channels,
                    "Direct P2P hole punch timed out. No relay was used.",
                )?;
                started = true;
                relay_mode = true;
                relay_seen = true;
                continue;
            }
            match broker.recv_text(Duration::from_millis(60)) {
                Ok(Some(text)) => {
                    if let Ok(msg) = serde_json::from_str::<Value>(&text) {
                        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
                        let param = msg.get("param").cloned().unwrap_or_else(|| json!({}));
                        if method == "startP2P" {
                            let s = param
                                .get("session")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            let t = param
                                .get("token")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            if s.is_empty() || t.is_empty() {
                                switch_to_relay(
                                    &mut p2p,
                                    &mut broker,
                                    &mut broker_off,
                                    &mut open_channels,
                                    "EasyLive broker sent incomplete P2P credentials.",
                                )?;
                                started = true;
                                relay_mode = true;
                                relay_seen = true;
                                continue;
                            }
                            p2p_session = s.clone();
                            send_status(
                                events_tx,
                                &spec.source_id,
                                format!("Hole-punching direct P2P to {sn}…"),
                                repaint,
                            );
                            if let Some(nats) = param.get("natserver").and_then(Value::as_array) {
                                for nat in nats {
                                    let ip =
                                        nat.get("ip").and_then(Value::as_str).unwrap_or("").trim();
                                    let port =
                                        nat.get("port").and_then(Value::as_u64).unwrap_or(0) as u16;
                                    if !ip.is_empty() && port > 0 {
                                        p2p.add_nat_server(ip, port);
                                    }
                                }
                            }
                            p2p.connect(&s, &t)?;
                        } else if method == "p2pMessage" {
                            if let Some(desc) = param.get("description").and_then(Value::as_str) {
                                if !desc.is_empty() {
                                    p2p.incoming_msg(desc.as_bytes());
                                }
                            }
                        }
                    }
                }
                Ok(None) => {}
                Err(_) => {
                    switch_to_relay(
                        &mut p2p,
                        &mut broker,
                        &mut broker_off,
                        &mut open_channels,
                        "EasyLive broker closed before direct P2P connected.",
                    )?;
                    started = true;
                    relay_mode = true;
                    relay_seen = true;
                    continue;
                }
            }
        }

        // 3. Process P2P events & video packets
        let poll_ms = if started { 60 } else { 30 };
        match p2p_rx.recv_timeout(Duration::from_millis(poll_ms)) {
            Ok(P2pEvent::SendMsg(raw)) => {
                if !broker.closed {
                    let payload = String::from_utf8_lossy(&raw).into_owned();
                    let _ = broker.send_json(&json!({
                        "method": "p2pMessage",
                        "param": {"description": payload, "session": p2p_session}
                    }));
                }
            }
            Ok(P2pEvent::Connected) if !started => {
                peer_connected = true;
                if !broker.closed {
                    let _ = broker.send_json(&json!({
                        "method": "finishP2P",
                        "param": {"result": 1, "useProxy": 0}
                    }));
                    broker.close();
                }
                broker_off = true;
                if !permitted(
                    false,
                    account.authenticated(),
                    peer_connected,
                    broker_off,
                    true,
                    relay_seen,
                    allow_relay,
                ) {
                    return Err("Direct P2P link unavailable. Video blocked.".into());
                }
                let _ = events_tx.send(SessionEvent::Transport {
                    source_id: spec.source_id.clone(),
                    mode: TransportMode::Direct,
                });
                send_status(
                    events_tx,
                    &spec.source_id,
                    format!("Direct P2P connected ({sn}). Opening streams…"),
                    repaint,
                );
                let list = desired
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_else(|_| vec![(1, 1)]);
                apply_diff(&mut p2p, &mut open_channels, &list, false)?;
                started = true;
            }
            Ok(P2pEvent::StreamHole) => {
                if !relay_seen {
                    let _ = events_tx.send(SessionEvent::Transport {
                        source_id: spec.source_id.clone(),
                        mode: TransportMode::Direct,
                    });
                }
            }
            Ok(P2pEvent::StreamRelay) => {
                relay_seen = true;
                if !allow_relay {
                    return Err("Cloud relay detected. Video blocked by direct-only policy.".into());
                }
                let _ = events_tx.send(SessionEvent::Transport {
                    source_id: spec.source_id.clone(),
                    mode: TransportMode::Relay,
                });
            }
            Ok(P2pEvent::CmdError) => {
                if !started {
                    switch_to_relay(
                        &mut p2p,
                        &mut broker,
                        &mut broker_off,
                        &mut open_channels,
                        "Direct P2P hole punch failed. No relay was used.",
                    )?;
                    started = true;
                    relay_mode = true;
                    relay_seen = true;
                } else {
                    return Err("P2P connection lost.".into());
                }
            }
            Ok(P2pEvent::Frame(pkt)) => {
                if !started || !open_channels.iter().any(|(ch, _)| *ch == pkt.channel) {
                    continue;
                }
                if !allow_relay && (!peer_connected || !broker_off || relay_seen) {
                    return Err("Direct P2P policy violated. Video stopped.".into());
                }
                let dec = decoders.entry(pkt.channel).or_insert_with(|| {
                    let output = VideoOutput::new(&spec.source_id, pkt.channel, stop);
                    let tx = events_tx.clone();
                    let rp = repaint.clone();
                    StreamDecoder::new(Arc::new(move |frame| {
                        output.send(&tx, frame);
                        rp();
                    }))
                });
                if let Err(e) = dec.push_packet(pkt.codec, &pkt.data) {
                    send_status(events_tx, &spec.source_id, e, repaint);
                }
            }
            Ok(P2pEvent::Connected) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    decoders.clear();
    broker.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p2pa_retry_delay_backs_off_exponentially_to_cap() {
        assert_eq!(a_retry_delay(1), Duration::from_secs(1));
        assert_eq!(a_retry_delay(2), Duration::from_secs(2));
        assert_eq!(a_retry_delay(3), Duration::from_secs(4));
        assert_eq!(a_retry_delay(4), Duration::from_secs(8));
        assert_eq!(a_retry_delay(5), Duration::from_secs(15));
        assert_eq!(a_retry_delay(10), Duration::from_secs(15));
    }

    #[test]
    fn continuous_undecodable_packets_cannot_postpone_first_frame_deadline() {
        let first = OnceLock::new();
        let start = Instant::now();
        let last_decoded = Mutex::new(None);
        assert!(!decode_overdue(
            &first,
            &last_decoded,
            start + A_DECODE_TIMEOUT,
            true
        ));
        let limit = A_DECODE_TIMEOUT.as_secs();
        for second in 0..=(limit + 1) {
            let now = start + Duration::from_secs(second);
            first.get_or_init(|| now);
            assert_eq!(
                decode_overdue(&first, &last_decoded, now, true),
                second >= limit
            );
        }
        assert!(!decode_overdue(
            &first,
            &last_decoded,
            start + Duration::from_secs(A_MANUAL_DECODE_TIMEOUT.as_secs() - 1),
            false
        ));
        assert!(decode_overdue(
            &first,
            &last_decoded,
            start + A_MANUAL_DECODE_TIMEOUT,
            false
        ));
        let decoded_at = start + Duration::from_secs(limit);
        *last_decoded.lock().unwrap() = Some(decoded_at);
        assert!(!decode_overdue(
            &first,
            &last_decoded,
            decoded_at + Duration::from_secs(limit - 1),
            true
        ));
        assert!(decode_overdue(
            &first,
            &last_decoded,
            decoded_at + A_DECODE_TIMEOUT,
            true
        ));
        assert!(!decode_overdue(
            &first,
            &last_decoded,
            decoded_at + A_MANUAL_DECODE_TIMEOUT,
            false
        ));
    }

    #[test]
    fn decoded_backlog_is_bounded_and_cancelled_frames_expire() {
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let tx = SessionSender {
            tx,
            token: stop.clone(),
        };
        let out = VideoOutput::new("test", 1, &stop);
        for _ in 0..100 {
            out.send(
                &tx,
                DecodedFrame {
                    width: 1,
                    height: 1,
                    rgba: vec![1; 4],
                },
            );
        }
        let frames = rx.try_iter().collect::<Vec<_>>();
        assert_eq!(frames.len(), 3);
        stop.store(true, Ordering::Release);
        assert!(frames
            .iter()
            .all(|e| matches!(e,AppEvent::Playback(_,SessionEvent::Frame{delivery:Some(d),..}) if !d.valid())));
    }

    #[test]
    fn a_grid_opens_first_immediately_then_waits_for_video_or_timeout() {
        let start = Instant::now();
        let fast = Duration::from_millis(150);
        let slow = Duration::from_millis(300);
        assert!(can_open_a(start, None, false, slow));
        let last = Some(start);
        assert!(!can_open_a(
            start + Duration::from_millis(149),
            last,
            false,
            fast
        ));
        assert!(can_open_a(start + fast, last, false, fast));
        assert!(!can_open_a(start + fast, last, false, slow));
        assert!(can_open_a(start + slow, last, false, slow));
        assert!(!can_open_a(start + slow, last, true, fast));
        assert!(can_open_a(start + A_WARMUP_LIMIT, last, true, slow));
    }

    #[test]
    fn dedup_channels_preserves_order_and_defaults_empty() {
        assert_eq!(
            dedup_channels(vec![(2, 1), (1, 0), (2, 1), (0, 1), (3, 1)]),
            vec![(2, 1), (1, 0), (3, 1)]
        );
        assert_eq!(dedup_channels(vec![]), vec![(1, 1)]);
        assert_eq!(dedup_channels(vec![(0, 0)]), vec![(1, 1)]);
    }

    #[test]
    fn source_spec_channel_name_resolution() {
        let spec = SourceSpec {
            source_id: "s1".into(),
            name: "NVR".into(),
            kind: SourceKind::Lan,
            host: "192.168.1.100".into(),
            port: 3000,
            username: "viewer".into(),
            password: String::new(),
            url: String::new(),
            a_client: None,
            cloud_account: None,
            device_sn: String::new(),
            decrypt_key: String::new(),
            channels: vec![(1, "Gate".into()), (4, "Warehouse".into())],
        };
        assert_eq!(spec.channel_name(1), "Gate");
        assert_eq!(spec.channel_name(4), "Warehouse");
        assert_eq!(spec.channel_name(9), "Channel 09");
    }

    #[test]
    fn session_stops_cleanly_on_invalid_rtsp_without_reconnect() {
        let (tx, rx) = mpsc::channel();
        let spec = SourceSpec {
            source_id: "rtsp-bad".into(),
            name: "Bad RTSP".into(),
            kind: SourceKind::Rtsp,
            host: String::new(),
            port: 0,
            username: String::new(),
            password: String::new(),
            url: String::new(), // empty URL fails immediately
            a_client: None,
            cloud_account: None,
            device_sn: String::new(),
            decrypt_key: String::new(),
            channels: vec![(1, "Stream 01".into())],
        };
        let mut handle =
            spawn_source_session(spec, vec![(1, 1)], false, false, tx, Arc::new(|| {}));
        let ev = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let AppEvent::Playback(token, ev) = ev else {
            panic!()
        };
        assert!(handle.owns(&token));
        match ev {
            SessionEvent::Stopped { source_id, message } => {
                assert_eq!(source_id, "rtsp-bad");
                assert!(message.contains("URL"));
            }
            _ => panic!("expected immediate SessionEvent::Stopped"),
        }
        handle.stop();
    }

    #[test]
    fn session_rtsp_streams_real_video_frames_end_to_end() {
        use crate::decoder::{find_ffmpeg, DecodedFrame};
        use crate::recorder::Mp4Recorder;
        use std::sync::atomic::AtomicUsize;
        if find_ffmpeg().is_none() {
            return;
        }
        let mp4_path = std::env::temp_dir().join("channel_one_session_e2e.mp4");
        let _ = std::fs::remove_file(&mp4_path);
        let rec = Mp4Recorder::new(mp4_path.clone());
        for i in 0..8u8 {
            rec.write_frame(&DecodedFrame {
                width: 128,
                height: 96,
                rgba: vec![i.wrapping_mul(30), 100, 180, 255].repeat(128 * 96),
            })
            .unwrap();
        }
        let (saved, written) = rec
            .close()
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .unwrap();
        assert_eq!(written, 8);

        let (tx, rx) = mpsc::channel();
        let repaints = Arc::new(AtomicUsize::new(0));
        let rp = repaints.clone();
        let spec = SourceSpec {
            source_id: "rtsp-e2e".into(),
            name: "Synthetic RTSP".into(),
            kind: SourceKind::Rtsp,
            host: String::new(),
            port: 0,
            username: String::new(),
            password: String::new(),
            url: saved.to_string_lossy().into_owned(),
            a_client: None,
            cloud_account: None,
            device_sn: String::new(),
            decrypt_key: String::new(),
            channels: vec![(1, "Stream 01".into())],
        };
        let mut handle = spawn_source_session(
            spec,
            vec![(1, 1)],
            false,
            false,
            tx,
            Arc::new(move || {
                rp.fetch_add(1, Ordering::Relaxed);
            }),
        );

        let mut saw_transport = false;
        let mut frame_count = 0usize;
        let deadline = Instant::now() + Duration::from_secs(6);
        while Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(200)).map(|ev| {
                let AppEvent::Playback(token, ev) = ev else {
                    panic!()
                };
                assert!(handle.owns(&token));
                ev
            }) {
                Ok(SessionEvent::Transport {
                    source_id,
                    mode: TransportMode::Direct,
                }) => {
                    assert_eq!(source_id, "rtsp-e2e");
                    saw_transport = true;
                }
                Ok(SessionEvent::Frame {
                    source_id,
                    channel,
                    frame,
                    ..
                }) => {
                    assert_eq!(source_id, "rtsp-e2e");
                    assert_eq!(channel, 1);
                    assert_eq!((frame.width, frame.height), (128, 96));
                    frame_count += 1;
                }
                Ok(SessionEvent::Stopped { .. }) => break,
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if frame_count >= 5 {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        handle.stop();
        let _ = std::fs::remove_file(&mp4_path);

        assert!(saw_transport, "expected Direct transport event");
        assert!(
            frame_count >= 5,
            "expected decoded frames from session, got {frame_count}"
        );
        assert!(repaints.load(Ordering::Relaxed) >= frame_count);
    }
}

pub fn test_connection(spec: &SourceSpec) -> Result<String, String> {
    if crate::demo::is_camera(spec) {
        return Ok("Simulated camera ready.".into());
    }
    match spec.kind {
        SourceKind::P2pa => {
            if spec
                .a_client
                .as_ref()
                .is_some_and(|c| !c.is_closed() && c.recorder(&spec.device_sn).is_some())
            {
                Ok("Signed in and listed by Easy7.".into())
            } else {
                Err("Sign in to P2P(A) again.".into())
            }
        }
        SourceKind::EasyLive => {
            let acct = spec.cloud_account.as_ref().ok_or("Sign in to EasyLive.")?;
            if EasyLiveClient::default().device_online(acct, &spec.device_sn)? {
                Ok("EasyLive reports the recorder online.".into())
            } else {
                Err("EasyLive reports the recorder offline.".into())
            }
        }
        SourceKind::Lan => {
            let sdk = NetSdk::global()?;
            let id = sdk.logon(&spec.host, spec.port, &spec.username, &spec.password)?;
            let mut result = Err("Recorder login failed or timed out.".into());
            for _ in 0..30 {
                match sdk.logon_status(id) {
                    LOGON_SUCCESS => {
                        result = Ok("Recorder login verified.".into());
                        break;
                    }
                    LOGON_ING | LOGON_RETRY | LOGON_DSMING => {
                        thread::sleep(Duration::from_millis(500))
                    }
                    _ => break,
                }
            }
            sdk.logoff(id);
            result
        }
        SourceKind::Rtsp => {
            use std::process::{Command, Stdio};
            let mut cmd = Command::new(
                crate::decoder::find_ffmpeg()
                    .ok_or("FFmpeg is missing. Extract the entire ZIP.")?,
            );
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000);
            }
            if spec.url.to_ascii_lowercase().starts_with("rtsp") {
                cmd.args(["-rtsp_transport", "tcp"]);
            }
            let mut child = cmd
                .args([
                    "-i",
                    &spec.url,
                    "-map",
                    "0:v:0",
                    "-frames:v",
                    "1",
                    "-f",
                    "null",
                    "-",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| "Could not launch FFmpeg.")?;
            for _ in 0..100 {
                if let Ok(Some(status)) = child.try_wait() {
                    return if status.success() {
                        Ok("Video stream opened.".into())
                    } else {
                        Err("Unable to open the video stream.".into())
                    };
                }
                thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
            Err("Video connection timed out.".into())
        }
    }
}
