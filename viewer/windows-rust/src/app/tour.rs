use super::*;

fn page_items(list: &[Camera], start: usize, size: usize, fill: bool) -> Vec<Camera> {
    if list.is_empty() {
        return vec![];
    }
    let start = start % list.len();
    let count = if fill {
        size
    } else {
        size.min(list.len() - start)
    };
    (0..count)
        .map(|i| list[(start + i) % list.len()].clone())
        .collect()
}
fn quality(area: f32, current: u8, zoom: Option<bool>) -> u8 {
    let large = zoom.unwrap_or(
        area >= if current == 0 {
            560. * 315.
        } else {
            640. * 360.
        },
    );
    if large {
        0
    } else {
        1
    }
}

impl ChannelOneApp {
    pub(super) fn preferred_stream(&self, idx: usize, sid: &str, ch: u16) -> u8 {
        if self
            .sources
            .iter()
            .any(|s| s.source_id == sid && s.kind == SourceKind::Rtsp)
        {
            return 1;
        }
        if self
            .main_failed
            .get(&(sid.into(), ch))
            .is_some_and(|t| t.elapsed().as_secs() < 60)
        {
            return 1;
        }
        let t = &self.tiles[idx];
        quality(
            t.area,
            t.assignment.as_ref().map_or(1, |a| a.stream),
            self.maximized_tile.map(|m| m == idx),
        )
    }

    pub(super) fn update_quality(&mut self, force: bool) {
        let mut changed = false;
        for i in 0..self.layout.count() {
            if force {
                self.tiles[i].auto = self.settings.auto_quality;
            }
            let Some(a) = self.tiles[i].assignment.as_ref() else {
                continue;
            };
            let stream = if self.tiles[i].auto {
                self.preferred_stream(i, &a.source_id, a.channel)
            } else if force {
                self.settings.default_stream
            } else {
                continue;
            };
            if a.stream != stream {
                self.tiles[i].assignment.as_mut().unwrap().stream = stream;
                self.tiles[i].started = Instant::now();
                self.tiles[i].last_frame_at = None;
                changed = true;
            }
        }
        if changed || force {
            self.warm.clear();
            self.sync_active_session_channels();
        }
    }

    fn grid_sources(&self) -> HashSet<String> {
        self.tiles
            .iter()
            .take(self.layout.count())
            .filter_map(|t| t.assignment.as_ref().map(|a| a.source_id.clone()))
            .collect()
    }

    pub(super) fn is_hidden_from_rotate(&self, source_id: &str, ch: u16) -> bool {
        self.settings
            .hidden_rotate_cameras
            .get(&id_key(source_id))
            .is_some_and(|list| list.contains(&ch))
    }

    pub(super) fn hidden_rotate_count(&self) -> usize {
        self.settings
            .hidden_rotate_cameras
            .values()
            .map(Vec::len)
            .sum()
    }

    pub(super) fn set_hidden_from_rotate(
        &mut self,
        source_id: &str,
        ch: u16,
        hidden: bool,
        ctx: &egui::Context,
    ) {
        let key = id_key(source_id);
        let changed = if hidden {
            let entry = self
                .settings
                .hidden_rotate_cameras
                .entry(key)
                .or_default();
            if entry.contains(&ch) {
                false
            } else {
                entry.push(ch);
                entry.sort_unstable();
                true
            }
        } else if let Some(entry) = self.settings.hidden_rotate_cameras.get_mut(&key) {
            let before = entry.len();
            entry.retain(|c| *c != ch);
            let removed = entry.len() != before;
            if entry.is_empty() {
                self.settings.hidden_rotate_cameras.remove(&key);
            }
            removed
        } else {
            false
        };
        if !changed {
            return;
        }
        self.apply_hidden_rotate_change(ctx);
    }

    fn apply_hidden_rotate_change(&mut self, ctx: &egui::Context) {
        self.warm.clear();
        if self.tour_active {
            let size = self.layout.count();
            let hidden_slots: Vec<usize> = self
                .tiles
                .iter()
                .take(size)
                .enumerate()
                .filter_map(|(i, t)| {
                    t.assignment
                        .as_ref()
                        .filter(|a| self.is_hidden_from_rotate(&a.source_id, a.channel))
                        .map(|_| i)
                })
                .collect();
            if !hidden_slots.is_empty() {
                let list = self.tour_playlist();
                if list.is_empty() {
                    self.apply_tour_page(0, ctx);
                } else {
                    let visible: HashSet<Camera> = self
                        .tiles
                        .iter()
                        .take(size)
                        .enumerate()
                        .filter(|(i, _)| !hidden_slots.contains(i))
                        .filter_map(|(_, t)| {
                            t.assignment
                                .as_ref()
                                .map(|a| (a.source_id.clone(), a.channel))
                        })
                        .collect();
                    let start = self
                        .tour_cursor
                        .as_ref()
                        .and_then(|p| list.iter().position(|x| p == x))
                        .map_or(0, |i| i + 1);
                    let ordered = page_items(&list, start, list.len(), true);
                    let available: Vec<_> = ordered
                        .iter()
                        .filter(|p| !visible.contains(*p))
                        .cloned()
                        .collect();
                    let mut updates = Vec::with_capacity(hidden_slots.len());
                    for (k, slot) in hidden_slots.into_iter().enumerate() {
                        let next = available.get(k).cloned().or_else(|| {
                            (self.settings.always_fill && !ordered.is_empty())
                                .then(|| ordered[k % ordered.len()].clone())
                        });
                        if let Some(cam) = &next {
                            self.tour_cursor = Some(cam.clone());
                        }
                        updates.push((slot, next));
                    }
                    self.replace_slots(updates, false, ctx);
                }
            } else {
                self.sync_active_session_channels();
            }
        } else {
            self.sync_active_session_channels();
        }
        self.save_current_settings();
    }

    pub(super) fn tour_scope_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang();
        let mut changed = false;
        let mut hidden_changed = false;
        for (id, title) in [
            ("active", lang.pick("Active sources in grid", "แหล่งที่แสดงในกริด")),
            ("all", lang.pick("All configured sources", "ทุกแหล่งที่ตั้งค่าไว้")),
            ("selected", lang.pick("Selected source", "แหล่งที่เลือก")),
            ("custom", lang.pick("Chosen cameras", "กล้องที่เลือกเอง")),
        ] {
            changed |= ui
                .selectable_value(&mut self.settings.rotate_scope, id.into(), title)
                .changed();
        }
        let count: usize = self.settings.tour_cameras.values().map(Vec::len).sum();
        ui.menu_button(i18n::choose_cameras_label(lang, count), |ui| {
            egui::ScrollArea::vertical()
                .max_height(310.)
                .show(ui, |ui| {
                    for source in &self.sources {
                        let key = id_key(&source.source_id);
                        ui.push_id(&key, |ui| {
                            ui.collapsing(&source.name, |ui| {
                                let chosen =
                                    self.settings.tour_cameras.entry(key.clone()).or_default();
                                let mut edited = false;
                                ui.horizontal(|ui| {
                                    if ui.small_button(lang.pick("All", "ทั้งหมด")).clicked() {
                                        *chosen = source.channels.iter().map(|p| p.0).collect();
                                        edited = true;
                                    }
                                    if ui.small_button(lang.pick("None", "ไม่เลือก")).clicked() {
                                        chosen.clear();
                                        edited = true;
                                    }
                                });
                                for (ch, name) in &source.channels {
                                    let mut checked = chosen.contains(ch);
                                    if ui
                                        .checkbox(&mut checked, format!("{ch:02}  {name}"))
                                        .changed()
                                    {
                                        if checked {
                                            chosen.push(*ch);
                                        } else {
                                            chosen.retain(|c| c != ch);
                                        }
                                        edited = true;
                                    }
                                }
                                if edited {
                                    changed = true;
                                    self.settings.rotate_scope = "custom".into();
                                }
                            });
                        });
                    }
                });
        });
        let hidden_count = self.hidden_rotate_count();
        ui.menu_button(i18n::hidden_rotate_label(lang, hidden_count), |ui| {
            if ui
                .add_enabled(
                    hidden_count > 0,
                    egui::Button::new(lang.pick("Show all hidden", "แสดงกล้องที่ซ่อนทั้งหมด")),
                )
                .clicked()
            {
                self.settings.hidden_rotate_cameras.clear();
                hidden_changed = true;
            }
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(310.)
                .show(ui, |ui| {
                    for source in &self.sources {
                        let key = id_key(&source.source_id);
                        ui.push_id(("hide", &key), |ui| {
                            let src_hidden = self
                                .settings
                                .hidden_rotate_cameras
                                .get(&key)
                                .map_or(0, Vec::len);
                            let title = if src_hidden > 0 {
                                format!("{} ({src_hidden})", source.name)
                            } else {
                                source.name.clone()
                            };
                            ui.collapsing(title, |ui| {
                                let mut list = self
                                    .settings
                                    .hidden_rotate_cameras
                                    .get(&key)
                                    .cloned()
                                    .unwrap_or_default();
                                let mut edited = false;
                                ui.horizontal(|ui| {
                                    if ui.small_button(lang.pick("Hide all", "ซ่อนทั้งหมด")).clicked() {
                                        list = source.channels.iter().map(|p| p.0).collect();
                                        list.sort_unstable();
                                        edited = true;
                                    }
                                    if ui
                                        .small_button(lang.pick("Show all", "แสดงทั้งหมด"))
                                        .clicked()
                                        && !list.is_empty()
                                    {
                                        list.clear();
                                        edited = true;
                                    }
                                });
                                for (ch, name) in &source.channels {
                                    let mut is_hidden = list.contains(ch);
                                    if ui
                                        .checkbox(&mut is_hidden, format!("{ch:02}  {name}"))
                                        .changed()
                                    {
                                        if is_hidden {
                                            list.push(*ch);
                                            list.sort_unstable();
                                        } else {
                                            list.retain(|c| c != ch);
                                        }
                                        edited = true;
                                    }
                                }
                                if edited {
                                    if list.is_empty() {
                                        self.settings.hidden_rotate_cameras.remove(&key);
                                    } else {
                                        self.settings
                                            .hidden_rotate_cameras
                                            .insert(key.clone(), list);
                                    }
                                    hidden_changed = true;
                                }
                            });
                        });
                    }
                });
        });
        if changed {
            self.tour_sources.clear();
            self.skipped.clear();
            self.tour_page = 0;
            if self.tour_active {
                self.apply_tour_page(0, ctx);
            }
            self.save_current_settings();
        } else if hidden_changed {
            self.apply_hidden_rotate_change(ctx);
        }
    }

    pub(super) fn tour_playlist(&self) -> Vec<Camera> {
        self.sources
            .iter()
            .filter(|s| match self.settings.rotate_scope.as_str() {
                "selected" => self.selected_source_id.as_ref() == Some(&s.source_id),
                "active" => {
                    self.tour_sources.is_empty() || self.tour_sources.contains(&s.source_id)
                }
                _ => true,
            })
            .flat_map(|s| {
                let key = id_key(&s.source_id);
                let selected = self.settings.tour_cameras.get(&key);
                let hidden = self.settings.hidden_rotate_cameras.get(&key);
                let all = self.settings.rotate_scope != "custom";
                s.channels
                    .iter()
                    .filter(move |(ch, _)| {
                        (all || selected.is_some_and(|n| n.contains(ch)))
                            && !hidden.is_some_and(|h| h.contains(ch))
                    })
                    .map(|(ch, _)| (s.source_id.clone(), *ch))
            })
            .filter(|key| {
                !self.settings.skip_inactive
                    || !self
                        .skipped
                        .get(key)
                        .is_some_and(|t| t.elapsed().as_secs() < 60)
            })
            .collect()
    }

    pub(super) fn tour_total_pages(&self) -> usize {
        let n = self.tour_playlist().len();
        let size = self.layout.count().max(1);
        if self.settings.always_fill && n > size {
            let (mut a, mut b) = (n, size);
            while b > 0 {
                (a, b) = (b, a % b);
            }
            n / a
        } else {
            n.div_ceil(size).max(1)
        }
    }

    fn next_tour_items(&self) -> Vec<Camera> {
        let pool = self.tour_playlist();
        let start = self
            .tour_cursor
            .as_ref()
            .and_then(|key| pool.iter().position(|p| p == key))
            .map_or(0, |n| n + 1);
        page_items(&pool, start, self.layout.count(), self.settings.always_fill)
    }

    pub(super) fn apply_tour_page(&mut self, page: usize, ctx: &egui::Context) {
        if self.settings.rotate_scope == "active" && self.tour_sources.is_empty() {
            self.tour_sources = self.grid_sources();
        }
        if self.tour_playlist().is_empty() {
            self.banner = self
                .lang()
                .pick(
                    "Choose at least one available camera for rotation.",
                    "เลือกกล้องที่พร้อมใช้งานอย่างน้อย 1 ตัวสำหรับการหมุนอัตโนมัติ",
                )
                .into();
            self.banner_is_error = true;
            self.stop_tour();
            return;
        }
        self.tour_page = page % self.tour_total_pages();
        let size = self.layout.count();
        let items = page_items(
            &self.tour_playlist(),
            self.tour_page * size,
            size,
            self.settings.always_fill,
        );
        self.set_page(items, ctx);
    }

    fn set_page(&mut self, items: Vec<Camera>, ctx: &egui::Context) {
        self.tour_cursor = items.last().cloned();
        let updates = (0..self.layout.count())
            .map(|i| (i, items.get(i).cloned()))
            .collect();
        self.replace_slots(updates, true, ctx);
    }

    fn replace_slots(
        &mut self,
        updates: Vec<(usize, Option<Camera>)>,
        reset_tick: bool,
        ctx: &egui::Context,
    ) {
        let now = Instant::now();
        // Move a recent frame and GPU texture with an overlapping camera.
        let mut carry = HashMap::new();
        let incoming: HashSet<_> = updates
            .iter()
            .filter_map(|(_, pair)| pair.clone())
            .collect();
        for (idx, _) in &updates {
            if let Some(departing) = self.tiles[*idx]
                .assignment
                .as_ref()
                .filter(|a| !incoming.contains(&(a.source_id.clone(), a.channel)))
                .map(|a| a.source_id.clone())
            {
                self.park_camera(*idx);
                self.guard_switch(&departing);
                continue;
            }
            let t = &mut self.tiles[*idx];
            if let (Some(a), Some(at)) = (&t.assignment, t.last_frame_at) {
                if at.elapsed().as_secs() < 5 && self.sessions.contains_key(&a.source_id) {
                    carry.insert(
                        (a.source_id.clone(), a.channel, a.stream, t.rotation_deg),
                        (t.texture.take(), t.last_frame.take(), t.frame_size, at),
                    );
                }
            }
        }
        for (idx, pair) in updates {
            self.pending.remove(&idx);
            let stream = pair.as_ref().map(|(id, ch)| {
                if self.settings.auto_quality {
                    self.preferred_stream(idx, id, *ch)
                } else {
                    self.settings.default_stream
                }
            });
            let tile = &mut self.tiles[idx];
            tile.release_video(&mut self.finalizing);
            tile.assignment = None;
            if let Some((id, ch)) = pair {
                let st = stream.unwrap();
                tile.auto = self.settings.auto_quality;
                tile.assignment = Some(TileAssignment {
                    source_id: id.clone(),
                    channel: ch,
                    stream: st,
                });
                tile.started = now;
                if let Some((texture, frame, size, at)) =
                    carry.remove(&(id.clone(), ch, st, tile.rotation_deg))
                {
                    tile.texture = texture;
                    tile.last_frame = frame;
                    tile.frame_size = size;
                    tile.last_frame_at = Some(at);
                }
                self.restore_preview(idx, ctx);
            }
        }
        self.warm.clear();
        self.sync_active_session_channels();
        let ids: HashSet<_> = self
            .tiles
            .iter()
            .take(self.layout.count())
            .filter_map(|t| t.assignment.as_ref().map(|a| a.source_id.clone()))
            .collect();
        for sid in ids {
            if !self.sessions.contains_key(&sid) {
                self.ensure_source_connected(&sid, ctx);
            }
        }
        if reset_tick {
            self.tour_last_tick = now;
        }
    }

    pub(super) fn stop_tour(&mut self) {
        self.tour_active = false;
        self.tour_sources.clear();
        self.skipped.clear();
        self.main_failed.clear();
        self.warm.clear();
        self.sync_active_session_channels();
    }

    fn skip_stalled(&mut self, ctx: &egui::Context) -> bool {
        let mut waiting = false;
        let mut fallback = false;
        let mut empty = vec![];
        let mut visible = HashSet::new();
        let mut repeated = vec![];
        let now = Instant::now();
        // Allow for queued A cameras (both per-recorder and across sibling
        // recorders sharing the same worker) before marking them as inactive.
        let mut startup_delay = HashMap::new();
        let mut p2pa_sources = HashSet::new();
        let mut worker_queued: HashMap<usize, usize> = HashMap::new();
        for src in self.sources.iter().filter(|s| s.kind == SourceKind::P2pa) {
            p2pa_sources.insert(src.source_id.clone());
            let Some(client) = src.a_client.as_ref() else {
                continue;
            };
            let Some(recorder) = client.recorder(&src.device_sn) else {
                continue;
            };
            let interval = recorder.open_interval();
            let switch_pause = client
                .switch_until()
                .map_or(Duration::ZERO, |u| u.saturating_duration_since(now));
            let worker_key = Arc::as_ptr(client) as usize;
            let worker_pos = worker_queued.entry(worker_key).or_insert(0);
            for (i, (ch, _)) in self
                .desired_channels_for_source(&src.source_id)
                .into_iter()
                .enumerate()
            {
                let per_rec = interval * i as u32;
                let global = p2pa::WORKER_OPEN_GAP * (*worker_pos as u32);
                *worker_pos += 1;
                startup_delay.insert((src.source_id.clone(), ch), switch_pause + per_rec.max(global));
            }
        }
        for (i, t) in self.tiles.iter_mut().take(self.layout.count()).enumerate() {
            let Some(a) = t.assignment.as_mut() else {
                empty.push(i);
                continue;
            };
            let key = (a.source_id.clone(), a.channel);
            let ready = self.source_transport.contains_key(&a.source_id);
            let is_p2pa = p2pa_sources.contains(&a.source_id);
            let ready_grace = if is_p2pa { 15 } else { 5 };
            let freeze_grace = if ready { ready_grace } else { 25 };
            let grace = std::time::Duration::from_secs(freeze_grace)
                + startup_delay.get(&key).copied().unwrap_or_default();
            let stalled = t.last_frame_at.map_or_else(
                || t.started.elapsed() >= grace,
                |ts| ts.elapsed().as_secs() >= freeze_grace,
            );
            if stalled {
                if t.auto && a.stream == 0 && (ready || is_p2pa) {
                    if is_p2pa {
                        diag::log(
                            "p2pa.tour",
                            format!(
                                "main_to_sub sid={} ch={} started_s={} grace_s={} ready={ready}",
                                diag::short_id(&a.source_id),
                                a.channel,
                                t.started.elapsed().as_secs(),
                                grace.as_secs()
                            ),
                        );
                    }
                    self.main_failed.insert(key.clone(), now);
                    a.stream = 1;
                    t.started = now;
                    t.last_frame_at = None;
                    fallback = true;
                } else {
                    if is_p2pa {
                        diag::log(
                            "p2pa.tour",
                            format!(
                                "skip_inactive sid={} ch={} q={} started_s={} last_frame_s={} grace_s={} ready={ready}",
                                diag::short_id(&a.source_id),
                                a.channel,
                                a.stream,
                                t.started.elapsed().as_secs(),
                                t.last_frame_at
                                    .map(|ts| ts.elapsed().as_secs() as i64)
                                    .unwrap_or(-1),
                                grace.as_secs()
                            ),
                        );
                    }
                    self.skipped.insert(key, now);
                    empty.push(i);
                    continue;
                }
            }
            waiting |= t.last_frame_at.is_none();
            if !visible.insert(key.clone()) {
                repeated.push(i);
            }
            self.skipped.remove(&key);
        }
        if fallback {
            self.sync_active_session_channels();
        }
        if empty.is_empty() && repeated.is_empty() {
            return waiting;
        }
        let list = self.tour_playlist();
        let start = self
            .tour_cursor
            .as_ref()
            .and_then(|p| list.iter().position(|x| p == x))
            .map_or_else(
                || {
                    list.iter()
                        .rposition(|p| visible.contains(p))
                        .map_or(0, |i| i + 1)
                },
                |i| i + 1,
            );
        let ordered =
            if self.settings.always_fill || visible.is_empty() || list.len() <= self.layout.count()
            {
                page_items(&list, start, list.len(), true)
            } else {
                list[start..].to_vec()
            };
        let available: Vec<_> = ordered
            .iter()
            .filter(|p| !visible.contains(*p))
            .cloned()
            .collect();
        if self.settings.always_fill {
            empty.extend(
                repeated
                    .into_iter()
                    .take(available.len().saturating_sub(empty.len())),
            );
        }
        let mut updates = vec![];
        for (k, i) in empty.into_iter().enumerate() {
            let mut next = available.get(k).cloned();
            if next.is_none() && self.settings.always_fill && !ordered.is_empty() {
                next = Some(ordered[k % ordered.len()].clone());
            }
            if next.is_some() || self.tiles[i].assignment.is_some() {
                if next.is_some() {
                    self.tour_cursor = next.clone();
                }
                updates.push((i, next));
            }
        }
        if !updates.is_empty() {
            self.replace_slots(updates, false, ctx);
            return true;
        }
        waiting || list.is_empty()
    }

    fn prefetch_next_page(&mut self, ctx: &egui::Context) {
        let mut ids = HashSet::new();
        for (idx, (id, ch)) in self.next_tour_items().into_iter().enumerate() {
            let saved = self.standby.remove(&(id.clone(), ch));
            if saved.is_none()
                && self
                    .desired_channels_for_source(&id)
                    .iter()
                    .any(|(c, _)| *c == ch)
            {
                continue;
            }
            let stream = if self.settings.auto_quality {
                self.preferred_stream(idx, &id, ch)
            } else {
                self.settings.default_stream
            };
            ids.insert(id.clone());
            // Keep the decoder through the page change even if standby would expire first.
            let preview = saved.filter(|s| s.stream == stream).map(|s| s.preview);
            self.warm.insert((id, ch), (stream, preview));
        }
        if !ids.is_empty() {
            // Release any superseded standby streams on sibling recorders first so
            // prefetches do not momentarily stack on top of expiring standby.
            self.sync_active_session_channels();
            for sid in ids {
                if !self.desired_channels_for_source(&sid).is_empty() {
                    self.ensure_source_connected(&sid, ctx);
                }
            }
        }
    }

    pub(super) fn tour_tick(&mut self, ctx: &egui::Context) {
        if self.settings.rotate_pause_maximized && self.maximized_tile.is_some() {
            self.tour_last_tick = Instant::now();
            return;
        }
        let elapsed = self.tour_last_tick.elapsed().as_secs_f32();
        let dwell = self.settings.rotate_interval.clamp(2, 600) as f32;
        let stalled_waiting = self.settings.skip_inactive && self.skip_stalled(ctx);
        let size = self.layout.count();
        let list = self.tour_playlist();
        if stalled_waiting && elapsed < dwell {
            if list.len() > size
                && self.settings.prefetch
                && self.warm.is_empty()
                && dwell - elapsed <= 3f32.min(dwell / 2.)
            {
                self.prefetch_next_page(ctx);
            }
            return;
        }
        if self.settings.always_fill
            && !list.is_empty()
            && self.tiles.iter().take(size).any(|t| t.assignment.is_none())
            && (elapsed < dwell || list.len() <= size)
        {
            self.apply_tour_page(self.tour_page, ctx);
            return;
        }
        if list.len() <= size {
            let visible = self
                .tiles
                .iter()
                .take(size)
                .filter_map(|t| {
                    t.assignment
                        .as_ref()
                        .map(|a| (a.source_id.clone(), a.channel))
                })
                .collect::<HashSet<_>>();
            if !self.settings.skip_inactive && list.iter().any(|p| !visible.contains(p)) {
                self.apply_tour_page(0, ctx);
            }
            return;
        }
        if elapsed >= dwell {
            self.tour_page = (self.tour_page + 1) % self.tour_total_pages();
            self.set_page(self.next_tour_items(), ctx);
        } else if self.settings.prefetch
            && self.warm.is_empty()
            && dwell - elapsed <= 3f32.min(dwell / 2.)
        {
            self.prefetch_next_page(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cyclic_grid() {
        let list: Vec<_> = (1..=6)
            .map(|n| (if n < 4 { "A".into() } else { "B".into() }, n))
            .collect();
        assert_eq!(
            page_items(&list, 4, 4, true)
                .iter()
                .map(|p| p.1)
                .collect::<Vec<_>>(),
            vec![5, 6, 1, 2]
        );
        assert_eq!(page_items(&list, 4, 4, false).len(), 2);
        assert_eq!(page_items(&list, 8, 4, true), list[2..].to_vec());
        assert_eq!(page_items(&list, 0, 9, true).len(), 9);
        assert!(page_items(&[], 0, 9, true).is_empty());
    }
    #[test]
    fn automatic_quality() {
        assert_eq!(quality(640. * 360., 1, None), 0);
        assert_eq!(quality(580. * 320., 0, None), 0);
        assert_eq!(quality(580. * 320., 1, None), 1);
        assert_eq!(quality(100., 1, Some(true)), 0);
        assert_eq!(quality(100., 0, None), 1);
    }
}
