use super::*;

const STANDBY_SECONDS: u64 = 12;
const STANDBY_LIMIT: usize = 16;
const FREEZE_SECONDS: u64 = 8;

pub(super) struct Standby {
    pub stream: u8,
    pub expires: Instant,
    pub preview: (Instant, Arc<DecodedFrame>),
}

impl ChannelOneApp {
    pub(super) fn collect_pacing(&mut self) -> bool {
        let mut changed = false;
        for src in &self.sources {
            let Some(dev) = src
                .a_client
                .as_ref()
                .and_then(|c| c.recorder(&src.device_sn))
            else {
                continue;
            };
            let key = id_key(&src.source_id);
            let remaining = dev.remaining();
            let map = &mut self.settings.recorder_pacing;
            if map.get(&key).copied().unwrap_or_default() != remaining {
                changed = true;
                if remaining == 0 {
                    map.remove(&key);
                } else {
                    map.insert(key, remaining);
                }
            }
        }
        changed
    }

    pub(super) fn guard_switch(&self, id: &str) {
        if let Some(src) = self.sources.iter().find(|s| s.source_id == id) {
            if let Some(client) = &src.a_client {
                let stable = self.source_transport.contains_key(id)
                    && client
                        .recorder(&src.device_sn)
                        .is_some_and(|r| r.remaining() == 0);
                client.switching(stable);
            }
        }
    }

    pub(super) fn park_camera(&mut self, idx: usize) {
        if !self.settings.warm_standby {
            return;
        }
        let t = &mut self.tiles[idx];
        let (Some(a), Some(at)) = (&t.assignment, t.last_frame_at) else {
            return;
        };
        if at.elapsed().as_secs() >= 5
            || !self.sessions.contains_key(&a.source_id)
            || (self.settings.allow_relay
                && self
                    .sources
                    .iter()
                    .any(|s| s.source_id == a.source_id && s.kind == SourceKind::EasyLive))
            || self.source_transport.get(&a.source_id) == Some(&TransportMode::Relay)
        {
            return;
        }
        let Some(frame) = t.last_frame.take() else {
            return;
        };
        let id = a.source_id.clone();
        self.standby.insert(
            (id.clone(), a.channel),
            Standby {
                stream: a.stream,
                expires: Instant::now() + Duration::from_secs(STANDBY_SECONDS),
                preview: (at, frame),
            },
        );
        self.guard_switch(&id);
    }

    pub(super) fn trim_standby(&mut self) {
        let now = Instant::now();
        self.standby.retain(|(id, ch), s| {
            s.expires > now
                && s.preview.0.elapsed().as_secs() < 5
                && self.sessions.contains_key(id)
                && !self.tiles.iter().take(self.layout.count()).any(|t| {
                    t.assignment
                        .as_ref()
                        .is_some_and(|a| a.source_id == *id && a.channel == *ch)
                })
        });
        while self.standby.len() > STANDBY_LIMIT {
            let key = self
                .standby
                .iter()
                .min_by_key(|(_, s)| s.expires)
                .unwrap()
                .0
                .clone();
            self.standby.remove(&key);
        }
    }

    pub(super) fn restore_preview(&mut self, idx: usize, ctx: &egui::Context) {
        let tile = &mut self.tiles[idx];
        let Some(a) = &tile.assignment else { return };
        let key = (a.source_id.clone(), a.channel);
        let saved = self.standby.remove(&key);
        let prefetched = self.warm.remove(&key);
        if tile.last_frame.is_some() || !self.sessions.contains_key(&a.source_id) {
            return;
        }
        let preview = saved
            .filter(|s| s.expires > Instant::now() && s.stream == a.stream)
            .map(|s| s.preview)
            .or_else(|| {
                prefetched
                    .filter(|(st, _)| *st == a.stream)
                    .and_then(|(_, p)| p)
            });
        if let Some((at, frame)) = preview.filter(|(at, _)| at.elapsed().as_secs() < 5) {
            tile.frame_size = (frame.width, frame.height);
            tile.last_frame = Some(frame);
            tile.texture = None;
            if self.maximized_tile.is_none_or(|m| m == idx) {
                tile.upload(idx, ctx);
            }
            tile.last_frame_at = Some(at);
        }
    }

    pub(super) fn maintain_playback(&mut self, ctx: &egui::Context) {
        if self.collect_pacing() {
            self.save_current_settings();
        }
        let before = self.standby.len();
        self.trim_standby();
        if self.standby.len() != before {
            self.sync_active_session_channels();
        }
        if !self.settings.auto_reconnect {
            return;
        }
        let now = Instant::now();
        let p2pa_ids: HashSet<String> = self
            .sources
            .iter()
            .filter(|s| s.kind == SourceKind::P2pa)
            .map(|s| s.source_id.clone())
            .collect();
        if !(self.tour_active && self.settings.skip_inactive) {
            let mut main_fallback = false;
            for tile in self.tiles.iter_mut().take(self.layout.count()) {
                let Some(a) = tile.assignment.as_mut() else {
                    continue;
                };
                if !tile.auto
                    || a.stream != 0
                    || !p2pa_ids.contains(&a.source_id)
                    || !self.sessions.contains_key(&a.source_id)
                {
                    continue;
                }
                let timed_out = tile.last_frame_at.map_or_else(
                    || tile.started.elapsed().as_secs() >= 18,
                    |at| at.elapsed().as_secs() >= FREEZE_SECONDS,
                );
                if timed_out {
                    diag::log(
                        "p2pa.app",
                        format!(
                            "main_to_sub sid={} ch={} started_s={} last_frame_s={}",
                            diag::short_id(&a.source_id),
                            a.channel,
                            tile.started.elapsed().as_secs(),
                            tile.last_frame_at
                                .map(|at| at.elapsed().as_secs() as i64)
                                .unwrap_or(-1)
                        ),
                    );
                    self.main_failed
                        .insert((a.source_id.clone(), a.channel), now);
                    a.stream = 1;
                    tile.started = now;
                    tile.last_frame_at = None;
                    main_fallback = true;
                }
            }
            if main_fallback {
                self.warm.clear();
                self.sync_active_session_channels();
            }
        }
        // A static scene still produces decoded frames. Duplicates share one request.
        let mut groups: HashMap<Camera, Vec<usize>> = HashMap::new();
        for (idx, tile) in self.tiles.iter().take(self.layout.count()).enumerate() {
            if let Some(a) = &tile.assignment {
                if self.sessions.contains_key(&a.source_id)
                    && self.source_transport.contains_key(&a.source_id)
                {
                    groups
                        .entry((a.source_id.clone(), a.channel))
                        .or_default()
                        .push(idx);
                }
            }
        }
        for ((id, ch), indices) in groups {
            let is_p2pa = p2pa_ids.contains(&id);
            let freeze_secs = if self.tour_active && self.settings.skip_inactive && is_p2pa {
                16
            } else {
                FREEZE_SECONDS
            };
            let start_wait = if is_p2pa { 35 } else { 30 };
            if indices.iter().any(|&i| {
                let t = &self.tiles[i];
                t.last_frame_at.map_or_else(
                    || t.started.elapsed().as_secs() < start_wait,
                    |at| at.elapsed().as_secs() < freeze_secs,
                )
            }) {
                continue;
            }
            let first_idx = indices[0];
            let started_s = self.tiles[first_idx].started.elapsed().as_secs();
            let last_frame_s = self.tiles[first_idx]
                .last_frame_at
                .map(|at| at.elapsed().as_secs() as i64)
                .unwrap_or(-1);
            let mut stream = 1;
            for i in indices {
                let tile = &mut self.tiles[i];
                stream = stream.min(tile.assignment.as_ref().unwrap().stream);
                tile.started = Instant::now();
                tile.last_frame_at = None;
                tile.last_frame = None;
                tile.texture = None;
                tile.frame_size = (0, 0);
            }
            if is_p2pa {
                diag::log(
                    "p2pa.app",
                    format!(
                        "maintain_restart sid={} ch={ch} q={stream} started_s={started_s} last_frame_s={last_frame_s}",
                        diag::short_id(&id)
                    ),
                );
            }
            if self
                .sources
                .iter()
                .any(|s| s.source_id == id && s.kind == SourceKind::Rtsp)
            {
                self.disconnect_source(&id);
                self.ensure_source_connected(&id, ctx);
            } else if let Some(handle) = self.sessions.get(&id) {
                handle.restart_channel((ch, stream));
            }
        }
    }
}
