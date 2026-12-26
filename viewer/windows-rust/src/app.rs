//! Channel One native desktop UI built with `eframe` / `egui`.

use crate::decoder::{rotate_rgba, save_png_snapshot, DecodedFrame};
use crate::easylive::{load_countries, CloudAccount, Country, EasyLiveClient};
use crate::i18n::{self, Language};
use crate::layouts::{all_presets, make_rect_layout, resolve_layout, GridLayoutSpec};
use crate::recorder::{Mp4Recorder, RecordingResult};
use crate::session::{
    spawn_source_session, AppEvent, SessionEvent, SessionHandle, SourceKind, SourceSpec,
    TransportMode,
};
use crate::settings::{
    default_settings_path, load_settings, save_settings, AppSettings, SavedSource, SavedTile,
    ScaleMode, View,
};
use crate::{diag, p2pa, vault};
type SignIn = (CloudAccount, String, Option<p2pa::Login>);
type AResult = Result<(Arc<p2pa::Client>, p2pa::Login), String>;
struct AJob {
    save: bool,
    cancelled: Arc<std::sync::atomic::AtomicBool>,
    rx: mpsc::Receiver<AResult>,
}
impl Drop for AJob {
    fn drop(&mut self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Release);
    }
}
use chrono::Local;
use sha2::{Digest, Sha256};
mod icons;
mod management;
mod playback;
mod tour;
mod ui;
mod views;

fn id_key(id: &str) -> String {
    hex::encode(Sha256::digest(id.as_bytes()))
}
fn account_key(a: &CloudAccount) -> String {
    id_key(&format!(
        "{}:{}",
        a.country.abbr,
        if a.user_id.is_empty() {
            &a.account
        } else {
            &a.user_id
        }
    ))
}
type Camera = (String, u16);
enum CameraDrag {
    Tile(usize),
    Camera(Camera),
}
const COLORS: [[u8; 3]; 8] = [
    [101, 223, 180],
    [101, 181, 255],
    [255, 189, 87],
    [189, 155, 255],
    [255, 130, 118],
    [69, 215, 232],
    [246, 148, 206],
    [181, 222, 96],
];

use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

const BG_DARK: Color32 = Color32::from_rgb(10, 14, 20);
const BG_PANEL: Color32 = Color32::from_rgb(16, 22, 30);
const BG_SURFACE: Color32 = Color32::from_rgb(22, 30, 41);
const BG_TILE: Color32 = Color32::from_rgb(6, 9, 13);
const BG_TILE_BAR: Color32 = Color32::from_rgb(18, 25, 34);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(34, 46, 60);
const ACCENT_MINT: Color32 = Color32::from_rgb(94, 224, 178);
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 197, 115);
const ACCENT_RED: Color32 = Color32::from_rgb(232, 98, 108);
const TEXT_MAIN: Color32 = Color32::from_rgb(236, 243, 250);
const TEXT_MUTED: Color32 = Color32::from_rgb(138, 158, 178);

#[derive(Debug, Clone, PartialEq, Eq)]
struct TileAssignment {
    source_id: String,
    channel: u16,
    stream: u8, // 1 = Substream, 0 = Mainstream
}

fn oriented(frame: &Arc<DecodedFrame>, angle: u16) -> Arc<DecodedFrame> {
    if angle % 360 == 0 {
        frame.clone()
    } else {
        Arc::new(rotate_rgba(frame, angle))
    }
}

struct TileState {
    assignment: Option<TileAssignment>,
    auto: bool,
    started: Instant,
    last_hover: Option<Instant>,
    frame_times: std::collections::VecDeque<Instant>,
    area: f32,
    rotation_deg: u16, // 0, 90, 180, 270
    texture: Option<TextureHandle>,
    last_frame: Option<Arc<DecodedFrame>>,
    frame_size: (usize, usize),
    recorder: Option<Mp4Recorder>,
    last_frame_at: Option<Instant>,
}

impl TileState {
    fn stop_recording(&mut self, pending: &mut Vec<mpsc::Receiver<RecordingResult>>) {
        if let Some(rec) = self.recorder.take() {
            pending.push(rec.close());
        }
    }

    fn release_video(&mut self, pending: &mut Vec<mpsc::Receiver<RecordingResult>>) {
        self.stop_recording(pending);
        self.last_frame_at = None;
        self.last_frame = None;
        self.frame_times.clear();
        self.texture = None;
        self.frame_size = (0, 0);
    }

    fn upload(&mut self, idx: usize, ctx: &egui::Context) {
        let Some(frame) = &self.last_frame else {
            return;
        };
        let image = ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
        if let Some(texture) = &mut self.texture {
            texture.set(image, TextureOptions::LINEAR);
        } else {
            self.texture =
                Some(ctx.load_texture(format!("tile_{idx}"), image, TextureOptions::LINEAR));
        }
    }
}

impl Default for TileState {
    fn default() -> Self {
        Self {
            assignment: None,
            auto: true,
            started: Instant::now(),
            last_hover: None,
            frame_times: Default::default(),
            area: 0.0,
            rotation_deg: 0,
            texture: None,
            last_frame: None,
            frame_size: (0, 0),
            recorder: None,
            last_frame_at: None,
        }
    }
}

struct EasyLiveLoginModal {
    open: bool,
    countries: Vec<Country>,
    country_filter: String,
    selected_country_idx: usize,
    account: String,
    password: String,
    decrypt_key: String,
    busy: bool,
    remember: bool,
    include_a: bool,
    error: String,
    result_rx: Option<mpsc::Receiver<Result<SignIn, String>>>,
}

impl EasyLiveLoginModal {
    fn new() -> Self {
        let countries = load_countries();
        let country_idx = countries
            .iter()
            .position(|c| c.abbr.eq_ignore_ascii_case("TH"))
            .unwrap_or(0);
        Self {
            open: false,
            countries,
            country_filter: String::new(),
            selected_country_idx: country_idx,
            account: String::new(),
            password: String::new(),
            decrypt_key: String::new(),
            busy: false,
            remember: true,
            include_a: true,
            error: String::new(),
            result_rx: None,
        }
    }
}

struct AddSourceModal {
    open: bool,
    is_rtsp: bool,
    name: String,
    host: String,
    port: u16,
    username: String,
    password: String,
    channels: usize,
    rtsp_url: String,
    error: String,
}

impl Default for AddSourceModal {
    fn default() -> Self {
        Self {
            open: false,
            is_rtsp: false,
            name: String::new(),
            host: String::new(),
            port: 3000,
            username: "admin".into(),
            password: String::new(),
            channels: 16,
            rtsp_url: String::new(),
            error: String::new(),
        }
    }
}

struct CustomGridModal {
    open: bool,
    cols: usize,
    rows: usize,
}

pub struct ChannelOneApp {
    settings_path: PathBuf,
    settings: AppSettings,
    layout: GridLayoutSpec,
    tiles: Vec<TileState>,
    selected_tile: usize,
    maximized_tile: Option<usize>,
    show_sidebar: bool,
    fullscreen: bool,

    // Sources & Cloud Accounts
    accounts: Vec<CloudAccount>,
    sources: Vec<SourceSpec>,
    selected_source_id: Option<String>,
    selected_channel: Option<u16>,
    source_filter: String,
    last_page: Option<(String, usize)>,
    restore_tx: mpsc::Sender<(String, Option<vault::Saved>)>,
    sessions: HashMap<String, SessionHandle>,
    source_status: HashMap<String, String>,
    source_transport: HashMap<String, TransportMode>,

    // Async event bus from all session threads
    events_tx: mpsc::Sender<AppEvent>,
    events_rx: mpsc::Receiver<AppEvent>,
    finalizing: Vec<mpsc::Receiver<RecordingResult>>,
    recording_errors: Vec<String>,
    closing: bool,

    // Auto-Rotate Patrol Tour
    tour_active: bool,
    tour_page: usize,
    tour_last_tick: Instant,

    view_name: String,
    pending: HashMap<usize, SavedTile>,
    restore_rx: mpsc::Receiver<(String, Option<vault::Saved>)>,
    a_jobs: HashMap<String, AJob>,
    a_recover_after: HashMap<String, Instant>,
    failed_restores: HashSet<String>,
    standby: HashMap<Camera, playback::Standby>,
    last_maintenance: Instant,
    warm: HashMap<Camera, (u8, Option<(Instant, Arc<DecodedFrame>)>)>,
    skipped: HashMap<Camera, Instant>,
    main_failed: HashMap<Camera, Instant>,
    quality_dirty: bool,
    last_motion: Instant,
    tour_cursor: Option<Camera>,
    tour_sources: HashSet<String>,
    management: management::Tools,

    // Global banner / toast message
    banner: String,
    banner_is_error: bool,

    // Modals
    easylive_modal: EasyLiveLoginModal,
    add_source_modal: AddSourceModal,
    custom_grid_modal: CustomGridModal,
}

impl ChannelOneApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_dark_theme(&cc.egui_ctx);
        configure_fonts(&cc.egui_ctx);
        Self::from_settings(&cc.egui_ctx, default_settings_path())
    }

    pub(super) fn lang(&self) -> Language {
        self.settings.lang()
    }

    fn from_settings(ctx: &egui::Context, settings_path: PathBuf) -> Self {
        let mut settings = if crate::demo::capture_path().is_some() {
            AppSettings::default()
        } else {
            load_settings(&settings_path)
        };
        if crate::demo::enabled() {
            crate::demo::populate(&mut settings);
        }
        let layout = resolve_layout(&settings.layout);
        let mut tiles = Vec::new();
        tiles.resize_with(layout.count().max(25), TileState::default);

        let mut sources = Vec::new();
        for saved in &settings.custom_sources {
            let kind = if saved.kind == "rtsp" {
                SourceKind::Rtsp
            } else {
                SourceKind::Lan
            };
            let n = if kind == SourceKind::Rtsp {
                1
            } else {
                saved.channel_count.clamp(1, 256)
            };
            let channels = (1..=n as u16)
                .map(|i| (i, format!("Channel {i:02}")))
                .collect();
            sources.push(SourceSpec {
                source_id: saved.source_id.clone(),
                name: saved.name.clone(),
                kind,
                host: saved.host.clone(),
                port: saved.port,
                username: saved.username.clone(),
                password: String::new(),
                url: saved.url.clone(),
                a_client: None,
                cloud_account: None,
                device_sn: String::new(),
                decrypt_key: String::new(),
                channels,
            });
        }

        let (events_tx, events_rx) = mpsc::channel();
        let (restore_tx, restore_rx) = mpsc::channel();
        for id in settings
            .remembered
            .iter()
            .filter(|k| k.len() == 64 && k.bytes().all(|c| c.is_ascii_hexdigit()))
            .cloned()
        {
            Self::restore_session(&restore_tx, id, ctx);
        }
        let initial_banner = settings
            .lang()
            .pick(
                "Click a channel or drag onto a tile · Double-click any video to maximize.",
                "คลิกเลือกช่องกล้องหรือลากวางลงกริด · ดับเบิลคลิกที่วิดีโอเพื่อขยายเต็มช่อง",
            )
            .to_owned();
        let mut app = Self {
            view_name: String::new(),
            pending: HashMap::new(),
            restore_rx,
            a_jobs: HashMap::new(),
            a_recover_after: HashMap::new(),
            failed_restores: HashSet::new(),
            standby: HashMap::new(),
            last_maintenance: Instant::now(),
            warm: HashMap::new(),
            skipped: HashMap::new(),
            main_failed: HashMap::new(),
            quality_dirty: false,
            last_motion: Instant::now(),
            tour_cursor: None,
            tour_sources: HashSet::new(),
            management: management::Tools::default(),
            settings_path,
            settings,
            layout,
            tiles,
            selected_tile: 0,
            maximized_tile: None,
            show_sidebar: true,
            fullscreen: false,
            accounts: Vec::new(),
            sources,
            selected_source_id: None,
            selected_channel: None,
            source_filter: String::new(),
            last_page: None,
            restore_tx,
            sessions: HashMap::new(),
            source_status: HashMap::new(),
            source_transport: HashMap::new(),
            events_tx,
            events_rx,
            finalizing: Vec::new(),
            recording_errors: Vec::new(),
            closing: false,
            tour_active: false,
            tour_page: 0,
            tour_last_tick: Instant::now(),
            banner: initial_banner,
            banner_is_error: false,
            easylive_modal: EasyLiveLoginModal::new(),
            add_source_modal: AddSourceModal::default(),
            custom_grid_modal: CustomGridModal {
                open: false,
                cols: 4,
                rows: 3,
            },
        };
        if let Some(key) = app
            .settings
            .standalone_a
            .clone()
            .filter(|key| management::standalone(key))
        {
            app.management.standalone = Some(key.clone());
            app.sync_a(key, None, false, ctx);
        }
        app.ensure_tile_pool();
        app.ensure_colors();
        if let Some(view) = app.settings.last_grid.clone() {
            app.load_view(view, true, ctx);
        }
        app
    }

    fn restore_session(
        restore_tx: &mpsc::Sender<(String, Option<vault::Saved>)>,
        id: String,
        ctx: &egui::Context,
    ) {
        let tx = restore_tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = vault::load(&id).and_then(|mut entry| {
                let a = &mut entry.account;
                if !a.authenticated() || account_key(&a) != id {
                    return None;
                }
                a.devices = EasyLiveClient::default().list_devices(&a).ok()?;
                Some(entry)
            });
            let _ = tx.send((id, result));
            ctx.request_repaint();
        });
    }

    fn ensure_tile_pool(&mut self) {
        let needed = self.layout.count();
        if self.tiles.len() < needed {
            self.tiles.resize_with(needed, TileState::default);
        }
        if self.selected_tile >= needed {
            self.selected_tile = 0;
        }
        if let Some(m) = self.maximized_tile {
            if m >= needed {
                self.maximized_tile = None;
            }
        }
    }

    fn save_current_settings(&mut self) {
        if crate::demo::enabled() && crate::demo::capture_path().is_some() {
            return;
        }
        self.collect_pacing();
        self.ensure_colors();
        self.settings.last_grid = Some(self.capture_view());
        self.settings.layout = self.layout.key.clone();
        self.settings.custom_sources = self
            .sources
            .iter()
            .filter(|s| matches!(s.kind, SourceKind::Lan | SourceKind::Rtsp))
            .map(|s| SavedSource {
                source_id: s.source_id.clone(),
                name: s.name.clone(),
                kind: match s.kind {
                    SourceKind::Rtsp => "rtsp".into(),
                    _ => "lan".into(),
                },
                host: s.host.clone(),
                port: s.port,
                username: s.username.clone(),
                url: if s.url.contains(['@', '?', '#']) {
                    String::new()
                } else {
                    s.url.clone()
                },
                channel_count: s.channels.len().max(1),
            })
            .collect();
        if save_settings(&self.settings_path, &self.settings).is_err() {
            self.banner = self
                .lang()
                .pick(
                    "Could not save preferences. Check folder permissions.",
                    "ไม่สามารถบันทึกการตั้งค่าได้ โปรดตรวจสอบสิทธิ์ของโฟลเดอร์",
                )
                .into();
            self.banner_is_error = true;
        }
    }

    fn set_layout(&mut self, spec: GridLayoutSpec) {
        self.warm.clear();
        self.layout = spec;
        for tile in self.tiles.iter_mut().skip(self.layout.count()) {
            tile.release_video(&mut self.finalizing);
        }
        self.maximized_tile = None;
        self.ensure_tile_pool();
        self.sync_active_session_channels();
        self.save_current_settings();
    }

    fn desired_channels_for_source(&self, source_id: &str) -> Vec<(u16, u8)> {
        let visible_count = self.layout.count();
        let mut out: Vec<(u16, u8)> = Vec::new();
        let first = self.maximized_tile.filter(|&i| i < visible_count);
        for idx in first
            .into_iter()
            .chain((0..visible_count).filter(|i| Some(*i) != first))
        {
            if let Some(a) = &self.tiles[idx].assignment {
                if a.source_id == source_id {
                    if let Some((_, stream)) = out.iter_mut().find(|(ch, _)| *ch == a.channel) {
                        *stream = u8::min(*stream, a.stream);
                    } else {
                        out.push((a.channel, a.stream));
                    }
                }
            }
        }
        let foreground = out.len();
        for ((sid, ch), (st, _)) in &self.warm {
            if sid == source_id && !out.iter().any(|(c, _)| c == ch) {
                out.push((*ch, *st));
            }
        }
        out[foreground..].sort_unstable();
        let warm_end = out.len();
        let warm_count = warm_end - foreground;
        for ((sid, ch), saved) in &self.standby {
            if sid == source_id && !out.iter().any(|(c, _)| c == ch) {
                out.push((*ch, saved.stream));
            }
        }
        out[warm_end..].sort_unstable();
        let standby_count = out.len() - warm_end;
        // Keep foreground intact while capping background prefetch/standby load
        // both per-recorder (12 total streams so background streams cannot exhaust
        // a single NVR's concurrent P2P capacity) and across sibling recorders
        // sharing the same P2P(A) worker (32 streams total). Standby on a recorder
        // yields immediately while any of its foreground tiles are still waiting.
        if let Some(client) = self
            .sources
            .iter()
            .find(|s| s.source_id == source_id && s.kind == SourceKind::P2pa)
            .and_then(|s| s.a_client.as_ref())
        {
            let siblings: HashSet<&str> = self
                .sources
                .iter()
                .filter(|s| {
                    s.kind == SourceKind::P2pa
                        && s.a_client
                            .as_ref()
                            .is_some_and(|c| Arc::ptr_eq(c, client))
                })
                .map(|s| s.source_id.as_str())
                .collect();
            let mut client_fg: HashSet<(&str, u16)> = HashSet::new();
            let mut fg_waiting = false;
            for tile in self.tiles.iter().take(visible_count) {
                if let Some(a) = &tile.assignment {
                    if siblings.contains(a.source_id.as_str()) {
                        client_fg.insert((a.source_id.as_str(), a.channel));
                    }
                    if a.source_id == source_id && tile.last_frame_at.is_none() {
                        fg_waiting = true;
                    }
                }
            }
            let mut prior_warm = 0usize;
            let mut total_warm = 0usize;
            let mut prior_standby = 0usize;
            let mut seen_self = false;
            for src in &self.sources {
                if !siblings.contains(src.source_id.as_str()) {
                    continue;
                }
                if src.source_id == source_id {
                    seen_self = true;
                }
                let src_fg = client_fg
                    .iter()
                    .filter(|(sid, _)| *sid == src.source_id.as_str())
                    .count();
                let src_budget = P2PA_RECORDER_BG_LIMIT.saturating_sub(src_fg);
                let mut src_warm = HashSet::new();
                for ((sid, ch), _) in &self.warm {
                    if sid == &src.source_id && !client_fg.contains(&(sid.as_str(), *ch)) {
                        src_warm.insert(*ch);
                    }
                }
                let eff_warm = src_warm.len().min(src_budget);
                total_warm += eff_warm;
                if !seen_self {
                    prior_warm += eff_warm;
                    let src_waiting = self.tiles.iter().take(visible_count).any(|t| {
                        t.last_frame_at.is_none()
                            && t.assignment
                                .as_ref()
                                .is_some_and(|a| a.source_id == src.source_id)
                    });
                    if !src_waiting {
                        let mut src_standby = HashSet::new();
                        for ((sid, ch), _) in &self.standby {
                            if sid == &src.source_id
                                && !client_fg.contains(&(sid.as_str(), *ch))
                                && !src_warm.contains(ch)
                            {
                                src_standby.insert(*ch);
                            }
                        }
                        prior_standby += src_standby
                            .len()
                            .min(src_budget.saturating_sub(eff_warm));
                    }
                }
            }
            let (warm_allowed, standby_allowed) = p2pa_background_allowance(
                client_fg.len(),
                foreground,
                fg_waiting,
                warm_count,
                standby_count,
                prior_warm,
                total_warm,
                prior_standby,
            );
            let mut filtered = Vec::with_capacity(foreground + warm_allowed + standby_allowed);
            filtered.extend_from_slice(&out[..foreground]);
            filtered.extend_from_slice(&out[foreground..foreground + warm_allowed]);
            filtered.extend_from_slice(&out[warm_end..warm_end + standby_allowed]);
            out = filtered;
        }
        out
    }

    fn sync_active_session_channels(&mut self) {
        self.trim_standby();
        let ids: Vec<String> = self.sessions.keys().cloned().collect();
        for sid in ids {
            let channels = self.desired_channels_for_source(&sid);
            if channels.is_empty() {
                self.disconnect_source(&sid);
            } else if let Some(handle) = self.sessions.get(&sid) {
                handle.set_channels(channels);
            }
        }
    }

    fn ensure_source_connected(&mut self, source_id: &str, ctx: &egui::Context) {
        if self.sessions.contains_key(source_id) {
            self.sync_active_session_channels();
            return;
        }
        let Some(spec) = self
            .sources
            .iter()
            .find(|s| s.source_id == source_id)
            .cloned()
        else {
            return;
        };
        let mut initial = self.desired_channels_for_source(source_id);
        if initial.is_empty() {
            let first_ch = spec.channels.first().map(|(c, _)| *c).unwrap_or(1);
            initial.push((first_ch, self.settings.default_stream));
        }
        let ctx_clone = ctx.clone();
        let repaint_cb: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            ctx_clone.request_repaint();
        });
        let handle = spawn_source_session(
            spec,
            initial,
            self.settings.allow_relay,
            self.settings.auto_reconnect,
            self.events_tx.clone(),
            repaint_cb,
        );
        self.sessions.insert(source_id.to_string(), handle);
        self.source_status
            .insert(source_id.to_string(), "Connecting…".into());
    }

    fn disconnect_source(&mut self, source_id: &str) {
        self.standby.retain(|(id, _), _| id != source_id);
        self.warm.retain(|(id, _), _| id != source_id);
        if let Some(mut handle) = self.sessions.remove(source_id) {
            self.guard_switch(source_id);
            handle.request_stop();
            // A network or FFmpeg shutdown should not stall a page change.
            thread::spawn(move || handle.stop());
        }
        for tile in &mut self.tiles {
            if tile
                .assignment
                .as_ref()
                .is_some_and(|a| a.source_id == source_id)
            {
                tile.release_video(&mut self.finalizing);
            }
        }
        self.source_transport.remove(source_id);
        self.source_status
            .insert(source_id.to_string(), "Disconnected".into());
    }

    fn disconnect_all(&mut self) {
        let ids: Vec<String> = self.sessions.keys().cloned().collect();
        for sid in ids {
            self.disconnect_source(&sid);
        }
        for tile in &mut self.tiles {
            tile.release_video(&mut self.finalizing);
        }
        self.tour_active = false;
        self.tour_sources.clear();
        self.standby.clear();
        self.warm.clear();
        self.skipped.clear();
        self.main_failed.clear();
        for slot in self.pending.values_mut() {
            slot.live = false;
        }
        self.banner = self
            .lang()
            .pick("Disconnected all sources.", "ตัดการเชื่อมต่อกล้องทั้งหมดแล้ว")
            .into();
        self.banner_is_error = false;
    }

    fn assign_channel_to_tile(
        &mut self,
        tile_idx: usize,
        source_id: &str,
        channel: u16,
        stream: u8,
        ctx: &egui::Context,
    ) {
        if tile_idx >= self.tiles.len() {
            return;
        }
        self.park_camera(tile_idx);
        self.set_tile_camera(tile_idx, source_id, channel, stream);
        self.restore_preview(tile_idx, ctx);
        self.sync_active_session_channels();
        if !self.sessions.contains_key(source_id) {
            self.ensure_source_connected(source_id, ctx);
        }
    }

    fn set_tile_camera(&mut self, tile_idx: usize, source_id: &str, channel: u16, stream: u8) {
        // Close any active recorder on this tile when switching camera
        self.tiles[tile_idx].stop_recording(&mut self.finalizing);
        self.pending.remove(&tile_idx);
        let tile = &mut self.tiles[tile_idx];
        tile.started = Instant::now();
        tile.last_frame_at = None;
        tile.auto = self.settings.auto_quality;
        let stream = if tile.auto {
            self.preferred_stream(tile_idx, source_id, channel)
        } else {
            stream
        };
        self.tiles[tile_idx].assignment = Some(TileAssignment {
            source_id: source_id.to_string(),
            channel,
            stream,
        });
        self.tiles[tile_idx].last_frame = None;
        self.tiles[tile_idx].texture = None;
        self.tiles[tile_idx].frame_size = (0, 0);
    }

    fn fill_grid_from_source(&mut self, source_id: &str, ctx: &egui::Context) {
        self.fill_page(source_id, 0, true, ctx)
    }

    fn fill_page(&mut self, source_id: &str, offset: usize, connect: bool, ctx: &egui::Context) {
        let Some(spec) = self
            .sources
            .iter()
            .find(|s| s.source_id == source_id)
            .cloned()
        else {
            return;
        };
        let n = self.layout.count();
        let offset = if offset < spec.channels.len() {
            offset
        } else {
            0
        };
        self.last_page = Some((source_id.into(), offset));
        let stream = self.settings.default_stream;
        for idx in 0..n {
            self.park_camera(idx);
            if let Some(&(ch, _)) = spec.channels.get(offset + idx) {
                self.set_tile_camera(idx, source_id, ch, stream);
                self.restore_preview(idx, ctx);
            } else {
                self.reset_tile(idx);
            }
        }
        // Publish only the completed grid, never a mix of the two pages.
        self.sync_active_session_channels();
        if connect && !spec.channels.is_empty() && !self.sessions.contains_key(source_id) {
            self.ensure_source_connected(source_id, ctx);
        }
    }

    fn clear_tile(&mut self, idx: usize) {
        self.standby.clear();
        self.reset_tile(idx);
        self.sync_active_session_channels();
    }

    fn reset_tile(&mut self, idx: usize) {
        if idx >= self.tiles.len() {
            return;
        }
        self.tiles[idx].stop_recording(&mut self.finalizing);
        self.pending.remove(&idx);
        self.tiles[idx].last_frame_at = None;
        self.tiles[idx].assignment = None;
        self.tiles[idx].last_frame = None;
        self.tiles[idx].texture = None;
        self.tiles[idx].frame_size = (0, 0);
    }

    fn add_account(&mut self, account: CloudAccount, decrypt_key: String, ctx: &egui::Context) {
        self.accounts
            .retain(|a| account_key(a) != account_key(&account));
        for dev in &account.devices {
            let sid = format!("el-{}-{}", account_key(&account), dev.sn);
            let channels = dev.resolved_channels();
            let spec = SourceSpec {
                source_id: sid.clone(),
                name: if dev.name.is_empty() {
                    dev.sn.clone()
                } else {
                    dev.name.clone()
                },
                kind: SourceKind::EasyLive,
                host: String::new(),
                port: 0,
                username: String::new(),
                password: String::new(),
                url: String::new(),
                a_client: None,
                cloud_account: Some(account.clone()),
                device_sn: dev.sn.clone(),
                decrypt_key: decrypt_key.clone(),
                channels,
            };
            if let Some(existing) = self.sources.iter_mut().find(|s| s.source_id == sid) {
                *existing = spec;
            } else {
                self.sources.push(spec);
            }
        }
        self.accounts.push(account);
        self.ensure_colors();
        self.restore_available(ctx);
    }

    fn recover_closed_a(&mut self, sid: &str, ctx: &egui::Context) {
        if !self.settings.auto_reconnect
            || !self.sessions.contains_key(sid)
            || !self
                .sources
                .iter()
                .any(|s| s.source_id == sid && s.a_client.as_ref().is_some_and(|c| c.is_closed()))
        {
            return;
        }
        let Some(key) = self
            .settings
            .remembered
            .iter()
            .chain(self.settings.standalone_a.iter())
            .find(|k| sid.starts_with(&format!("el-{k}-a-")))
            .cloned()
        else {
            return;
        };
        let now = Instant::now();
        if self.a_jobs.contains_key(&key)
            || self
                .a_recover_after
                .get(&key)
                .is_some_and(|next| *next > now)
        {
            return;
        }
        self.a_recover_after
            .insert(key.clone(), now + Duration::from_secs(60));
        diag::log(
            "p2pa.app",
            format!(
                "recover_closed_a sid={} acct={}",
                diag::short_id(sid),
                diag::short_id(&key)
            ),
        );
        let prefix = format!("el-{key}-a-");
        self.source_transport
            .retain(|sid, _| !sid.starts_with(&prefix));
        self.sync_a(key, None, false, ctx);
    }

    fn sync_a(&mut self, key: String, login: Option<p2pa::Login>, save: bool, ctx: &egui::Context) {
        diag::log(
            "p2pa.app",
            format!(
                "sync_a_start acct={} has_login={} save={save}",
                diag::short_id(&key),
                login.is_some()
            ),
        );
        let (tx, rx) = mpsc::channel();
        let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.a_jobs.insert(
            key.clone(),
            AJob {
                save,
                rx,
                cancelled: cancelled.clone(),
            },
        );
        self.banner = self
            .lang()
            .pick("Syncing P2P(A)…", "กำลังซิงค์เครื่องบันทึก P2P(A)…")
            .into();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = login
                .or_else(|| {
                    if management::standalone(&key) {
                        return vault::load_a(&key);
                    }
                    vault::load(&key)
                        .filter(|saved| account_key(&saved.account) == key)?
                        .p2pa
                })
                .ok_or_else(|| "Saved P2P(A) sign-in unavailable.".to_owned())
                .and_then(|login| {
                    p2pa::Client::login(&login, &cancelled).map(|client| (client, login))
                });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    fn remove_a(&mut self, key: &str) {
        self.collect_pacing();
        // Cancel an in-flight login and invalidate any queued completion.
        self.a_jobs.remove(key);
        let prefix = format!("el-{key}-a-");
        let old: Vec<_> = self
            .sources
            .iter()
            .filter(|s| s.kind == SourceKind::P2pa && s.source_id.starts_with(&prefix))
            .map(|s| s.source_id.clone())
            .collect();
        for sid in &old {
            self.disconnect_source(sid);
        }
        self.sources.retain(|s| !old.contains(&s.source_id));
    }

    fn finish_a(&mut self, ctx: &egui::Context) {
        let mut finished = Vec::new();
        self.a_jobs.retain(|key, job| {
            let result = match job.rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return true,
                Err(_) => Err("P2P(A) sign-in interrupted.".to_string()),
                Ok(result) => result,
            };
            finished.push((key.clone(), job.save, result));
            false
        });
        for (key, save, result) in finished {
            let account = self.accounts.iter().find(|a| account_key(a) == key);
            let standalone = self.management.standalone.as_ref() == Some(&key);
            if account.is_none() && !standalone {
                continue;
            }
            let (client, login) = match result {
                Err(error) => {
                    diag::log(
                        "p2pa.app",
                        format!("sync_a_err acct={} err={error}", diag::short_id(&key)),
                    );
                    if standalone && self.settings.standalone_a.is_none() {
                        self.management.standalone = None;
                    }
                    self.banner = error;
                    self.banner_is_error = true;
                    continue;
                }
                Ok(value) => value,
            };
            let warn = if let Some(account) = account {
                save && self.settings.remembered.contains(&key)
                    && !vault::save(&key, account, Some(&login))
            } else if save {
                let saved = vault::save_a(&key, &login);
                if saved {
                    self.settings.standalone_a = Some(key.clone());
                    self.save_current_settings();
                }
                !saved
            } else {
                false
            };
            let lang = self.lang();
            let count = client.devices.len();
            self.banner = match lang {
                Language::En => format!("Synced {count} P2P(A) recorders."),
                Language::Th => format!("ซิงค์เครื่องบันทึก P2P(A) แล้ว {count} เครื่อง"),
            };
            if warn {
                self.banner.push_str(lang.pick(
                    " Could not save A in Credential Manager.",
                    " ไม่สามารถบันทึกข้อมูล P2P(A) ใน Credential Manager",
                ));
            }
            self.banner_is_error = warn;
            // A replacement worker must only resume sources still playing
            // when sign-in finishes. Keep V3 sessions and tile assignments.
            let prefix = format!("el-{key}-a-");
            let resume: Vec<_> = self
                .sessions
                .keys()
                .filter(|sid| sid.starts_with(&prefix))
                .cloned()
                .collect();
            diag::log(
                "p2pa.app",
                format!(
                    "sync_a_ok acct={} recorders={} resume_sessions={}",
                    diag::short_id(&key),
                    client.devices.len(),
                    resume.len()
                ),
            );
            self.remove_a(&key);
            self.skipped.retain(|(sid, _), _| !sid.starts_with(&prefix));
            self.main_failed
                .retain(|(sid, _), _| !sid.starts_with(&prefix));
            let now = Instant::now();
            for tile in &mut self.tiles {
                if tile
                    .assignment
                    .as_ref()
                    .is_some_and(|a| a.source_id.starts_with(&prefix))
                {
                    tile.started = now;
                    tile.last_frame_at = None;
                }
            }
            for dev in &client.devices {
                let source_id = format!("el-{key}-a-{}", id_key(&dev.id));
                dev.restore(
                    self.settings
                        .recorder_pacing
                        .get(&id_key(&source_id))
                        .copied()
                        .unwrap_or_default(),
                );
                self.sources.push(SourceSpec {
                    source_id,
                    name: dev.name.clone(),
                    kind: SourceKind::P2pa,
                    host: String::new(),
                    port: 0,
                    username: String::new(),
                    password: String::new(),
                    url: String::new(),
                    cloud_account: None,
                    a_client: Some(client.clone()),
                    device_sn: dev.id.clone(),
                    decrypt_key: String::new(),
                    channels: dev
                        .cameras
                        .iter()
                        .map(|c| (c.number, c.name.clone()))
                        .collect(),
                });
            }
            self.ensure_colors();
            self.restore_available(ctx);
            for sid in resume {
                if !self.desired_channels_for_source(&sid).is_empty() {
                    self.ensure_source_connected(&sid, ctx);
                }
            }
            if self.tour_active
                && self
                    .tiles
                    .iter()
                    .take(self.layout.count())
                    .any(|t| t.assignment.is_none())
                && !self.tour_playlist().is_empty()
            {
                self.apply_tour_page(self.tour_page, ctx);
            }
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        self.finish_refresh(ctx);
        while let Ok((key, result)) = self.restore_rx.try_recv() {
            if !self.settings.remembered.contains(&key)
                || self.accounts.iter().any(|old| account_key(old) == key)
            {
                continue;
            }
            if let Some(saved) = result {
                self.add_account(saved.account, String::new(), ctx);
                if let Some(login) = saved.p2pa {
                    self.sync_a(key, Some(login), false, ctx);
                }
            } else {
                self.failed_restores.insert(key);
                self.banner = self
                    .lang()
                    .pick(
                        "Could not restore EasyLive. Check connectivity or sign in again.",
                        "ไม่สามารถกู้คืนบัญชี EasyLive ได้ โปรดตรวจสอบอินเทอร์เน็ตหรือเข้าสู่ระบบใหม่",
                    )
                    .into();
                self.banner_is_error = true;
            }
        }
        self.finish_a(ctx);
        // Check pending EasyLive login completion
        let mut login_done = None;
        if let Some(rx) = &self.easylive_modal.result_rx {
            if let Ok(res) = rx.try_recv() {
                login_done = Some(res);
            }
        }
        if let Some(res) = login_done {
            self.easylive_modal.busy = false;
            self.easylive_modal.result_rx = None;
            match res {
                Ok((account, decrypt_key, login)) => {
                    let acct_name = account.account.clone();
                    let dev_count = account.devices.len();
                    let key = account_key(&account);
                    let remember = self.easylive_modal.remember;
                    self.settings.remembered.retain(|id| id != &key);
                    self.failed_restores.remove(&key);
                    self.remove_a(&key);
                    let saved = remember && vault::save(&key, &account, None);
                    if saved {
                        self.settings.remembered.push(key.clone());
                    } else {
                        vault::delete(&key);
                    }
                    self.add_account(account, decrypt_key, ctx);
                    self.save_current_settings();
                    self.easylive_modal.password.clear();
                    self.easylive_modal.decrypt_key.clear();
                    self.easylive_modal.error.clear();
                    self.easylive_modal.open = false;
                    let lang = self.lang();
                    self.banner = match lang {
                        Language::En => format!(
                            "Signed in to EasyLive ({acct_name}) — synced {dev_count} recorder(s)."
                        ),
                        Language::Th => format!(
                            "เข้าสู่ระบบ EasyLive ({acct_name}) แล้ว — ซิงค์ {dev_count} เครื่อง"
                        ),
                    };
                    if let Some(login) = login {
                        self.sync_a(key, Some(login), saved, ctx);
                    }
                    self.banner_is_error = remember && !saved;
                    if self.banner_is_error {
                        self.banner = lang
                            .pick(
                                "Signed in, but Windows Credential Manager could not save this session.",
                                "เข้าสู่ระบบแล้ว แต่ไม่สามารถบันทึกเซสชันใน Windows Credential Manager ได้",
                            )
                            .into();
                    }
                }
                Err(err) => {
                    self.easylive_modal.error = err;
                }
            }
        }

        // Record every decoded frame but only upload the newest frame for each visible tile.
        let mut repaint = HashSet::new();
        for n in 0..128 {
            // Further work may already be queued even if every new frame
            // came from a retired session and no more callbacks are due.
            if n == 127 {
                ctx.request_repaint();
            }
            let Ok(ev) = self.events_rx.try_recv() else {
                break;
            };
            let ev = match ev {
                AppEvent::Probe(text) => {
                    self.banner = text;
                    self.banner_is_error = false;
                    continue;
                }
                AppEvent::Playback(token, event) => {
                    if !self
                        .sessions
                        .get(event.source())
                        .is_some_and(|h| h.owns(&token))
                    {
                        continue;
                    }
                    event
                }
            };
            match ev {
                SessionEvent::Status { source_id, text } => {
                    self.recover_closed_a(&source_id, ctx);
                    self.source_status.insert(source_id, text.clone());
                    self.banner = text;
                    self.banner_is_error = false;
                }
                SessionEvent::Transport { source_id, mode } => {
                    if self.sessions.contains_key(&source_id) {
                        if !self.source_transport.contains_key(&source_id) {
                            for tile in &mut self.tiles {
                                if tile
                                    .assignment
                                    .as_ref()
                                    .is_some_and(|a| a.source_id == source_id)
                                {
                                    tile.started = Instant::now();
                                }
                            }
                        }
                        self.source_transport.insert(source_id, mode);
                    }
                }
                SessionEvent::ChannelCount { source_id, count } => {
                    if let Some(src) = self.sources.iter_mut().find(|s| s.source_id == source_id) {
                        if src.channels.len() < count {
                            src.channels = (1..=count as u16)
                                .map(|i| (i, format!("Channel {i:02}")))
                                .collect();
                        }
                    }
                }
                SessionEvent::Frame {
                    source_id,
                    channel,
                    frame,
                    delivery,
                } => {
                    if delivery.as_ref().is_some_and(|d| !d.valid()) {
                        continue;
                    }
                    let decoded = delivery.as_ref().map_or_else(Instant::now, |d| d.decoded);
                    if !self.sessions.contains_key(&source_id) {
                        continue;
                    }
                    let frame = Arc::new(frame);
                    let visible = self.layout.count();
                    if !self.tiles.iter().take(visible).any(|t| {
                        t.assignment
                            .as_ref()
                            .is_some_and(|a| a.source_id == source_id && a.channel == channel)
                    }) {
                        let key = (source_id, channel);
                        if let Some(saved) = self.standby.get_mut(&key) {
                            saved.preview = (decoded, frame);
                        } else if let Some((_, preview)) = self.warm.get_mut(&key) {
                            *preview = Some((decoded, frame));
                        }
                        continue;
                    }
                    for idx in 0..visible {
                        let matches = self.tiles[idx]
                            .assignment
                            .as_ref()
                            .map(|a| a.source_id == source_id && a.channel == channel)
                            .unwrap_or(false);
                        if !matches {
                            continue;
                        }
                        let tile = &mut self.tiles[idx];
                        if let Some(rec) = &tile.recorder {
                            if rec
                                .enqueue(frame.clone(), decoded, tile.rotation_deg)
                                .is_err()
                            {
                                // The worker returns the full failure on its result channel.
                                tile.stop_recording(&mut self.finalizing);
                            }
                        }
                        repaint.insert(idx);
                        tile.frame_size = (frame.width, frame.height);
                        tile.last_frame = Some(frame.clone());
                        let now = decoded;
                        let tile = &mut self.tiles[idx];
                        if tile.last_frame_at.is_none() {
                            tile.frame_times.clear();
                        }
                        if tile.frame_times.len() >= 30 {
                            tile.frame_times.pop_front();
                        }
                        tile.frame_times.push_back(now);
                        tile.last_frame_at = Some(now);
                    }
                }
                SessionEvent::Stopped { source_id, message } => {
                    if message == "Disconnected." {
                        continue;
                    }
                    self.standby.retain(|(id, _), _| id != &source_id);
                    self.warm.retain(|(id, _), _| id != &source_id);
                    self.sessions.remove(&source_id);
                    for tile in &mut self.tiles {
                        if tile
                            .assignment
                            .as_ref()
                            .is_some_and(|a| a.source_id == source_id)
                        {
                            tile.release_video(&mut self.finalizing);
                        }
                    }
                    self.source_transport.remove(&source_id);
                    self.source_status.insert(source_id, message.clone());
                    if message != "Disconnected." {
                        self.banner = message;
                        self.banner_is_error = true;
                    }
                }
            }
        }
        for idx in repaint {
            if self.maximized_tile.is_none_or(|m| m == idx) {
                self.tiles[idx].upload(idx, ctx);
            } else {
                self.tiles[idx].texture = None;
            }
        }
    }

    fn aggregate_transport(&self) -> TransportMode {
        let mut any_direct = false;
        for mode in self.source_transport.values() {
            if *mode == TransportMode::Relay {
                return TransportMode::Relay;
            }
            if *mode == TransportMode::Direct {
                any_direct = true;
            }
        }
        if any_direct {
            TransportMode::Direct
        } else {
            TransportMode::None
        }
    }

    fn snapshot_dir() -> PathBuf {
        let base = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Pictures").join("ChannelOne")
    }

    fn recording_dir() -> PathBuf {
        let base = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let videos = base.join("Videos");
        if videos.is_dir() || cfg!(windows) {
            videos.join("ChannelOne")
        } else {
            base.join("Movies").join("ChannelOne")
        }
    }

    fn take_snapshot(&mut self, tile_idx: usize) {
        let Some(frame) = self.tiles.get(tile_idx).and_then(|t| t.last_frame.clone()) else {
            self.banner = self
                .lang()
                .pick(
                    "No decoded video frame available to snapshot yet.",
                    "ยังไม่มีภาพวิดีโอพร้อมสำหรับบันทึกภาพนิ่ง",
                )
                .into();
            self.banner_is_error = true;
            return;
        };
        let path = Self::snapshot_dir().join(self.capture_name(tile_idx, "png"));
        let frame = oriented(&frame, self.tiles[tile_idx].rotation_deg);
        match save_png_snapshot(&frame, &path) {
            Ok(()) => {
                self.banner = match self.lang() {
                    Language::En => format!("Snapshot saved: {}", path.display()),
                    Language::Th => format!("บันทึกภาพนิ่งแล้ว: {}", path.display()),
                };
                self.banner_is_error = false;
            }
            Err(e) => {
                self.banner = e;
                self.banner_is_error = true;
            }
        }
    }

    fn poll_recordings(&mut self) {
        let mut completed = Vec::new();
        for tile in &mut self.tiles {
            if let Some(result) = tile.recorder.as_ref().and_then(Mp4Recorder::try_result) {
                tile.recorder.take();
                completed.push(result);
            }
        }
        self.finalizing.retain(|rx| {
            match rx.try_recv() {
                Ok(result) => completed.push(result),
                Err(mpsc::TryRecvError::Empty) => return true,
                Err(mpsc::TryRecvError::Disconnected) => {
                    completed.push(Err("Recording worker stopped unexpectedly.".into()))
                }
            }
            false
        });
        let lang = self.lang();
        for result in completed {
            match result {
                Ok((path, count)) => {
                    self.banner = match lang {
                        Language::En => format!("Saved {count} frames to {}", path.display()),
                        Language::Th => format!("บันทึก {count} เฟรมไปยัง {}", path.display()),
                    };
                    self.banner_is_error = false;
                }
                Err(error) => {
                    self.banner = match lang {
                        Language::En => format!("Recording failed · {error}"),
                        Language::Th => format!("บันทึกวิดีโอล้มเหลว · {error}"),
                    };
                    self.banner_is_error = true;
                    self.recording_errors.push(error);
                }
            }
        }
    }

    fn finish_recordings(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        let requested = ctx.input(|i| i.viewport().close_requested());
        if requested
            && (!self.finalizing.is_empty()
                || !self.recording_errors.is_empty()
                || self.tiles.iter().any(|t| t.recorder.is_some()))
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing = true;
            for tile in &mut self.tiles {
                tile.stop_recording(&mut self.finalizing);
            }
        }
        if !self.recording_errors.is_empty() {
            egui::Window::new(lang.pick("Recording failed", "บันทึกวิดีโอล้มเหลว"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    for error in &self.recording_errors {
                        ui.label(error);
                    }
                    if ui.button(lang.pick("Dismiss", "ปิด")).clicked() {
                        self.recording_errors.clear();
                    }
                });
        }
        if self.closing {
            if self.finalizing.is_empty() && self.recording_errors.is_empty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.banner = lang
                    .pick(
                        "Finishing recordings before closing…",
                        "กำลังปิดไฟล์วิดีโอที่บันทึกก่อนออกจากแอป…",
                    )
                    .into();
            }
        }
        if !self.finalizing.is_empty() || self.tiles.iter().any(|t| t.recorder.is_some()) {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn toggle_recording(&mut self, tile_idx: usize) {
        if tile_idx >= self.tiles.len() {
            return;
        }
        let lang = self.lang();
        if self.tiles[tile_idx].recorder.is_some() {
            self.tiles[tile_idx].stop_recording(&mut self.finalizing);
            self.banner = lang.pick("Finishing MP4…", "กำลังบันทึกไฟล์ MP4…").into();
            self.banner_is_error = false;
            return;
        }
        if self.closing {
            return;
        }
        if self.tiles[tile_idx].assignment.is_none() {
            self.banner = lang
                .pick(
                    "Assign a channel to the selected tile before recording.",
                    "กรุณาเลือกกล้องลงในช่องก่อนเริ่มบันทึกวิดีโอ",
                )
                .into();
            self.banner_is_error = true;
            return;
        }
        let path = Self::recording_dir().join(self.capture_name(tile_idx, "mp4"));
        let recorder = Mp4Recorder::new(path);
        self.banner = match lang {
            Language::En => format!("Recording MP4 to {}…", recorder.path.display()),
            Language::Th => format!("กำลังบันทึก MP4 ไปยัง {}…", recorder.path.display()),
        };
        self.tiles[tile_idx].recorder = Some(recorder);
        self.banner_is_error = false;
    }

    fn account_list(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang();
        self.account_tools(ui, ctx);
        if !self.failed_restores.is_empty() {
            ui.horizontal(|ui| {
                if ui
                    .small_button(lang.pick("Retry sign-ins", "ลองเข้าสู่ระบบใหม่"))
                    .clicked()
                {
                    for id in self.failed_restores.drain() {
                        Self::restore_session(&self.restore_tx, id, ctx);
                    }
                    self.banner = lang
                        .pick("Restoring saved sign-ins…", "กำลังกู้คืนการเข้าสู่ระบบ…")
                        .into();
                    self.banner_is_error = false;
                }
                if ui
                    .small_button(lang.pick("Forget", "ลืม"))
                    .clicked()
                {
                    let mut deleted = true;
                    for key in self.failed_restores.drain() {
                        self.settings.remembered.retain(|k| *k != key);
                        deleted &= vault::delete(&key);
                    }
                    self.save_current_settings();
                    self.banner = if deleted {
                        lang.pick("Forgot unavailable sign-ins.", "ลบข้อมูลเข้าสู่ระบบที่ไม่พร้อมใช้งานแล้ว")
                    } else {
                        lang.pick(
                            "Check Credential Manager for remaining ChannelOne entries.",
                            "ตรวจสอบ Windows Credential Manager สำหรับรายการ ChannelOne ที่เหลือ",
                        )
                    }
                    .into();
                    self.banner_is_error = !deleted;
                }
            });
        }
        // Signed-in EasyLive accounts
        if !self.accounts.is_empty() {
            let mut signout_idx = None;
            ui.menu_button(
                RichText::new(i18n::accounts_count_label(lang, self.accounts.len())).size(11.5),
                |ui| {
                    for (idx, acct) in self.accounts.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{} ({})", acct.account, acct.country.abbr))
                                    .size(12.),
                            );
                            if ui
                                .small_button(lang.pick("Sign out", "ออกจากระบบ"))
                                .clicked()
                            {
                                signout_idx = Some(idx);
                                ui.close_menu();
                            }
                        });
                    }
                },
            );
            if let Some(idx) = signout_idx {
                if self.tour_active {
                    self.stop_tour();
                }
                let mut acct = self.accounts.remove(idx);
                let key = account_key(&acct);
                self.a_jobs.remove(&key);
                self.collect_pacing();
                let removed = !self.settings.remembered.contains(&key) || vault::delete(&key);
                self.settings.remembered.retain(|id| id != &key);
                let prefix = format!("el-{}-", key);
                let to_remove: Vec<String> = self
                    .sources
                    .iter()
                    .filter(|s| s.source_id.starts_with(&prefix))
                    .map(|s| s.source_id.clone())
                    .collect();
                for sid in &to_remove {
                    self.disconnect_source(sid);
                }
                self.sources.retain(|s| !s.source_id.starts_with(&prefix));
                for idx in 0..self.tiles.len() {
                    if self.tiles[idx]
                        .assignment
                        .as_ref()
                        .is_some_and(|a| a.source_id.starts_with(&prefix))
                    {
                        self.clear_tile(idx);
                    }
                }
                self.save_current_settings();
                thread::spawn(move || {
                    EasyLiveClient::default().logout(&mut acct);
                });
                self.banner = if removed {
                    lang.pick("Signed out of EasyLive.", "ออกจากระบบ EasyLive แล้ว")
                } else {
                    lang.pick(
                        "Signed out. Remove the saved session in Windows Credential Manager.",
                        "ออกจากระบบแล้ว โปรดลบข้อมูลที่บันทึกใน Windows Credential Manager",
                    )
                }
                .into();
                self.banner_is_error = !removed;
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();
        let (toggle, escape) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F11)
                    || (i.key_pressed(egui::Key::F) && !i.modifiers.any() && !typing),
                i.key_pressed(egui::Key::Escape),
            )
        });
        // Sending the viewport command inside ctx.input would reacquire its lock.
        if toggle || (escape && self.fullscreen) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        } else if escape && !typing && self.maximized_tile.is_some() {
            self.maximized_tile = None;
            self.quality_dirty = true;
        }
    }

    fn render_video_wall(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(if self.fullscreen {
                Margin::ZERO
            } else {
                Margin::same(4)
            }))
            .show(ctx, |ui| {
                let avail = ui.available_rect_before_wrap();
                let gap = 3.0;

                if let Some(max_idx) = self.maximized_tile {
                    self.render_single_tile(ui, ctx, max_idx, avail);
                    return;
                }

                let cols = self.layout.cols.max(1) as f32;
                let rows = self.layout.rows.max(1) as f32;
                let cell_w = ((avail.width() - gap * (cols - 1.0)) / cols).max(1.0);
                let cell_h = ((avail.height() - gap * (rows - 1.0)) / rows).max(1.0);

                let cells = self.layout.cells.clone();
                for (idx, cell) in cells.iter().enumerate() {
                    let x0 = avail.left() + (cell.col as f32) * (cell_w + gap);
                    let y0 = avail.top() + (cell.row as f32) * (cell_h + gap);
                    let w = (cell.col_span as f32) * cell_w
                        + ((cell.col_span.saturating_sub(1)) as f32) * gap;
                    let h = (cell.row_span as f32) * cell_h
                        + ((cell.row_span.saturating_sub(1)) as f32) * gap;
                    let rect = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(w, h));
                    self.render_single_tile(ui, ctx, idx, rect);
                }
            });
    }

    fn render_single_tile(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        idx: usize,
        rect: Rect,
    ) {
        let lang = self.lang();
        let is_selected = self.selected_tile == idx;
        let border_color = if is_selected {
            ACCENT_MINT
        } else {
            Color32::from_rgb(28, 38, 50)
        };
        let border_width = if is_selected { 1.5_f32 } else { 1.0_f32 };

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, CornerRadius::same(3), BG_TILE);
        let video_rect = rect.shrink(1.5);
        let resp = ui.interact(
            video_rect,
            ui.make_persistent_id(("canvas", idx)),
            Sense::click_and_drag(),
        );
        if self.tiles[idx].assignment.is_some() {
            resp.dnd_set_drag_payload(CameraDrag::Tile(idx));
        }
        if let Some(payload) = resp.dnd_release_payload::<CameraDrag>() {
            self.drop_camera(idx, &payload, ctx);
        }
        if resp.clicked() || resp.secondary_clicked() {
            self.selected_tile = idx;
        }
        let mut maximize = resp.double_clicked();
        let mut snap = false;
        let mut record = false;
        let mut clear = false;
        let mut rotate = false;
        let mut switch = false;
        let mut auto = false;
        let mut toggle_hide_rotate = false;
        let hidden_rotate = self.tiles[idx]
            .assignment
            .as_ref()
            .is_some_and(|a| self.is_hidden_from_rotate(&a.source_id, a.channel));
        let tile = &self.tiles[idx];
        resp.context_menu(|ui| {
            if let Some(a) = &tile.assignment {
                if self
                    .sources
                    .iter()
                    .any(|s| s.source_id == a.source_id && s.kind != SourceKind::Rtsp)
                {
                    auto = ui
                        .selectable_label(tile.auto, lang.pick("Auto quality", "คุณภาพอัตโนมัติ"))
                        .clicked();
                    switch = ui
                        .button(if a.stream == 1 {
                            lang.pick("Switch to Mainstream (HD)", "สลับเป็นสตรีมหลัก (HD)")
                        } else {
                            lang.pick("Switch to Substream (SD)", "สลับเป็นสตรีมรอง (SD)")
                        })
                        .clicked();
                }
                rotate = ui
                    .button(i18n::rotate_view_label(lang, tile.rotation_deg))
                    .clicked();
                toggle_hide_rotate = ui
                    .button(if hidden_rotate {
                        i18n::include_ch_rotate(lang, a.channel)
                    } else {
                        i18n::hide_ch_rotate(lang, a.channel)
                    })
                    .clicked();
                snap = ui
                    .button(lang.pick("Save snapshot (PNG)", "บันทึกภาพนิ่ง (PNG)"))
                    .clicked();
                record = ui
                    .button(if tile.recorder.is_some() {
                        lang.pick("Stop recording", "หยุดบันทึกวิดีโอ")
                    } else {
                        lang.pick("Start local recording (MP4)", "เริ่มบันทึกวิดีโอ (MP4)")
                    })
                    .clicked();
                ui.separator();
                clear = ui
                    .button(
                        RichText::new(lang.pick("Clear tile", "ล้างช่องนี้")).color(ACCENT_RED),
                    )
                    .clicked();
            }
            maximize |= ui
                .button(if self.maximized_tile == Some(idx) {
                    lang.pick("Restore tile", "ย่อกลับสู่กริด")
                } else {
                    lang.pick("Maximize tile", "ขยายเต็มช่อง")
                })
                .clicked();
            if self.fullscreen
                && ui
                    .button(lang.pick("Exit fullscreen", "ออกจากเต็มหน้าจอ"))
                    .clicked()
            {
                self.fullscreen = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                ui.close_menu();
            }
            if maximize
                || snap
                || record
                || clear
                || rotate
                || auto
                || switch
                || toggle_hide_rotate
            {
                ui.close_menu();
            }
        });
        if maximize {
            self.selected_tile = idx;
            self.maximized_tile = if self.maximized_tile == Some(idx) {
                None
            } else {
                Some(idx)
            };
            self.quality_dirty = true;
            self.last_motion = Instant::now();
        }
        let scale_mode = self.settings.scale_mode();
        let tile = &mut self.tiles[idx];
        let area = video_rect.width() * video_rect.height();
        if (tile.area - area).abs() > 1. {
            tile.area = area;
            self.quality_dirty = true;
            self.last_motion = Instant::now();
        }
        if tile.texture.is_none() && tile.last_frame.is_some() {
            tile.upload(idx, ctx);
        }
        if let Some(tex) = &tile.texture {
            let raw = tex.size_vec2();
            let turns = (tile.rotation_deg / 90) % 4;
            let draw = video_draw_rect(video_rect, raw, turns, scale_mode);
            let mut mesh = egui::Mesh::with_texture(tex.id());
            mesh.add_rect_with_uv(
                draw,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
            for vertex in &mut mesh.vertices {
                for _ in 0..turns {
                    vertex.uv = Pos2::new(vertex.uv.y, 1. - vertex.uv.x);
                }
            }
            painter.add(mesh);
        } else if let Some(a) = &tile.assignment {
            let msg = self
                .source_status
                .get(&a.source_id)
                .cloned()
                .unwrap_or_else(|| lang.pick("Waiting for video…", "กำลังรอสัญญาณภาพ…").into());
            painter.text(
                video_rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(12.),
                TEXT_MUTED,
            );
        } else {
            // Self-explanatory empty tile placeholder
            let center = video_rect.center();
            if video_rect.height() >= 96. && video_rect.width() >= 140. {
                let icon_r =
                    Rect::from_center_size(center - Vec2::new(0., 12.), Vec2::splat(22.));
                icons::draw_icon(
                    &painter,
                    icon_r,
                    icons::Icon::Camera,
                    Color32::from_rgb(46, 60, 74),
                );
                painter.text(
                    center + Vec2::new(0., 12.),
                    egui::Align2::CENTER_CENTER,
                    format!(
                        "{:02} · {}",
                        idx + 1,
                        lang.pick("Drop camera", "วางกล้องที่นี่")
                    ),
                    egui::FontId::proportional(11.5),
                    Color32::from_rgb(76, 94, 112),
                );
            } else {
                painter.text(
                    center,
                    egui::Align2::CENTER_CENTER,
                    format!("{:02}", idx + 1),
                    egui::FontId::proportional(12.),
                    Color32::from_rgb(66, 82, 98),
                );
            }
        }
        let Some(a) = tile.assignment.clone() else {
            let stroke = if resp.dnd_hover_payload::<CameraDrag>().is_some() {
                Stroke::new(2.5_f32, ACCENT_MINT)
            } else {
                Stroke::new(border_width, border_color)
            };
            painter.rect_stroke(rect, CornerRadius::same(3), stroke, egui::StrokeKind::Inside);
            return;
        };
        let src = self.sources.iter().find(|s| s.source_id == a.source_id);
        let name = src.map_or(lang.pick("Camera", "กล้อง"), |s| s.name.as_str());
        let color = self
            .settings
            .colors
            .get(&id_key(&a.source_id))
            .copied()
            .unwrap_or(COLORS[0]);
        let rgb = Color32::from_rgb(color[0], color[1], color[2]);
        let ch_color = bright_channel_color(color);
        let reserve = if tile.recorder.is_some() {
            if rect.width() >= 150. {
                58.
            } else {
                26.
            }
        } else {
            10.
        };
        let font_size = if rect.width() >= 170. { 12.0 } else { 11.5 };
        let font = egui::FontId::proportional(font_size);
        let mut job = egui::text::LayoutJob::default();
        if rect.width() - reserve < 62. {
            job.append(
                &format!("{:02}", a.channel),
                0.,
                egui::TextFormat::simple(font, ch_color),
            );
        } else {
            let ch_text = if rect.width() - reserve < 115. {
                format!("{:02}", a.channel)
            } else {
                match lang {
                    Language::En => format!("Ch {:02}", a.channel),
                    Language::Th => format!("ช่อง {:02}", a.channel),
                }
            };
            job.append(&ch_text, 0., egui::TextFormat::simple(font.clone(), ch_color));
            job.append(
                " · ",
                0.,
                egui::TextFormat::simple(font.clone(), Color32::from_rgb(156, 174, 192)),
            );
            job.append(
                name,
                0.,
                egui::TextFormat::simple(font, Color32::from_rgb(246, 250, 255)),
            );
        }
        job.wrap.max_width = (rect.width() - reserve - 18.).clamp(12., 320.);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.fonts(|f| f.layout_job(job));
        let badge = Rect::from_min_size(
            rect.min + Vec2::splat(6.),
            galley.size() + Vec2::new(16., 6.),
        );
        if let Some(s) = src.filter(|_| ui.rect_contains_pointer(badge)) {
            let mut tip = format!(
                "{} {:02} · {} · {}",
                lang.pick("Ch", "ช่อง"),
                a.channel,
                s.name,
                s.channel_name(a.channel)
            );
            if hidden_rotate {
                tip.push_str(lang.pick(" (hidden from rotate)", " (ซ่อนจากการหมุน)"));
            }
            resp.clone().on_hover_text(tip);
        }
        painter.rect_filled(
            badge,
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(8, 12, 18, 205),
        );
        painter.rect_filled(
            Rect::from_min_size(badge.min, Vec2::new(4., badge.height())),
            CornerRadius {
                nw: 5,
                sw: 5,
                ne: 0,
                se: 0,
            },
            rgb,
        );
        painter.rect_stroke(
            badge,
            CornerRadius::same(5),
            Stroke::new(
                1_f32,
                Color32::from_rgba_unmultiplied(color[0], color[1], color[2], 120),
            ),
            egui::StrokeKind::Inside,
        );
        painter.galley(
            badge.min + Vec2::new(9., 3.0),
            galley,
            Color32::from_rgb(246, 250, 255),
        );
        if tile.recorder.is_some() {
            if rect.width() >= 150. {
                let rec_badge = Rect::from_min_size(
                    rect.right_top() + Vec2::new(-50., 6.),
                    Vec2::new(44., 18.),
                );
                painter.rect_filled(rec_badge, 5., Color32::from_rgb(196, 48, 68));
                painter.text(
                    rec_badge.center(),
                    egui::Align2::CENTER_CENTER,
                    "● REC",
                    egui::FontId::proportional(10.),
                    Color32::WHITE,
                );
            } else {
                painter.circle_filled(rect.right_top() + Vec2::new(-12., 12.), 4.5, ACCENT_RED);
            }
        }

        // Sleek floating icon hover HUD
        let hovered = ui.rect_contains_pointer(video_rect);
        if hovered && ctx.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_pressed()) {
            tile.last_hover = Some(Instant::now());
        }
        let show = hovered
            && tile
                .last_hover
                .is_some_and(|time| time.elapsed().as_millis() < 2400);
        if show && rect.height() > 58. {
            ctx.request_repaint_after(Duration::from_millis(250));
            let bar = Rect::from_min_max(
                Pos2::new(rect.left() + 4., rect.bottom() - 32.),
                Pos2::new(rect.right() - 4., rect.bottom() - 4.),
            );
            painter.rect_filled(
                bar,
                CornerRadius::same(6),
                Color32::from_rgba_unmultiplied(10, 16, 23, 218),
            );
            painter.rect_stroke(
                bar,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(54, 72, 92, 160)),
                egui::StrokeKind::Inside,
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(bar.shrink2(Vec2::new(5., 2.)))
                    .id_salt(("bar", idx)),
                |ui| {
                    ui.set_clip_rect(bar);
                    ui.spacing_mut().item_spacing.x = 3.;
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        clear |= icons::icon_btn(
                            ui,
                            icons::Icon::Close,
                            false,
                            Some(TEXT_MUTED),
                            22.0,
                            lang.pick("Clear tile", "ล้างช่องนี้"),
                        )
                        .clicked();
                        if rect.width() >= 145. {
                            let is_max = self.maximized_tile == Some(idx);
                            maximize |= icons::icon_btn(
                                ui,
                                if is_max {
                                    icons::Icon::Restore
                                } else {
                                    icons::Icon::Maximize
                                },
                                is_max,
                                None,
                                22.0,
                                if is_max {
                                    lang.pick("Restore grid", "ย่อกลับสู่กริด")
                                } else {
                                    lang.pick("Maximize tile", "ขยายเต็มช่อง")
                                },
                            )
                            .clicked();
                        }
                        if rect.width() >= 180. {
                            let is_rec = tile.recorder.is_some();
                            record |= icons::icon_btn(
                                ui,
                                icons::Icon::Record,
                                is_rec,
                                is_rec.then_some(ACCENT_RED),
                                22.0,
                                if is_rec {
                                    lang.pick("Stop recording", "หยุดบันทึกวิดีโอ")
                                } else {
                                    lang.pick("Record MP4 locally", "บันทึกวิดีโอ MP4")
                                },
                            )
                            .clicked();
                        }
                        if rect.width() >= 210. {
                            snap |= icons::icon_btn(
                                ui,
                                icons::Icon::Camera,
                                false,
                                None,
                                22.0,
                                lang.pick("Save PNG snapshot", "บันทึกภาพนิ่ง PNG"),
                            )
                            .clicked();
                        }
                        if rect.width() >= 245. {
                            rotate |= icons::icon_btn(
                                ui,
                                icons::Icon::RotateCw,
                                tile.rotation_deg != 0,
                                None,
                                22.0,
                                &i18n::rotate_view_label(lang, tile.rotation_deg),
                            )
                            .clicked();
                        }
                        if rect.width() >= 135. && src.is_some_and(|s| s.kind != SourceKind::Rtsp) {
                            let is_hd = a.stream == 0;
                            let q_tip = if tile.auto {
                                lang.pick(
                                    "Auto quality · Click to switch HD/SD manually",
                                    "คุณภาพอัตโนมัติ · คลิกเพื่อสลับ HD/SD เอง",
                                )
                            } else {
                                lang.pick(
                                    "Click to toggle HD/SD · Right-click to restore Auto",
                                    "คลิกเพื่อสลับ HD/SD · คลิกขวาเพื่อกลับเป็นอัตโนมัติ",
                                )
                            };
                            switch |= ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(if is_hd { "HD" } else { "SD" })
                                            .size(10.5)
                                            .strong()
                                            .color(if is_hd { ACCENT_MINT } else { TEXT_MAIN }),
                                    )
                                    .fill(Color32::from_rgb(24, 34, 46))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if is_hd {
                                            Color32::from_rgb(56, 130, 106)
                                        } else {
                                            BORDER_SUBTLE
                                        },
                                    ))
                                    .corner_radius(4.)
                                    .min_size(Vec2::new(28., 20.)),
                                )
                                .on_hover_text(q_tip)
                                .clicked();
                        }
                        // Left-aligned transport & stream metrics inside hover HUD
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.;
                            if rect.width() >= 290. {
                                match self.source_transport.get(&a.source_id) {
                                    Some(TransportMode::Direct) => {
                                        let label = if src
                                            .is_some_and(|s| s.kind == SourceKind::P2pa)
                                        {
                                            lang.pick("DIRECT", "ตรง")
                                        } else {
                                            lang.pick("DIRECT", "ตรง")
                                        };
                                        ui.label(
                                            RichText::new(format!("● {label}"))
                                                .color(ACCENT_MINT)
                                                .size(10.)
                                                .strong(),
                                        );
                                    }
                                    Some(TransportMode::Relay) => {
                                        ui.label(
                                            RichText::new(format!(
                                                "● {}",
                                                lang.pick("RELAY", "รีเลย์")
                                            ))
                                            .color(ACCENT_AMBER)
                                            .size(10.)
                                            .strong(),
                                        );
                                    }
                                    _ => {}
                                }
                            }
                            if rect.width() >= 380. && tile.last_frame_at.is_some() {
                                let (w, h) = tile.frame_size;
                                let mut meta = format!("{w}×{h}");
                                if let (Some(first), Some(last)) =
                                    (tile.frame_times.front(), tile.frame_times.back())
                                {
                                    let dt = last.duration_since(*first).as_secs_f32();
                                    if dt > 0.05 {
                                        meta.push_str(&format!(
                                            " · {:.0} fps",
                                            (tile.frame_times.len() - 1) as f32 / dt
                                        ));
                                    }
                                }
                                if tile.rotation_deg != 0 {
                                    meta.push_str(&format!(" · {}°", tile.rotation_deg));
                                }
                                ui.label(RichText::new(meta).size(10.5).color(TEXT_MUTED));
                            }
                        });
                    });
                },
            );
        }
        if rotate {
            tile.rotation_deg = (tile.rotation_deg + 90) % 360;
        }
        if switch {
            tile.auto = false;
            tile.assignment.as_mut().unwrap().stream = 1 - a.stream;
            tile.started = Instant::now();
            tile.last_frame_at = None;
            self.sync_active_session_channels();
        } else if auto {
            tile.auto = !tile.auto;
            self.update_quality(false);
        }
        if snap {
            self.take_snapshot(idx);
        }
        if record {
            self.toggle_recording(idx);
        }
        if clear {
            self.clear_tile(idx);
        }
        if toggle_hide_rotate {
            self.set_hidden_from_rotate(&a.source_id, a.channel, !hidden_rotate, ctx);
        }
        let stroke = if resp.dnd_hover_payload::<CameraDrag>().is_some() {
            Stroke::new(2.5_f32, ACCENT_MINT)
        } else {
            Stroke::new(border_width, border_color)
        };
        painter.rect_stroke(rect, CornerRadius::same(3), stroke, egui::StrokeKind::Inside);
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        let lang = self.lang();
        let total_tiles = self.layout.count();
        let assigned = self
            .tiles
            .iter()
            .take(total_tiles)
            .filter(|t| t.assignment.is_some())
            .count();
        let live_tiles = self
            .tiles
            .iter()
            .take(total_tiles)
            .filter(|t| {
                t.assignment
                    .as_ref()
                    .is_some_and(|a| self.sessions.contains_key(&a.source_id))
                    && t.last_frame_at.is_some()
            })
            .count();

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 33, 44)))
                    .inner_margin(Margin::symmetric(10, 3)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 18.;
                ui.horizontal(|ui| {
                    let dot_col = if self.banner_is_error {
                        ACCENT_RED
                    } else if !self.sessions.is_empty() {
                        ACCENT_MINT
                    } else {
                        Color32::from_rgb(90, 108, 126)
                    };
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.), Sense::hover());
                    ui.painter().circle_filled(dr.center(), 3.0, dot_col);

                    let color = if self.banner_is_error {
                        ACCENT_RED
                    } else {
                        TEXT_MUTED
                    };

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.;
                        if icons::icon_btn(
                            ui,
                            icons::Icon::Log,
                            false,
                            Some(TEXT_MUTED),
                            18.0,
                            &format!(
                                "{} ({})",
                                lang.pick("Open P2P(A) debug log", "เปิดไฟล์บันทึก P2P(A)"),
                                diag::log_path().display()
                            ),
                        )
                        .clicked()
                        {
                            self.open_debug_log();
                        }
                        ui.label(
                            RichText::new(i18n::status_summary(
                                lang,
                                total_tiles,
                                assigned,
                                live_tiles,
                            ))
                            .size(11.)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&self.banner).size(11.5).color(color),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&self.banner);
                        });
                    });
                });
            });
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        // 1. EasyLive Account Sign-In Modal
        if self.easylive_modal.open {
            let mut open = self.easylive_modal.open;
            egui::Window::new(lang.pick(
                "EasyLive · V3 and P2P(A)",
                "เข้าสู่ระบบ EasyLive · V3 และ P2P(A)",
            ))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(390.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(lang.pick(
                        "Keep me signed in saves V3 in Windows Credential Manager. Syncing P2P(A) also saves the account password there after success. Video keys stay in memory.",
                        "ตัวเลือกจดจำการเข้าสู่ระบบจะบันทึก V3 ไว้ใน Windows Credential Manager และการซิงก์ P2P(A) จะบันทึกรหัสผ่านไว้หลังเชื่อมต่อสำเร็จ ส่วนรหัสวิดีโอจะอยู่ในหน่วยความจำเท่านั้น",
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(lang.pick("Search Country:", "ค้นหาประเทศ:"));
                    ui.text_edit_singleline(&mut self.easylive_modal.country_filter);
                });

                let filter = self
                    .easylive_modal
                    .country_filter
                    .trim()
                    .to_ascii_lowercase();
                let cur_label = self
                    .easylive_modal
                    .countries
                    .get(self.easylive_modal.selected_country_idx)
                    .map(Country::label)
                    .unwrap_or_else(|| lang.pick("Select country", "เลือกประเทศ").into());

                egui::ComboBox::from_id_salt("el_country_combo")
                    .selected_text(cur_label)
                    .width(350.0)
                    .show_ui(ui, |ui| {
                        for (i, c) in self.easylive_modal.countries.iter().enumerate() {
                            let lbl = c.label();
                            if !filter.is_empty() && !lbl.to_ascii_lowercase().contains(&filter) {
                                continue;
                            }
                            if ui
                                .selectable_label(
                                    self.easylive_modal.selected_country_idx == i,
                                    lbl,
                                )
                                .clicked()
                            {
                                self.easylive_modal.selected_country_idx = i;
                            }
                        }
                    });

                ui.add_space(6.0);
                egui::Grid::new("el_login_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(lang.pick("Account / Email:", "บัญชี / อีเมล:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.easylive_modal.account)
                                .desired_width(230.0),
                        );
                        ui.end_row();

                        ui.label(lang.pick("Password:", "รหัสผ่าน:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.easylive_modal.password)
                                .password(true)
                                .desired_width(230.0),
                        );
                        ui.end_row();

                        ui.label(lang.pick("Video Key (optional):", "รหัสวิดีโอ (ถ้ามี):"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.easylive_modal.decrypt_key)
                                .password(true)
                                .desired_width(230.0)
                                .hint_text(lang.pick(
                                    "Only if stream encryption enabled",
                                    "ใส่เฉพาะเมื่อเปิดการเข้ารหัสสตรีม",
                                )),
                        );
                        ui.end_row();
                    });

                ui.add_space(4.0);
                ui.add_enabled(
                    !self.easylive_modal.busy,
                    egui::Checkbox::new(
                        &mut self.easylive_modal.include_a,
                        lang.pick(
                            "Also sync Easy7 P2P(A) · direct only",
                            "ซิงก์ Easy7 P2P(A) ด้วย · เชื่อมต่อตรงเท่านั้น",
                        ),
                    ),
                );
                ui.add_enabled(
                    !self.easylive_modal.busy,
                    egui::Checkbox::new(
                        &mut self.easylive_modal.remember,
                        lang.pick(
                            "Keep me signed in on this PC",
                            "จดจำการเข้าสู่ระบบบนเครื่องนี้",
                        ),
                    ),
                );
                if !self.easylive_modal.error.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&self.easylive_modal.error)
                            .color(ACCENT_RED)
                            .size(12.0),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let can_submit = !self.easylive_modal.busy
                        && !self.easylive_modal.account.trim().is_empty()
                        && !self.easylive_modal.password.is_empty();
                    let label = if self.easylive_modal.busy {
                        lang.pick("Signing in…", "กำลังเข้าสู่ระบบ…")
                    } else {
                        lang.pick("Sign In & Sync Recorders", "เข้าสู่ระบบและซิงก์กล้อง")
                    };
                    if ui
                        .add_enabled(
                            can_submit,
                            egui::Button::new(
                                RichText::new(label)
                                    .strong()
                                    .color(Color32::from_rgb(10, 32, 28)),
                            )
                            .fill(ACCENT_MINT)
                            .stroke(Stroke::NONE)
                            .corner_radius(7.0),
                        )
                        .clicked()
                    {
                        if let Some(country) = self
                            .easylive_modal
                            .countries
                            .get(self.easylive_modal.selected_country_idx)
                            .cloned()
                        {
                            let acct = self.easylive_modal.account.clone();
                            let pass = std::mem::take(&mut self.easylive_modal.password);
                            let include_a = self.easylive_modal.include_a;
                            let dkey = self.easylive_modal.decrypt_key.clone();
                            let (tx, rx) = mpsc::channel();
                            let ctx_c = ctx.clone();
                            self.easylive_modal.busy = true;
                            self.easylive_modal.error.clear();
                            self.easylive_modal.result_rx = Some(rx);
                            thread::spawn(move || {
                                let res = EasyLiveClient::default()
                                    .login(&acct, &pass, &country, true)
                                    .map(|a| {
                                        (
                                            a,
                                            dkey,
                                            include_a.then(|| p2pa::Login {
                                                username: acct.trim().into(),
                                                password: pass,
                                                region: country.abbr,
                                            }),
                                        )
                                    });
                                let _ = tx.send(res);
                                ctx_c.request_repaint();
                            });
                        }
                    }
                });
            });
            if !open {
                self.easylive_modal.password.clear();
                self.easylive_modal.decrypt_key.clear();
            }
            self.easylive_modal.open = open;
        }

        // 2. Add LAN / RTSP Source Modal
        if self.add_source_modal.open {
            let mut open = self.add_source_modal.open;
            let mut should_add = false;
            egui::Window::new(lang.pick(
                "Add LAN NVR or RTSP Camera",
                "เพิ่มเครื่องบันทึก LAN หรือกล้อง RTSP",
            ))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(370.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.add_source_modal.is_rtsp,
                        false,
                        lang.pick("Tiandy LAN Recorder", "เครื่องบันทึก Tiandy LAN"),
                    );
                    ui.selectable_value(
                        &mut self.add_source_modal.is_rtsp,
                        true,
                        lang.pick("RTSP / Direct URL", "ลิงก์ RTSP โดยตรง"),
                    );
                });
                ui.separator();

                egui::Grid::new("add_src_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(lang.pick("Display Name:", "ชื่อที่แสดง:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.add_source_modal.name)
                                .desired_width(220.0)
                                .hint_text(lang.pick("e.g. Office NVR", "เช่น เครื่องบันทึกออฟฟิศ")),
                        );
                        ui.end_row();

                        if self.add_source_modal.is_rtsp {
                            ui.label("RTSP URL:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_source_modal.rtsp_url)
                                    .desired_width(220.0)
                                    .hint_text("rtsp://user:pass@ip:554/..."),
                            );
                            ui.end_row();
                        } else {
                            ui.label(lang.pick("Host / IP:", "โฮสต์ / IP:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_source_modal.host)
                                    .desired_width(220.0),
                            );
                            ui.end_row();

                            ui.label(lang.pick("Port:", "พอร์ต:"));
                            ui.add(
                                egui::DragValue::new(&mut self.add_source_modal.port)
                                    .range(1..=65535),
                            );
                            ui.end_row();

                            ui.label(lang.pick("Username:", "ชื่อผู้ใช้:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_source_modal.username)
                                    .desired_width(220.0),
                            );
                            ui.end_row();

                            ui.label(lang.pick("Password:", "รหัสผ่าน:"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_source_modal.password)
                                    .password(true)
                                    .desired_width(220.0)
                                    .hint_text(lang.pick(
                                        "Kept in memory only",
                                        "เก็บในหน่วยความจำเท่านั้น",
                                    )),
                            );
                            ui.end_row();

                            ui.label(lang.pick("Channels:", "จำนวนช่อง:"));
                            ui.add(
                                egui::DragValue::new(&mut self.add_source_modal.channels)
                                    .range(1..=64),
                            );
                            ui.end_row();
                        }
                    });

                if !self.add_source_modal.error.is_empty() {
                    ui.label(
                        RichText::new(&self.add_source_modal.error)
                            .color(ACCENT_RED)
                            .size(12.0),
                    );
                }
                ui.add_space(8.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(lang.pick("Add Source", "เพิ่มแหล่งกล้อง"))
                                .strong()
                                .color(Color32::from_rgb(10, 32, 28)),
                        )
                        .fill(ACCENT_MINT)
                        .stroke(Stroke::NONE)
                        .corner_radius(7.0),
                    )
                    .clicked()
                {
                    should_add = true;
                }
            });
            self.add_source_modal.open = open;

            if should_add {
                let id = format!("src-{}", Local::now().timestamp_millis());
                if self.add_source_modal.is_rtsp {
                    let url = self.add_source_modal.rtsp_url.trim().to_string();
                    if url.is_empty() {
                        self.add_source_modal.error = lang
                            .pick("Enter an RTSP stream URL.", "กรุณากรอกลิงก์ RTSP")
                            .into();
                    } else {
                        let name = if self.add_source_modal.name.trim().is_empty() {
                            "RTSP Camera".into()
                        } else {
                            self.add_source_modal.name.trim().to_string()
                        };
                        self.sources.push(SourceSpec {
                            source_id: id,
                            name,
                            kind: SourceKind::Rtsp,
                            host: String::new(),
                            port: 0,
                            username: String::new(),
                            password: String::new(),
                            url,
                            a_client: None,
                            cloud_account: None,
                            device_sn: String::new(),
                            decrypt_key: String::new(),
                            channels: vec![(1, "Stream 01".into())],
                        });
                        self.add_source_modal.open = false;
                        self.add_source_modal.rtsp_url.clear();
                        self.save_current_settings();
                    }
                } else {
                    let host = self.add_source_modal.host.trim().to_string();
                    if host.is_empty() {
                        self.add_source_modal.error = lang
                            .pick(
                                "Enter the LAN recorder IP or hostname.",
                                "กรุณากรอก IP หรือชื่อโฮสต์ของเครื่องบันทึก LAN",
                            )
                            .into();
                    } else {
                        let name = if self.add_source_modal.name.trim().is_empty() {
                            format!("LAN {host}")
                        } else {
                            self.add_source_modal.name.trim().to_string()
                        };
                        let n = self.add_source_modal.channels.clamp(1, 64);
                        let channels = (1..=n as u16)
                            .map(|i| (i, format!("Channel {i:02}")))
                            .collect();
                        self.sources.push(SourceSpec {
                            source_id: id,
                            name,
                            kind: SourceKind::Lan,
                            host,
                            port: self.add_source_modal.port,
                            username: self.add_source_modal.username.trim().to_string(),
                            password: self.add_source_modal.password.clone(),
                            url: String::new(),
                            a_client: None,
                            cloud_account: None,
                            device_sn: String::new(),
                            decrypt_key: String::new(),
                            channels,
                        });
                        self.add_source_modal.open = false;
                        self.add_source_modal.password.clear();
                        self.save_current_settings();
                    }
                }
            }
        }

        // 3. Custom Cols × Rows Grid Modal
        if self.custom_grid_modal.open {
            let mut open = self.custom_grid_modal.open;
            let mut apply = false;
            egui::Window::new(lang.pick("Custom Grid Layout", "กำหนดเลย์เอาต์กริดเอง"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(lang.pick("Columns:", "คอลัมน์:"));
                        ui.add(egui::DragValue::new(&mut self.custom_grid_modal.cols).range(1..=8));
                        ui.label(lang.pick("×  Rows:", "×  แถว:"));
                        ui.add(egui::DragValue::new(&mut self.custom_grid_modal.rows).range(1..=8));
                    });
                    let total = self.custom_grid_modal.cols * self.custom_grid_modal.rows;
                    let preview = match lang {
                        Language::En => format!(
                            "Preview: {}×{} ({total} tiles)",
                            self.custom_grid_modal.cols, self.custom_grid_modal.rows
                        ),
                        Language::Th => format!(
                            "ตัวอย่าง: {}×{} ({total} ช่อง)",
                            self.custom_grid_modal.cols, self.custom_grid_modal.rows
                        ),
                    };
                    ui.label(RichText::new(preview).color(ACCENT_MINT));
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(lang.pick("Apply Custom Grid", "ใช้เลย์เอาต์นี้"))
                                    .strong()
                                    .color(Color32::from_rgb(10, 32, 28)),
                            )
                            .fill(ACCENT_MINT)
                            .stroke(Stroke::NONE)
                            .corner_radius(7.0),
                        )
                        .clicked()
                    {
                        apply = true;
                    }
                });
            self.custom_grid_modal.open = open;
            if apply {
                let spec = make_rect_layout(
                    self.custom_grid_modal.cols,
                    self.custom_grid_modal.rows,
                    None,
                    None,
                );
                self.set_layout(spec);
                self.custom_grid_modal.open = false;
            }
        }
    }
}

impl eframe::App for ChannelOneApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::demo::capture(ctx);
        self.drain_events(ctx);
        self.poll_recordings();
        if !self.sessions.is_empty() {
            let period = Duration::from_millis(500);
            if self.last_maintenance.elapsed() >= period {
                self.last_maintenance = Instant::now();
                self.maintain_playback(ctx);
            }
            ctx.request_repaint_after(period);
        }
        let previous_max = self.maximized_tile;

        self.handle_shortcuts(ctx);

        if self.tour_active {
            if self.settings.rotate_pause_maximized
                && self.maximized_tile.is_some()
                && !self.warm.is_empty()
            {
                self.warm.clear();
                self.sync_active_session_channels();
            }
            self.tour_tick(ctx);
            ctx.request_repaint_after(Duration::from_millis(350));
        }

        self.render_top_bar(ctx);
        self.render_status_bar(ctx);
        self.render_sidebar(ctx);
        self.render_video_wall(ctx);
        if previous_max != self.maximized_tile {
            self.sync_active_session_channels();
        }
        if self.quality_dirty {
            if self.last_motion.elapsed().as_millis() >= 250 {
                self.quality_dirty = false;
                self.update_quality(false);
                self.sync_active_session_channels();
            } else {
                ctx.request_repaint_after(Duration::from_millis(260));
            }
        }
        self.render_modals(ctx);
        self.finish_recordings(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Fallback for OS shutdown without a normal close request.
        for tile in &mut self.tiles {
            tile.stop_recording(&mut self.finalizing);
        }
        let deadline = Instant::now() + Duration::from_secs(13);
        for rx in self.finalizing.drain(..) {
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Ok(_)) => (),
                Ok(Err(error)) => eprintln!("Recording failed: {error}"),
                Err(_) => eprintln!("Recording did not finish before shutdown."),
            }
        }
        self.save_current_settings();
        self.a_jobs.clear();
        for session in self.sessions.values() {
            session.request_stop();
        }
        self.sessions.clear();
        self.sources.clear();
        for acct in &mut self.accounts {
            if self.settings.remembered.contains(&account_key(acct)) {
                acct.clear();
            } else {
                EasyLiveClient::default().logout(acct);
            }
        }
    }
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut changed = false;

    #[cfg(windows)]
    {
        if let Some(windir) = std::env::var_os("WINDIR") {
            let dir = PathBuf::from(windir).join("Fonts");
            if let Ok(bytes) = std::fs::read(dir.join("segoeui.ttf")) {
                fonts
                    .font_data
                    .insert("segoe_ui".into(), egui::FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "segoe_ui".into());
                changed = true;
            }
            if let Some(bytes) = ["LeelawUI.ttf", "tahoma.ttf"]
                .iter()
                .find_map(|file| std::fs::read(dir.join(file)).ok())
            {
                fonts
                    .font_data
                    .insert("thai".into(), egui::FontData::from_owned(bytes).into());
                let prop = fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default();
                let pos = usize::from(prop.first().is_some_and(|s| s == "segoe_ui"));
                prop.insert(pos, "thai".into());
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push("thai".into());
                changed = true;
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(bytes) = [
            "/System/Library/Fonts/Supplemental/Tahoma.ttf",
            "/System/Library/Fonts/Supplemental/Sathu.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        ]
        .iter()
        .find_map(|p| std::fs::read(p).ok())
        {
            fonts
                .font_data
                .insert("thai".into(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("thai".into());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("thai".into());
            changed = true;
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(bytes) = [
            "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
            "/usr/share/fonts/truetype/tlwg/Garuda.ttf",
        ]
        .iter()
        .find_map(|p| std::fs::read(p).ok())
        {
            fonts
                .font_data
                .insert("thai".into(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("thai".into());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("thai".into());
            changed = true;
        }
    }

    if changed {
        ctx.set_fonts(fonts);
    }
}

fn configure_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_PANEL;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.panel_fill = BG_DARK;
    visuals.faint_bg_color = BG_TILE_BAR;
    visuals.extreme_bg_color = BG_TILE;
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(28, 38, 50));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke.color = TEXT_MAIN;
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(31, 43, 56);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, Color32::from_rgb(56, 74, 92));
    visuals.widgets.open.weak_bg_fill = Color32::from_rgb(28, 42, 54);
    visuals.widgets.open.bg_stroke = Stroke::new(1_f32, Color32::from_rgb(64, 150, 122));
    visuals.selection.bg_fill = Color32::from_rgb(24, 58, 49);
    visuals.selection.stroke = Stroke::new(1_f32, Color32::from_rgb(76, 178, 144));
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.button_padding = Vec2::new(8., 4.);
        style.spacing.interact_size.y = 24.;
        style.spacing.item_spacing = Vec2::new(6., 5.);
        style.spacing.window_margin = Margin::same(12);
    });
}

const P2PA_WORKER_BG_LIMIT: usize = 32;
const P2PA_RECORDER_BG_LIMIT: usize = 12;

fn p2pa_background_allowance(
    client_fg: usize,
    recorder_fg: usize,
    recorder_fg_waiting: bool,
    warm_count: usize,
    standby_count: usize,
    prior_warm: usize,
    total_warm: usize,
    prior_standby: usize,
) -> (usize, usize) {
    let total_budget = P2PA_WORKER_BG_LIMIT.saturating_sub(client_fg);
    let recorder_budget = P2PA_RECORDER_BG_LIMIT.saturating_sub(recorder_fg);
    let warm_allowed = total_budget
        .saturating_sub(prior_warm)
        .min(warm_count)
        .min(recorder_budget);
    let standby_allowed = if recorder_fg_waiting {
        0
    } else {
        let standby_budget = total_budget.saturating_sub(total_warm);
        standby_budget
            .saturating_sub(prior_standby)
            .min(standby_count)
            .min(recorder_budget.saturating_sub(warm_allowed))
    };
    (warm_allowed, standby_allowed)
}

fn video_draw_rect(video_rect: Rect, raw: Vec2, turns: u16, mode: ScaleMode) -> Rect {
    if mode == ScaleMode::Stretch {
        return video_rect;
    }
    let size = if turns % 2 == 1 {
        Vec2::new(raw.y, raw.x)
    } else {
        raw
    };
    let ratios = video_rect.size() / size;
    let scale = match mode {
        ScaleMode::Fill => ratios.x.max(ratios.y),
        ScaleMode::Fit => ratios.x.min(ratios.y),
        ScaleMode::Stretch => unreachable!(),
    };
    Rect::from_center_size(video_rect.center(), size * scale)
}

fn bright_channel_color(color: [u8; 3]) -> Color32 {
    let lift = |c: u8| ((c as u16 * 65 + 255 * 35) / 100) as u8;
    Color32::from_rgb(lift(color[0]), lift(color[1]), lift(color[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_draw_rect_supports_fit_fill_and_stretch() {
        let tile = Rect::from_min_size(Pos2::new(10., 20.), Vec2::new(400., 300.));
        let raw = Vec2::new(1920., 1080.);

        let fit = video_draw_rect(tile, raw, 0, ScaleMode::Fit);
        assert!((fit.width() - 400.).abs() < 0.01);
        assert!((fit.height() - 225.).abs() < 0.01);

        let fill = video_draw_rect(tile, raw, 0, ScaleMode::Fill);
        assert!((fill.height() - 300.).abs() < 0.01);
        assert!(fill.width() > 400.);

        assert_eq!(video_draw_rect(tile, raw, 0, ScaleMode::Stretch), tile);
        assert_eq!(video_draw_rect(tile, raw, 1, ScaleMode::Stretch), tile);
    }

    #[test]
    fn p2pa_background_prioritizes_warm_prefetch_over_standby_up_to_32() {
        // 16-cam grid: recorder A has 0 fg and 16 standby, recorder B has 0 fg and 16 warm.
        // Per-recorder background cap limits B to 12 warm; A gets remaining 4 standby.
        assert_eq!(
            p2pa_background_allowance(16, 0, false, 0, 16, 0, 12, 0),
            (0, 4)
        );
        assert_eq!(
            p2pa_background_allowance(16, 0, false, 16, 0, 0, 12, 4),
            (12, 0)
        );
        // Same recorder with waiting foreground tiles yields all standby immediately.
        assert_eq!(
            p2pa_background_allowance(8, 8, true, 0, 8, 0, 0, 0),
            (0, 0)
        );
        // Single recorder with 12+ foreground keeps foreground intact and 0 background.
        assert_eq!(
            p2pa_background_allowance(12, 12, false, 4, 4, 0, 0, 0),
            (0, 0)
        );
        // 9-cam grid split across recorders: 9 fg + 9 warm + 14 standby <= 32 worker cap,
        // bounded per-recorder to 12 total streams.
        assert_eq!(
            p2pa_background_allowance(9, 4, false, 4, 10, 0, 9, 0),
            (4, 4)
        );
        assert_eq!(
            p2pa_background_allowance(9, 5, false, 5, 10, 4, 9, 4),
            (5, 2)
        );
        // >32-cam grid: foreground stays intact, background is 0.
        assert_eq!(
            p2pa_background_allowance(36, 16, false, 16, 16, 0, 16, 0),
            (0, 0)
        );
    }

    #[test]
    fn tile_rect_geometry_fits_wall_bounds_for_all_presets_and_custom() {
        let avail = Rect::from_min_size(Pos2::new(280.0, 48.0), Vec2::new(1080.0, 760.0));
        let gap = 5.0_f32;
        let mut specs = all_presets();
        specs.push(make_rect_layout(6, 3, None, None));
        specs.push(make_rect_layout(7, 4, None, None));

        for spec in specs {
            let cols = spec.cols as f32;
            let rows = spec.rows as f32;
            let cell_w = ((avail.width() - gap * (cols - 1.0)) / cols).max(40.0);
            let cell_h = ((avail.height() - gap * (rows - 1.0)) / rows).max(40.0);
            let mut rects = Vec::new();
            for cell in &spec.cells {
                let x0 = avail.left() + (cell.col as f32) * (cell_w + gap);
                let y0 = avail.top() + (cell.row as f32) * (cell_h + gap);
                let w = (cell.col_span as f32) * cell_w
                    + ((cell.col_span.saturating_sub(1)) as f32) * gap;
                let h = (cell.row_span as f32) * cell_h
                    + ((cell.row_span.saturating_sub(1)) as f32) * gap;
                let r = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(w, h));
                assert!(
                    r.width() >= 40.0 && r.height() >= 40.0,
                    "tiny rect in {}",
                    spec.key
                );
                assert!(r.left() >= avail.left() - 0.5 && r.right() <= avail.right() + 1.0);
                assert!(r.top() >= avail.top() - 0.5 && r.bottom() <= avail.bottom() + 1.0);
                rects.push(r);
            }
            // No two tiles should overlap
            for i in 0..rects.len() {
                for j in (i + 1)..rects.len() {
                    let inter = rects[i].intersect(rects[j]);
                    assert!(
                        inter.width() <= 0.1 || inter.height() <= 0.1,
                        "overlapping tiles {i} and {j} in {}",
                        spec.key
                    );
                }
            }
        }
    }

    #[test]
    fn tile_rotation_cycles_cleanly() {
        let mut deg = 0u16;
        let seq: Vec<u16> = (0..5)
            .map(|_| {
                let cur = deg;
                deg = (deg + 90) % 360;
                cur
            })
            .collect();
        assert_eq!(seq, vec![0, 90, 180, 270, 0]);
    }
}
