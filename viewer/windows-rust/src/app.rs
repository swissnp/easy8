//! Channel One native desktop UI built with `eframe` / `egui`.

use crate::decoder::{rotate_rgba, save_png_snapshot, DecodedFrame, Mp4Recorder};
use crate::easylive::{load_countries, CloudAccount, Country, EasyLiveClient};
use crate::layouts::{all_presets, make_rect_layout, resolve_layout, GridLayoutSpec};
use crate::session::{
    spawn_source_session, SessionEvent, SessionHandle, SourceKind, SourceSpec, TransportMode,
};
use crate::settings::{
    default_settings_path, load_settings, save_settings, AppSettings, SavedSource,
};
use crate::settings::{SavedTile, View};
use crate::{p2pa, vault};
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
mod tour;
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

const BG_DARK: Color32 = Color32::from_rgb(15, 20, 26);
const BG_PANEL: Color32 = Color32::from_rgb(18, 25, 32);
const BG_TILE: Color32 = Color32::from_rgb(8, 12, 16);
const BG_TILE_BAR: Color32 = Color32::from_rgb(19, 27, 35);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 50, 62);
const ACCENT_MINT: Color32 = Color32::from_rgb(133, 228, 193);
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 197, 115);
const ACCENT_RED: Color32 = Color32::from_rgb(225, 95, 105);
const TEXT_MAIN: Color32 = Color32::from_rgb(235, 242, 248);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 163, 181);

#[derive(Debug, Clone, PartialEq, Eq)]
struct TileAssignment {
    source_id: String,
    channel: u16,
    stream: u8, // 1 = Substream, 0 = Mainstream
}

struct TileState {
    assignment: Option<TileAssignment>,
    auto: bool,
    started: Instant,
    last_hover: Option<Instant>,
    area: f32,
    rotation_deg: u16, // 0, 90, 180, 270
    texture: Option<TextureHandle>,
    last_frame: Option<DecodedFrame>,
    frame_size: (usize, usize),
    recorder: Option<Mp4Recorder>,
    last_frame_at: Option<Instant>,
}

impl Default for TileState {
    fn default() -> Self {
        Self {
            assignment: None,
            auto: true,
            started: Instant::now(),
            last_hover: None,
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
    sessions: HashMap<String, SessionHandle>,
    source_status: HashMap<String, String>,
    source_transport: HashMap<String, TransportMode>,

    // Async event bus from all session threads
    events_tx: mpsc::Sender<SessionEvent>,
    events_rx: mpsc::Receiver<SessionEvent>,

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
    warm: HashMap<Camera, (u8, Option<(Instant, DecodedFrame)>)>,
    skipped: HashMap<Camera, Instant>,
    main_failed: HashMap<Camera, Instant>,
    quality_dirty: bool,
    last_motion: Instant,
    tour_cursor: Option<Camera>,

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
        #[cfg(windows)]
        if let Some(bytes) = ["LeelawUI.ttf", "tahoma.ttf"].iter().find_map(|file| {
            std::fs::read(
                std::path::PathBuf::from(std::env::var_os("WINDIR")?)
                    .join("Fonts")
                    .join(file),
            )
            .ok()
        }) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("thai".into(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("thai".into());
            cc.egui_ctx.set_fonts(fonts);
        }

        Self::from_settings(&cc.egui_ctx, default_settings_path())
    }

    fn from_settings(ctx: &egui::Context, settings_path: PathBuf) -> Self {
        let settings = load_settings(&settings_path);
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
        let mut app = Self {
            view_name: String::new(),
            pending: HashMap::new(),
            restore_rx,
            a_jobs: HashMap::new(),
            a_recover_after: HashMap::new(),
            failed_restores: HashSet::new(),
            warm: HashMap::new(),
            skipped: HashMap::new(),
            main_failed: HashMap::new(),
            quality_dirty: false,
            last_motion: Instant::now(),
            tour_cursor: None,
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
            sessions: HashMap::new(),
            source_status: HashMap::new(),
            source_transport: HashMap::new(),
            events_tx,
            events_rx,
            tour_active: false,
            tour_page: 0,
            tour_last_tick: Instant::now(),
            banner: "Ready — Sign in to EasyLive or add a LAN / RTSP recorder.".into(),
            banner_is_error: false,
            easylive_modal: EasyLiveLoginModal::new(),
            add_source_modal: AddSourceModal::default(),
            custom_grid_modal: CustomGridModal {
                open: false,
                cols: 4,
                rows: 3,
            },
        };
        app.ensure_tile_pool();
        app.ensure_colors();
        if let Some(view) = app.settings.last_grid.clone() {
            app.load_view(view, true, ctx);
        }
        app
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
            self.banner = "Could not save preferences. Check folder permissions.".into();
            self.banner_is_error = true;
        }
    }

    fn set_layout(&mut self, spec: GridLayoutSpec) {
        self.warm.clear();
        self.layout = spec;
        self.maximized_tile = None;
        self.ensure_tile_pool();
        self.sync_active_session_channels();
        self.save_current_settings();
    }

    fn desired_channels_for_source(&self, source_id: &str) -> Vec<(u16, u8)> {
        let visible_count = self.layout.count();
        let mut out: Vec<(u16, u8)> = Vec::new();
        for idx in 0..visible_count {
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
        for ((sid, ch), (st, _)) in &self.warm {
            if sid == source_id && !out.iter().any(|(c, _)| c == ch) {
                out.push((*ch, *st));
            }
        }
        out.sort_unstable();
        out
    }

    fn sync_active_session_channels(&mut self) {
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
        if let Some(mut handle) = self.sessions.remove(source_id) {
            if let Some(client) = self
                .sources
                .iter()
                .find(|s| s.source_id == source_id)
                .and_then(|s| s.a_client.as_ref())
            {
                client.switching();
            }
            handle.request_stop();
            // A network or FFmpeg shutdown should not stall a page change.
            thread::spawn(move || handle.stop());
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
        self.tour_active = false;
        self.warm.clear();
        self.skipped.clear();
        self.main_failed.clear();
        for slot in self.pending.values_mut() {
            slot.live = false;
        }
        self.banner = "Disconnected all sources.".into();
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
        self.set_tile_camera(tile_idx, source_id, channel, stream);
        self.sync_active_session_channels();
        if !self.sessions.contains_key(source_id) {
            self.ensure_source_connected(source_id, ctx);
        }
    }

    fn set_tile_camera(&mut self, tile_idx: usize, source_id: &str, channel: u16, stream: u8) {
        // Close any active recorder on this tile when switching camera
        if let Some(rec) = self.tiles[tile_idx].recorder.take() {
            let (p, n) = rec.close();
            self.banner = format!("Saved recording ({n} frames): {}", p.display());
            self.banner_is_error = false;
        }
        self.pending.remove(&tile_idx);
        self.warm.remove(&(source_id.to_owned(), channel));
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
        let Some(spec) = self
            .sources
            .iter()
            .find(|s| s.source_id == source_id)
            .cloned()
        else {
            return;
        };
        let n = self.layout.count();
        let stream = self.settings.default_stream;
        for idx in 0..n {
            if let Some(&(ch, _)) = spec.channels.get(idx) {
                self.set_tile_camera(idx, source_id, ch, stream);
            } else {
                self.reset_tile(idx);
            }
        }
        // Publish only the completed grid, never a mix of the two pages.
        self.sync_active_session_channels();
        if !spec.channels.is_empty() && !self.sessions.contains_key(source_id) {
            self.ensure_source_connected(source_id, ctx);
        }
    }

    fn clear_tile(&mut self, idx: usize) {
        self.reset_tile(idx);
        self.sync_active_session_channels();
    }

    fn reset_tile(&mut self, idx: usize) {
        if idx >= self.tiles.len() {
            return;
        }
        if let Some(rec) = self.tiles[idx].recorder.take() {
            let (p, n) = rec.close();
            self.banner = format!("Saved recording ({n} frames): {}", p.display());
            self.banner_is_error = false;
        }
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
        self.sync_a(key, None, false, ctx);
    }

    fn sync_a(&mut self, key: String, login: Option<p2pa::Login>, save: bool, ctx: &egui::Context) {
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
        self.banner = "V3 connected. Syncing P2P(A)…".into();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = login
                .or_else(|| {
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
            let Some(account) = self.accounts.iter().find(|a| account_key(a) == key) else {
                continue;
            };
            let (client, login) = match result {
                Err(error) => {
                    self.banner = format!("V3 connected. {error}");
                    self.banner_is_error = true;
                    continue;
                }
                Ok(value) => value,
            };
            let warn = save
                && self.settings.remembered.contains(&key)
                && !vault::save(&key, account, Some(&login));
            self.banner = format!(
                "Synced {} V3 and {} P2P(A) recorders.",
                account.devices.len(),
                client.devices.len()
            );
            if warn {
                self.banner
                    .push_str(" Could not save A in Credential Manager.");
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
            self.remove_a(&key);
            for dev in &client.devices {
                self.sources.push(SourceSpec {
                    source_id: format!("el-{key}-a-{}", id_key(&dev.id)),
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
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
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
                self.banner =
                    "Could not restore EasyLive. Check connectivity or sign in again.".into();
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
                    self.banner = format!(
                        "Signed in to EasyLive ({acct_name}) — synced {dev_count} recorder(s)."
                    );
                    if let Some(login) = login {
                        self.sync_a(key, Some(login), saved, ctx);
                    }
                    self.banner_is_error = remember && !saved;
                    if self.banner_is_error {
                        self.banner="Signed in, but Windows Credential Manager could not save this session.".into();
                    }
                }
                Err(err) => {
                    self.easylive_modal.error = err;
                }
            }
        }

        // Drain session events (bounded per UI frame for smoothness)
        for _ in 0..128 {
            let Ok(ev) = self.events_rx.try_recv() else {
                break;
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
                } => {
                    if let Some((_, preview)) = self.warm.get_mut(&(source_id.clone(), channel)) {
                        *preview = Some((Instant::now(), frame));
                        continue;
                    }
                    let visible = self.layout.count();
                    for idx in 0..visible {
                        let matches = self.tiles[idx]
                            .assignment
                            .as_ref()
                            .map(|a| a.source_id == source_id && a.channel == channel)
                            .unwrap_or(false);
                        if !matches {
                            continue;
                        }
                        let rotated = rotate_rgba(&frame, self.tiles[idx].rotation_deg);
                        if let Some(rec) = &self.tiles[idx].recorder {
                            let _ = rec.write_frame(&rotated);
                        }
                        let color_img = ColorImage::from_rgba_unmultiplied(
                            [rotated.width, rotated.height],
                            &rotated.rgba,
                        );
                        let tex_name = format!("tile_{idx}");
                        if let Some(tex) = &mut self.tiles[idx].texture {
                            tex.set(color_img, TextureOptions::LINEAR);
                        } else {
                            self.tiles[idx].texture =
                                Some(ctx.load_texture(tex_name, color_img, TextureOptions::LINEAR));
                        }
                        self.tiles[idx].frame_size = (rotated.width, rotated.height);
                        self.tiles[idx].last_frame = Some(rotated);
                        self.tiles[idx].last_frame_at = Some(Instant::now());
                    }
                }
                SessionEvent::Stopped { source_id, message } => {
                    if message == "Disconnected." {
                        continue;
                    }
                    self.sessions.remove(&source_id);
                    self.source_transport.remove(&source_id);
                    self.source_status.insert(source_id, message.clone());
                    if message != "Disconnected." {
                        self.banner = message;
                        self.banner_is_error = true;
                    }
                }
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
            self.banner = "No decoded video frame available to snapshot yet.".into();
            self.banner_is_error = true;
            return;
        };
        let ts = Local::now().format("%Y%m%d_%H%M%S");
        let ch = self.tiles[tile_idx]
            .assignment
            .as_ref()
            .map(|a| a.channel)
            .unwrap_or(1);
        let path = Self::snapshot_dir().join(format!("ch{ch:02}_{ts}.png"));
        match save_png_snapshot(&frame, &path) {
            Ok(()) => {
                self.banner = format!("Snapshot saved: {}", path.display());
                self.banner_is_error = false;
            }
            Err(e) => {
                self.banner = e;
                self.banner_is_error = true;
            }
        }
    }

    fn toggle_recording(&mut self, tile_idx: usize) {
        if tile_idx >= self.tiles.len() {
            return;
        }
        if let Some(rec) = self.tiles[tile_idx].recorder.take() {
            let (p, n) = rec.close();
            self.banner = format!("Recording saved ({n} frames): {}", p.display());
            self.banner_is_error = false;
            return;
        }
        let ts = Local::now().format("%Y%m%d_%H%M%S");
        let ch = self.tiles[tile_idx]
            .assignment
            .as_ref()
            .map(|a| a.channel)
            .unwrap_or(1);
        let path = Self::recording_dir().join(format!("ch{ch:02}_{ts}.mp4"));
        self.tiles[tile_idx].recorder = Some(Mp4Recorder::new(path.clone()));
        self.banner = format!("Recording MP4 to {}…", path.display());
        self.banner_is_error = false;
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(12, 8))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Channel One")
                            .size(18.0)
                            .strong()
                            .color(TEXT_MAIN),
                    );

                    // Transport badge
                    let (badge_txt, badge_bg, badge_fg) = match self.aggregate_transport() {
                        TransportMode::Direct => {
                            ("DIRECT", Color32::from_rgb(22, 46, 40), ACCENT_MINT)
                        }
                        TransportMode::Relay => {
                            ("RELAY", Color32::from_rgb(54, 40, 20), ACCENT_AMBER)
                        }
                        TransportMode::None => ("IDLE", Color32::from_rgb(28, 36, 46), TEXT_MUTED),
                    };
                    Frame::new()
                        .fill(badge_bg)
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.label(RichText::new(badge_txt).size(11.0).strong().color(badge_fg));
                        });

                    ui.separator();

                    // Layout selector
                    ui.label(RichText::new("Grid:").color(TEXT_MUTED));
                    let presets = all_presets();
                    let current_label = self.layout.label.clone();
                    egui::ComboBox::from_id_salt("grid_layout_combo")
                        .selected_text(current_label)
                        .width(155.0)
                        .show_ui(ui, |ui| {
                            for p in presets {
                                if ui
                                    .selectable_label(self.layout.key == p.key, &p.label)
                                    .clicked()
                                {
                                    self.set_layout(p);
                                }
                            }
                            ui.separator();
                            if ui.button("Custom Cols × Rows…").clicked() {
                                self.custom_grid_modal.cols = self.layout.cols;
                                self.custom_grid_modal.rows = self.layout.rows;
                                self.custom_grid_modal.open = true;
                            }
                        });

                    self.views_menu(ui, ctx);
                    let quality = if self.settings.auto_quality {
                        "Auto quality"
                    } else if self.settings.default_stream == 0 {
                        "Mainstream"
                    } else {
                        "Substream"
                    };
                    egui::ComboBox::from_id_salt("quality")
                        .selected_text(quality)
                        .show_ui(ui, |ui| {
                            for (label, auto, stream) in [
                                ("Auto quality", true, 1),
                                ("Mainstream", false, 0),
                                ("Substream", false, 1),
                            ] {
                                if ui.selectable_label(quality == label, label).clicked() {
                                    self.settings.auto_quality = auto;
                                    self.settings.default_stream = stream;
                                    self.update_quality(true);
                                    self.save_current_settings();
                                }
                            }
                        });
                    if ui
                        .selectable_label(
                            self.settings.fill,
                            if self.settings.fill { "Fill" } else { "Fit" },
                        )
                        .on_hover_text("Toggle Fit / Fill")
                        .clicked()
                    {
                        self.settings.fill = !self.settings.fill;
                        self.save_current_settings();
                    }
                    ui.separator();

                    // Auto-Rotate Patrol Tour controls
                    let tour_btn_text = if self.tour_active {
                        "⏹ Stop Tour"
                    } else {
                        "▶ Auto-Rotate"
                    };
                    if ui
                        .selectable_label(self.tour_active, RichText::new(tour_btn_text).strong())
                        .clicked()
                    {
                        self.tour_active = !self.tour_active;
                        if self.tour_active {
                            self.apply_tour_page(self.tour_page, ctx);
                        } else {
                            self.stop_tour();
                        }
                    }
                    ui.menu_button("Rotation", |ui| {
                        let mut changed = ui
                            .checkbox(&mut self.settings.skip_inactive, "Skip inactive cameras")
                            .changed();
                        changed |= ui
                            .checkbox(&mut self.settings.always_fill, "Always fill grid")
                            .changed();
                        let prefetch_changed = ui
                            .checkbox(&mut self.settings.prefetch, "Prefetch next page")
                            .changed();
                        if changed || prefetch_changed {
                            self.warm.clear();
                            if changed {
                                self.skipped.clear();
                                self.main_failed.clear();
                                if self.tour_active {
                                    self.apply_tour_page(self.tour_page, ctx);
                                }
                            }
                            self.sync_active_session_channels();
                            self.save_current_settings();
                        }
                    });

                    if ui
                        .add(
                            egui::DragValue::new(&mut self.settings.rotate_interval)
                                .range(3..=300)
                                .suffix("s")
                                .speed(1),
                        )
                        .changed()
                    {
                        self.warm.clear();
                        self.sync_active_session_channels();
                        self.save_current_settings();
                    }

                    egui::ComboBox::from_id_salt("tour_scope_combo")
                        .selected_text(if self.settings.rotate_scope == "selected" {
                            "Selected Src"
                        } else {
                            "All Sources"
                        })
                        .width(96.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    self.settings.rotate_scope == "all",
                                    "All Sources",
                                )
                                .clicked()
                            {
                                self.settings.rotate_scope = "all".into();
                                if self.tour_active {
                                    self.apply_tour_page(0, ctx);
                                }
                                self.save_current_settings();
                            }
                            if ui
                                .selectable_label(
                                    self.settings.rotate_scope == "selected",
                                    "Selected Src",
                                )
                                .clicked()
                            {
                                self.settings.rotate_scope = "selected".into();
                                if self.tour_active {
                                    self.apply_tour_page(0, ctx);
                                }
                                self.save_current_settings();
                            }
                        });

                    let pages = self.tour_total_pages();
                    if ui.small_button("◀").clicked() {
                        let prev = if self.tour_page == 0 {
                            pages.saturating_sub(1)
                        } else {
                            self.tour_page - 1
                        };
                        self.apply_tour_page(prev, ctx);
                    }
                    ui.label(
                        RichText::new(format!("{}/{pages}", (self.tour_page % pages) + 1))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    if ui.small_button("▶").clicked() {
                        self.apply_tour_page(self.tour_page + 1, ctx);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(if self.fullscreen {
                                "Exit Full"
                            } else {
                                "Fullscreen"
                            })
                            .clicked()
                        {
                            self.fullscreen = !self.fullscreen;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                                self.fullscreen,
                            ));
                        }
                        if ui
                            .button(if self.show_sidebar {
                                "Hide Sources"
                            } else {
                                "Show Sources"
                            })
                            .clicked()
                        {
                            self.show_sidebar = !self.show_sidebar;
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_sidebar || self.fullscreen {
            return;
        }
        egui::SidePanel::left("sources_sidebar")
            .default_width(270.0)
            .min_width(220.0)
            .max_width(380.0)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::same(10))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new("+ EasyLive").color(ACCENT_MINT).strong())
                        .clicked()
                    {
                        self.easylive_modal.open = true;
                        self.easylive_modal.error.clear();
                    }
                    if ui.button("+ LAN / RTSP").clicked() {
                        self.add_source_modal.open = true;
                        self.add_source_modal.error.clear();
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.small_button("Disconnect All").clicked() {
                        self.disconnect_all();
                    }
                    if ui
                        .checkbox(&mut self.settings.auto_reconnect, "Auto-reconnect")
                        .changed()
                    {
                        self.save_current_settings();
                    }
                });
                if ui
                    .checkbox(
                        &mut self.settings.allow_relay,
                        "Allow V3 cloud relay fallback",
                    )
                    .changed()
                {
                    self.save_current_settings();
                }
                if ui
                    .checkbox(
                        &mut self.settings.rotate_pause_maximized,
                        "Pause tour while maximized",
                    )
                    .changed()
                {
                    self.save_current_settings();
                }

                ui.separator();

                if !self.failed_restores.is_empty()
                    && ui.button("Forget unavailable sign-ins").clicked()
                {
                    let mut deleted = true;
                    for key in self.failed_restores.drain() {
                        self.settings.remembered.retain(|k| *k != key);
                        deleted &= vault::delete(&key);
                    }
                    self.save_current_settings();
                    self.banner = if deleted {
                        "Forgot unavailable sign-ins."
                    } else {
                        "Check Credential Manager for remaining ChannelOne entries."
                    }
                    .into();
                    self.banner_is_error = !deleted;
                }
                // Signed-in EasyLive accounts
                if !self.accounts.is_empty() {
                    ui.label(
                        RichText::new("EasyLive Accounts")
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    let mut signout_idx = None;
                    for (idx, acct) in self.accounts.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{} ({})", acct.account, acct.country.abbr))
                                    .size(12.0),
                            );
                            if ui.small_button("Sign Out").clicked() {
                                signout_idx = Some(idx);
                            }
                        });
                    }
                    if let Some(idx) = signout_idx {
                        if self.tour_active {
                            self.stop_tour();
                        }
                        let mut acct = self.accounts.remove(idx);
                        let key = account_key(&acct);
                        self.a_jobs.remove(&key);
                        let removed =
                            !self.settings.remembered.contains(&key) || vault::delete(&key);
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
                            "Signed out of EasyLive."
                        } else {
                            "Signed out. Remove the saved session in Windows Credential Manager."
                        }
                        .into();
                        self.banner_is_error = !removed;
                    }
                    ui.separator();
                }

                ui.label(
                    RichText::new(format!("Sources & Channels ({})", self.sources.len()))
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);

                let mut color_changed = false;
                let mut action_assign: Option<(String, u16)> = None;
                let mut action_fill: Option<String> = None;
                let mut action_disconnect: Option<String> = None;
                let mut action_remove: Option<String> = None;
                let mut action_select_src: Option<String> = None;

                ScrollArea::vertical().show(ui, |ui| {
                    if self.sources.is_empty() {
                        ui.label(
                            RichText::new(
                                "No sources yet.\nClick '+ EasyLive' or '+ LAN / RTSP' above.",
                            )
                            .color(TEXT_MUTED)
                            .size(12.0),
                        );
                    }
                    for src in &self.sources {
                        let is_connected = self.sessions.contains_key(&src.source_id);
                        let is_selected =
                            self.selected_source_id.as_deref() == Some(src.source_id.as_str());
                        let kind_tag = match src.kind {
                            SourceKind::EasyLive => "V3",
                            SourceKind::P2pa => "P2P(A)",
                            SourceKind::Lan => "LAN",
                            SourceKind::Rtsp => "RTSP",
                        };
                        let tr_tag = match self.source_transport.get(&src.source_id) {
                            Some(TransportMode::Direct) => " [DIRECT]",
                            Some(TransportMode::Relay) => " [RELAY]",
                            _ => "",
                        };
                        let header = format!("[{kind_tag}] {}{tr_tag}", src.name);
                        let id = ui.make_persistent_id(&src.source_id);
                        egui::collapsing_header::CollapsingState::load_with_default_open(
                            ctx, id, true,
                        )
                        .show_header(ui, |ui| {
                            let color = self
                                .settings
                                .colors
                                .entry(id_key(&src.source_id))
                                .or_insert(COLORS[0]);
                            color_changed |= ui
                                .color_edit_button_srgb(color)
                                .on_hover_text("Source color")
                                .changed();
                            let label_color = if is_connected {
                                ACCENT_MINT
                            } else if is_selected {
                                TEXT_MAIN
                            } else {
                                Color32::from_rgb(200, 214, 226)
                            };
                            if ui
                                .selectable_label(
                                    is_selected,
                                    RichText::new(header).color(label_color).size(12.5),
                                )
                                .clicked()
                            {
                                action_select_src = Some(src.source_id.clone());
                            }
                        })
                        .body(|ui| {
                            if let Some(st) = self.source_status.get(&src.source_id) {
                                ui.label(RichText::new(st).size(11.0).color(TEXT_MUTED));
                            }
                            ui.horizontal(|ui| {
                                if ui.small_button("Fill Grid").clicked() {
                                    action_fill = Some(src.source_id.clone());
                                }
                                if is_connected {
                                    if ui.small_button("Disconnect").clicked() {
                                        action_disconnect = Some(src.source_id.clone());
                                    }
                                }
                                if matches!(src.kind, SourceKind::Lan | SourceKind::Rtsp) {
                                    if ui.small_button("Remove").clicked() {
                                        action_remove = Some(src.source_id.clone());
                                    }
                                }
                            });
                            for &(ch, ref cap) in &src.channels {
                                let response = ui.add(
                                    egui::Button::new(
                                        RichText::new(format!("Ch {ch:02} · {cap}")).size(12.),
                                    )
                                    .sense(Sense::click_and_drag()),
                                );
                                response.dnd_set_drag_payload(CameraDrag::Camera((
                                    src.source_id.clone(),
                                    ch,
                                )));
                                if response.clicked() {
                                    action_assign = Some((src.source_id.clone(), ch));
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });

                if color_changed {
                    self.save_current_settings();
                }
                if let Some(sid) = action_select_src {
                    self.selected_source_id = Some(sid);
                    if self.tour_active && self.settings.rotate_scope == "selected" {
                        self.apply_tour_page(0, ctx);
                    }
                }
                if (action_assign.is_some() || action_fill.is_some()) && self.tour_active {
                    self.stop_tour();
                }
                if let Some((sid, ch)) = action_assign {
                    let target_tile = self.selected_tile;
                    let stream = self.settings.default_stream;
                    self.assign_channel_to_tile(target_tile, &sid, ch, stream, ctx);
                    // Advance selected tile for fast multi-camera click assignment
                    self.selected_tile = (target_tile + 1) % self.layout.count().max(1);
                }
                if let Some(sid) = action_fill {
                    self.fill_grid_from_source(&sid, ctx);
                }
                if let Some(sid) = action_disconnect {
                    self.disconnect_source(&sid);
                }
                if let Some(sid) = action_remove {
                    self.disconnect_source(&sid);
                    self.sources.retain(|s| s.source_id != sid);
                    for i in 0..self.tiles.len() {
                        if self.tiles[i]
                            .assignment
                            .as_ref()
                            .map(|a| a.source_id == sid)
                            .unwrap_or(false)
                        {
                            self.clear_tile(i);
                        }
                    }
                    self.save_current_settings();
                }
            });
    }

    fn render_video_wall(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(6)))
            .show(ctx, |ui| {
                let avail = ui.available_rect_before_wrap();
                let gap = 2.0;

                if let Some(max_idx) = self.maximized_tile {
                    self.render_single_tile(ui, ctx, max_idx, avail);
                    return;
                }

                let cols = self.layout.cols.max(1) as f32;
                let rows = self.layout.rows.max(1) as f32;
                let cell_w = ((avail.width() - gap * (cols - 1.0)) / cols).max(40.0);
                let cell_h = ((avail.height() - gap * (rows - 1.0)) / rows).max(40.0);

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
        let is_selected = self.selected_tile == idx;
        let border_color = if is_selected {
            ACCENT_MINT
        } else {
            BORDER_SUBTLE
        };
        let border_width: f32 = if is_selected { 2.0_f32 } else { 1.0_f32 };

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, CornerRadius::ZERO, BG_TILE);
        let video_rect = rect.shrink(1.);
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
        if resp.clicked() {
            self.selected_tile = idx;
        }
        if resp.double_clicked() {
            self.selected_tile = idx;
            self.maximized_tile = if self.maximized_tile == Some(idx) {
                None
            } else {
                Some(idx)
            };
            self.quality_dirty = true;
            self.last_motion = Instant::now();
        }
        let tile = &mut self.tiles[idx];
        let area = video_rect.width() * video_rect.height();
        if (tile.area - area).abs() > 1. {
            tile.area = area;
            self.quality_dirty = true;
            self.last_motion = Instant::now();
        }
        if let Some(tex) = &tile.texture {
            let size = tex.size_vec2();
            let ratios = video_rect.size() / size;
            let scale = if self.settings.fill {
                ratios.x.max(ratios.y)
            } else {
                ratios.x.min(ratios.y)
            };
            let draw = Rect::from_center_size(video_rect.center(), size * scale);
            painter.image(
                tex.id(),
                draw,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        } else {
            let msg = tile
                .assignment
                .as_ref()
                .map(|a| {
                    self.source_status
                        .get(&a.source_id)
                        .cloned()
                        .unwrap_or_else(|| "Waiting for video…".into())
                })
                .unwrap_or_else(|| format!("{:02}", idx + 1));
            painter.text(
                video_rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(12.),
                TEXT_MUTED,
            );
        }
        let Some(a) = tile.assignment.clone() else {
            painter.rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(border_width, border_color),
                egui::StrokeKind::Inside,
            );
            return;
        };
        let src = self.sources.iter().find(|s| s.source_id == a.source_id);
        let name = src.map_or("Camera", |s| s.name.as_str());
        let color = self
            .settings
            .colors
            .get(&id_key(&a.source_id))
            .copied()
            .unwrap_or(COLORS[0]);
        let label = format!("Ch {:02} · {}", a.channel, name);
        if let Some(s) = src {
            resp.clone()
                .on_hover_text_at_pointer(s.channel_name(a.channel));
        }
        let reserve = if tile.recorder.is_some() { 35. } else { 10. };
        let mut job = egui::text::LayoutJob::simple_singleline(
            label,
            egui::FontId::proportional(11.),
            TEXT_MAIN,
        );
        job.wrap.max_width = (rect.width() - reserve - 13.).clamp(12., 250.);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.fonts(|f| f.layout_job(job));
        let badge = Rect::from_min_size(
            rect.min + Vec2::splat(5.),
            galley.size() + Vec2::new(12., 6.),
        );
        painter.rect_filled(badge, CornerRadius::same(4), Color32::from_black_alpha(177));
        painter.rect_filled(
            Rect::from_min_size(badge.min, Vec2::new(3., badge.height())),
            1.,
            Color32::from_rgb(color[0], color[1], color[2]),
        );
        painter.galley(badge.min + Vec2::new(7., 3.), galley, TEXT_MAIN);
        if tile.recorder.is_some() {
            painter.circle_filled(rect.right_top() + Vec2::new(-12., 12.), 5., ACCENT_RED);
        }
        let hovered = ui.rect_contains_pointer(video_rect);
        if hovered && ctx.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_pressed()) {
            tile.last_hover = Some(Instant::now());
        }
        let show = hovered
            && tile
                .last_hover
                .is_some_and(|time| time.elapsed().as_millis() < 2200);
        let mut snap = false;
        let mut record = false;
        let mut clear = false;
        if show && rect.height() > 52. {
            ctx.request_repaint_after(Duration::from_millis(250));
            let bar = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 26.), rect.max);
            painter.rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(205));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(bar.shrink(3.))
                    .id_salt(("bar", idx)),
                |ui| {
                    ui.set_clip_rect(bar);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        clear = ui.small_button("×").clicked();
                        if rect.width() > 105. {
                            record = ui
                                .small_button(if tile.recorder.is_some() {
                                    "Stop"
                                } else {
                                    "Rec"
                                })
                                .clicked();
                            snap = ui.small_button("Snap").clicked();
                        }
                        if src.is_some_and(|s| s.kind != SourceKind::Rtsp) {
                            if ui
                                .small_button(if a.stream == 0 { "HD" } else { "Sub" })
                                .clicked()
                            {
                                tile.auto = false;
                                tile.assignment.as_mut().unwrap().stream = 1 - a.stream;
                                tile.started = Instant::now();
                                tile.last_frame_at = None;
                                self.quality_dirty = true;
                            }
                            if rect.width() > 225.
                                && ui.selectable_label(tile.auto, "Auto").clicked()
                            {
                                tile.auto = !tile.auto;
                                self.quality_dirty = true;
                            }
                        }
                        if ui.small_button("↻").clicked() {
                            tile.rotation_deg = (tile.rotation_deg + 90) % 360;
                        }
                        if rect.width() > 320. {
                            match self.source_transport.get(&a.source_id) {
                                Some(TransportMode::Direct) => {
                                    ui.colored_label(ACCENT_MINT, "DIRECT");
                                }
                                Some(TransportMode::Relay) => {
                                    ui.colored_label(ACCENT_AMBER, "RELAY");
                                }
                                _ => {}
                            }
                        }
                    });
                },
            );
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
        let stroke = if resp.dnd_hover_payload::<CameraDrag>().is_some() {
            Stroke::new(3.0_f32, ACCENT_MINT)
        } else {
            Stroke::new(border_width, border_color)
        };
        painter.rect_stroke(rect, CornerRadius::ZERO, stroke, egui::StrokeKind::Inside);
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::symmetric(12, 5))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let color = if self.banner_is_error {
                        ACCENT_RED
                    } else {
                        TEXT_MUTED
                    };
                    ui.label(RichText::new(&self.banner).size(12.0).color(color));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(
                                "Double-click tile: Maximize · F11: Fullscreen · Esc: Restore",
                            )
                            .size(11.0)
                            .color(Color32::from_rgb(102, 120, 136)),
                        );
                    });
                });
            });
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        // 1. EasyLive Account Sign-In Modal
        if self.easylive_modal.open {
            let mut open = self.easylive_modal.open;
            egui::Window::new("EasyLive · V3 and P2P(A)")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(380.0)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(
                            "Keep me signed in saves V3 in Windows Credential Manager. Syncing P2P(A) also saves the account password there after success. Video keys stay in memory.",
                        )
                        .size(11.5)
                        .color(TEXT_MUTED),
                    );
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("Search Country:");
                        ui.text_edit_singleline(&mut self.easylive_modal.country_filter);
                    });

                    let filter = self.easylive_modal.country_filter.trim().to_ascii_lowercase();
                    let cur_label = self
                        .easylive_modal
                        .countries
                        .get(self.easylive_modal.selected_country_idx)
                        .map(Country::label)
                        .unwrap_or_else(|| "Select country".into());

                    egui::ComboBox::from_id_salt("el_country_combo")
                        .selected_text(cur_label)
                        .width(340.0)
                        .show_ui(ui, |ui| {
                            for (i, c) in self.easylive_modal.countries.iter().enumerate() {
                                let lbl = c.label();
                                if !filter.is_empty()
                                    && !lbl.to_ascii_lowercase().contains(&filter)
                                {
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
                            ui.label("Account / Email:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.easylive_modal.account)
                                    .desired_width(230.0),
                            );
                            ui.end_row();

                            ui.label("Password:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.easylive_modal.password)
                                    .password(true)
                                    .desired_width(230.0),
                            );
                            ui.end_row();

                            ui.label("Video Key (optional):");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.easylive_modal.decrypt_key)
                                    .password(true)
                                    .desired_width(230.0)
                                    .hint_text("Only if stream encryption enabled"),
                            );
                            ui.end_row();
                        });

                    ui.add_enabled(!self.easylive_modal.busy, egui::Checkbox::new(
                        &mut self.easylive_modal.include_a, "Also sync Easy7 P2P(A) · direct only"));
                    ui.add_enabled(!self.easylive_modal.busy,egui::Checkbox::new(&mut self.easylive_modal.remember,"Keep me signed in on this PC"));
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
                        if ui
                            .add_enabled(
                                can_submit,
                                egui::Button::new(if self.easylive_modal.busy {
                                    "Signing in…"
                                } else {
                                    "Sign In & Sync Recorders"
                                }),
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
                                        .map(|a| (a, dkey, include_a.then(|| p2pa::Login {
                                            username: acct.trim().into(), password: pass, region: country.abbr,
                                        })));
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
            egui::Window::new("Add LAN NVR or RTSP Camera")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(370.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.add_source_modal.is_rtsp,
                            false,
                            "Tiandy LAN Recorder",
                        );
                        ui.selectable_value(
                            &mut self.add_source_modal.is_rtsp,
                            true,
                            "RTSP / Direct URL",
                        );
                    });
                    ui.separator();

                    egui::Grid::new("add_src_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Display Name:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_source_modal.name)
                                    .desired_width(220.0)
                                    .hint_text("e.g. Office NVR"),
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
                                ui.label("Host / IP:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.add_source_modal.host)
                                        .desired_width(220.0),
                                );
                                ui.end_row();

                                ui.label("Port:");
                                ui.add(
                                    egui::DragValue::new(&mut self.add_source_modal.port)
                                        .range(1..=65535),
                                );
                                ui.end_row();

                                ui.label("Username:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.add_source_modal.username)
                                        .desired_width(220.0),
                                );
                                ui.end_row();

                                ui.label("Password:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.add_source_modal.password)
                                        .password(true)
                                        .desired_width(220.0)
                                        .hint_text("Kept in memory only"),
                                );
                                ui.end_row();

                                ui.label("Channels:");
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
                    if ui.button("Add Source").clicked() {
                        should_add = true;
                    }
                });
            self.add_source_modal.open = open;

            if should_add {
                let id = format!("src-{}", Local::now().timestamp_millis());
                if self.add_source_modal.is_rtsp {
                    let url = self.add_source_modal.rtsp_url.trim().to_string();
                    if url.is_empty() {
                        self.add_source_modal.error = "Enter an RTSP stream URL.".into();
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
                        self.add_source_modal.error =
                            "Enter the LAN recorder IP or hostname.".into();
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
            egui::Window::new("Custom Grid Layout")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Columns:");
                        ui.add(egui::DragValue::new(&mut self.custom_grid_modal.cols).range(1..=8));
                        ui.label("×  Rows:");
                        ui.add(egui::DragValue::new(&mut self.custom_grid_modal.rows).range(1..=8));
                    });
                    let total = self.custom_grid_modal.cols * self.custom_grid_modal.rows;
                    ui.label(
                        RichText::new(format!(
                            "Preview: {}×{} ({total} tiles)",
                            self.custom_grid_modal.cols, self.custom_grid_modal.rows
                        ))
                        .color(ACCENT_MINT),
                    );
                    ui.add_space(6.0);
                    if ui.button("Apply Custom Grid").clicked() {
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
        self.drain_events(ctx);

        // Keyboard shortcuts: F11 fullscreen, Esc restore maximized / exit fullscreen
        ctx.input(|i| {
            if i.key_pressed(egui::Key::F11) {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
            }
            if i.key_pressed(egui::Key::Escape) {
                if self.maximized_tile.is_some() {
                    self.maximized_tile = None;
                } else if self.fullscreen {
                    self.fullscreen = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
            }
        });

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
        self.render_sidebar(ctx);
        self.render_status_bar(ctx);
        self.render_video_wall(ctx);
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
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Close all active recorders cleanly
        for tile in &mut self.tiles {
            if let Some(rec) = tile.recorder.take() {
                rec.close();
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

fn configure_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_PANEL;
    visuals.panel_fill = BG_DARK;
    visuals.faint_bg_color = BG_TILE_BAR;
    visuals.extreme_bg_color = BG_TILE;
    visuals.selection.bg_fill = Color32::from_rgb(35, 65, 60);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_MINT);
    ctx.set_visuals(visuals);
}

#[cfg(test)]
mod tests {
    use super::*;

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
