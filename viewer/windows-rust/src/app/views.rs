use super::*;

impl ChannelOneApp {
    pub(super) fn ensure_colors(&mut self) {
        for src in &self.sources {
            let key = id_key(&src.source_id);
            if !self.settings.colors.contains_key(&key) {
                let color = COLORS
                    .iter()
                    .min_by_key(|c| self.settings.colors.values().filter(|v| *v == *c).count())
                    .unwrap();
                self.settings.colors.insert(key, *color);
            }
        }
    }

    pub(super) fn capture_view(&self) -> View {
        let slots = self
            .tiles
            .iter()
            .take(self.layout.count())
            .enumerate()
            .map(|(idx, t)| {
                t.assignment
                    .as_ref()
                    .map(|a| SavedTile {
                        source: id_key(&a.source_id),
                        channel: a.channel,
                        stream: a.stream,
                        auto: t.auto,
                        rotation: t.rotation_deg,
                        live: self.sessions.contains_key(&a.source_id),
                    })
                    .or_else(|| self.pending.get(&idx).cloned())
            })
            .collect();
        View {
            layout: self.layout.key.clone(),
            fill: self.settings.fill,
            stretch: self.settings.stretch,
            slots,
        }
    }

    pub(super) fn load_view(&mut self, view: View, startup: bool, ctx: &egui::Context) {
        self.disconnect_all();
        self.pending.clear();
        self.layout = resolve_layout(&view.layout);
        self.maximized_tile = None;
        self.ensure_tile_pool();
        self.settings.fill = view.fill && !view.stretch;
        self.settings.stretch = view.stretch;
        for i in 0..self.tiles.len() {
            self.clear_tile(i);
        }
        for (i, slot) in view.slots.into_iter().take(self.layout.count()).enumerate() {
            if let Some(mut a) = slot {
                a.live = !startup || (a.live && self.settings.resume_live);
                self.pending.insert(i, a);
            }
        }
        self.restore_available(ctx);
    }

    pub(super) fn restore_available(&mut self, ctx: &egui::Context) {
        let mut needed = HashSet::new();
        for (idx, slot) in self.pending.clone() {
            if idx >= self.layout.count() {
                continue;
            }
            if let Some(src) = self.sources.iter().find(|s| {
                id_key(&s.source_id) == slot.source
                    && s.channels.iter().any(|(c, _)| *c == slot.channel)
                    && (s.kind != SourceKind::Rtsp || !s.url.is_empty())
            }) {
                let tile = &mut self.tiles[idx];
                tile.rotation_deg = slot.rotation % 360;
                tile.auto = slot.auto;
                self.quality_dirty |= slot.auto;
                tile.started = Instant::now();
                tile.assignment = Some(TileAssignment {
                    source_id: src.source_id.clone(),
                    channel: slot.channel,
                    stream: slot.stream.min(1),
                });
                self.pending.remove(&idx);
                if slot.live {
                    needed.insert(src.source_id.clone());
                }
            }
        }
        for sid in needed {
            self.ensure_source_connected(&sid, ctx);
        }
        if !self.pending.is_empty() {
            self.banner = self
                .lang()
                .pick(
                    "Some saved cameras are unavailable. Sign in to restore their positions.",
                    "กล้องที่บันทึกไว้บางตัวไม่พร้อมใช้งาน เข้าสู่ระบบเพื่อคืนตำแหน่งกล้อง",
                )
                .into();
        }
    }

    pub(super) fn views_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        const POPUP_W: f32 = 248.0;
        let lang = self.lang();
        let has_views = !self.settings.views.is_empty();
        icons::icon_menu_button(
            ui,
            "views_menu_btn",
            icons::Icon::Bookmark,
            None,
            has_views,
            26.0,
            lang.pick("Saved views (save & load grid layouts)", "มุมมองที่บันทึก (บันทึกและโหลดเลย์เอาต์)"),
            |ui| {
                ui.set_width(POPUP_W);
                ui.set_max_width(POPUP_W);
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.label(
                        RichText::new(lang.pick("Saved Views", "มุมมองที่บันทึก"))
                            .size(11.5)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut self.view_name)
                                .hint_text(lang.pick("View name…", "ชื่อมุมมอง…"))
                                .desired_width(POPUP_W - 76.0),
                        );
                        let name = self.view_name.trim().to_owned();
                        let label = if self.settings.views.contains_key(&name) {
                            lang.pick("Update", "อัปเดต")
                        } else {
                            lang.pick("Save", "บันทึก")
                        };
                        let submit = edit.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && !name.is_empty();
                        if (ui
                            .add_enabled(
                                !name.is_empty(),
                                egui::Button::new(label).min_size(Vec2::new(66.0, 24.0)),
                            )
                            .clicked()
                            || submit)
                            && !name.is_empty()
                        {
                            self.settings.views.insert(name, self.capture_view());
                            self.view_name.clear();
                            self.save_current_settings();
                            icons::close_popup(ui);
                        }
                    });
                    let keys: Vec<String> = self.settings.views.keys().cloned().collect();
                    if !keys.is_empty() {
                        ui.separator();
                        for key in keys {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if ui
                                    .add_sized(
                                        [POPUP_W - 30.0, 24.0],
                                        egui::Button::new(RichText::new(&key)).truncate(),
                                    )
                                    .clicked()
                                {
                                    self.load_view(self.settings.views[&key].clone(), false, ctx);
                                    self.save_current_settings();
                                    icons::close_popup(ui);
                                }
                                if icons::icon_btn(
                                    ui,
                                    icons::Icon::Trash,
                                    false,
                                    Some(ACCENT_RED),
                                    24.0,
                                    lang.pick("Delete view", "ลบมุมมอง"),
                                )
                                .clicked()
                                {
                                    self.settings.views.remove(&key);
                                    self.save_current_settings();
                                }
                            });
                        }
                    } else {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(lang.pick(
                                "No saved views yet.",
                                "ยังไม่มีมุมมองที่บันทึกไว้",
                            ))
                            .size(11.5)
                            .color(TEXT_MUTED),
                        );
                    }
                });
            },
        );
    }

    pub(super) fn drop_camera(&mut self, idx: usize, drag: &CameraDrag, ctx: &egui::Context) {
        if self.tour_active {
            self.stop_tour();
        }
        match drag {
            CameraDrag::Tile(from) if *from != idx && *from < self.layout.count() => {
                self.tiles.swap(*from, idx);
                let pending = self.pending.remove(&idx);
                if let Some(slot) = self.pending.remove(from) {
                    self.pending.insert(idx, slot);
                }
                if let Some(slot) = pending {
                    self.pending.insert(*from, slot);
                }
            }
            CameraDrag::Camera((id, ch)) => {
                self.assign_channel_to_tile(idx, id, *ch, self.settings.default_stream, ctx)
            }
            _ => return,
        }
        self.selected_tile = idx;
        self.save_current_settings();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(ctx: &egui::Context) -> ChannelOneApp {
        let path =
            std::env::temp_dir().join(format!("channel-views-{}.json", rand::random::<u64>()));
        let mut settings = AppSettings::default();
        for id in ["home", "office"] {
            settings.custom_sources.push(SavedSource {
                source_id: id.into(),
                name: id.into(),
                kind: "lan".into(),
                host: "test.invalid".into(),
                port: 3000,
                username: String::new(),
                url: String::new(),
                channel_count: 3,
            });
        }
        settings.always_fill = true;
        settings.rotate_interval = 10;
        settings.rotate_scope = "all".into();
        save_settings(&path, &settings).unwrap();
        let mut app = ChannelOneApp::from_settings(ctx, path);
        for id in ["home", "office"] {
            app.sessions.insert(id.into(), SessionHandle::mock(id));
        }
        app.apply_tour_page(0, ctx);
        app
    }

    #[test]
    fn fill_grid_switches_recorders_without_leaving_previous_channels() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        for source in &mut app.sources {
            source.kind = SourceKind::P2pa;
        }
        for id in ["office", "home", "office"] {
            app.sessions.insert(id.into(), SessionHandle::mock(id));
            app.fill_grid_from_source(id, &ctx);
            assert_eq!(app.sessions.len(), 1);
            assert!(app.sessions.contains_key(id));
            let channels = app.desired_channels_for_source(id);
            assert_eq!(
                channels.iter().map(|c| c.0).collect::<Vec<_>>(),
                vec![1, 2, 3]
            );
            assert!(app.tiles[3].assignment.is_none());
        }
        let _ = std::fs::remove_file(&app.settings_path);
    }

    #[test]
    fn warm_switches_expire_and_prioritize_foreground() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        for i in 0..102 {
            let id = if i % 2 == 0 { "home" } else { "office" };
            if i == 1 {
                app.sessions.insert(id.into(), SessionHandle::mock(id));
            }
            assert!(app.sessions.contains_key(id));
            app.fill_grid_from_source(id, &ctx);
            let color = if id == "home" { 45 } else { 90 };
            for ch in 1..=3 {
                if i >= 2 {
                    assert_eq!(
                        app.tiles[ch - 1].last_frame.as_ref().unwrap().rgba[0],
                        color
                    );
                }
                app.sessions[id]
                    .sender(app.events_tx.clone())
                    .send(SessionEvent::Frame {
                        delivery: None,
                        source_id: id.into(),
                        channel: ch as u16,
                        frame: DecodedFrame {
                            width: 2,
                            height: 2,
                            rgba: vec![color; 16],
                        },
                    })
                    .unwrap();
            }
            app.drain_events(&ctx);
            assert_eq!(app.standby.len(), if i == 0 { 0 } else { 3 });
        }
        app.maximized_tile = Some(2);
        app.warm.insert(("office".into(), 4), (1, None));
        assert_eq!(
            app.desired_channels_for_source("office"),
            vec![(3, 1), (1, 1), (2, 1), (4, 1)]
        );
        for saved in app.standby.values_mut() {
            saved.expires = Instant::now();
        }
        app.maintain_playback(&ctx);
        assert!(app.standby.is_empty() && !app.sessions.contains_key("home"));
        assert!(app.sessions.contains_key("office"));
        app.park_camera(0);
        assert_eq!(app.standby.len(), 1);
        app.disconnect_all();
        assert!(app.standby.is_empty() && app.warm.is_empty() && app.sessions.is_empty());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn freeze_restarts_one_camera_only_once() {
        use crate::session::SessionCommand;
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        let (handle, commands) = SessionHandle::mock_with_commands("home");
        app.sessions.insert("home".into(), handle);
        app.source_transport
            .insert("home".into(), TransportMode::Direct);
        let now = Instant::now();
        app.tiles[0].last_frame_at = Some(now);
        app.tiles[1].last_frame_at = Some(now - Duration::from_secs(9));
        app.settings.auto_reconnect = false;
        app.maintain_playback(&ctx);
        assert!(commands.try_recv().is_err());
        app.settings.auto_reconnect = true;
        app.maintain_playback(&ctx);
        app.maintain_playback(&ctx);
        assert!(matches!(
            commands.try_recv(),
            Ok(SessionCommand::Restart((2, 1)))
        ));
        assert!(commands.try_recv().is_err());
        assert_eq!(app.tiles[0].last_frame_at, Some(now));
        assert!(app.tiles[1].last_frame_at.is_none());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn custom_playlist_and_active_scope_survive_page_changes() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.settings.rotate_scope = "custom".into();
        app.settings.tour_cameras.insert(id_key("office"), vec![2]);
        app.settings.tour_cameras.insert(id_key("home"), vec![1, 3]);
        let expected = vec![("home".into(), 1), ("home".into(), 3), ("office".into(), 2)];
        assert_eq!(app.tour_playlist(), expected);
        app.apply_tour_page(0, &ctx);
        assert_eq!(app.tiles[2].assignment.as_ref().unwrap().channel, 2);
        app.save_current_settings();
        let saved = load_settings(&app.settings_path);
        assert_eq!(saved.tour_cameras, app.settings.tour_cameras);
        app.settings.rotate_scope = "active".into();
        app.apply_tour_page(0, &ctx);
        assert_eq!(app.tour_sources.len(), 2);
        app.apply_tour_page(1, &ctx);
        assert_eq!(app.tour_playlist().len(), 6);
        app.stop_tour();
        assert!(app.tour_sources.is_empty());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn named_view_swap_and_paused_restore() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.tiles[0].rotation_deg = 90;
        app.drop_camera(3, &CameraDrag::Tile(0), &ctx);
        app.drop_camera(1, &CameraDrag::Camera(("office".into(), 3)), &ctx);
        assert_eq!(app.tiles[3].rotation_deg, 90);
        assert_eq!(app.tiles[1].assignment.as_ref().unwrap().channel, 3);
        assert_ne!(
            app.settings.colors[&id_key("home")],
            app.settings.colors[&id_key("office")]
        );
        app.settings.colors.insert(id_key("home"), [31, 32, 33]);
        app.settings.fill = true;
        app.settings.resume_live = false;
        app.settings
            .views
            .insert("Evening".into(), app.capture_view());
        app.save_current_settings();
        let restored = ChannelOneApp::from_settings(&ctx, app.settings_path.clone());
        assert!(
            restored.settings.views["Evening"].slots[3]
                .as_ref()
                .unwrap()
                .live
        );
        assert_eq!(restored.tiles[3].assignment, app.tiles[3].assignment);
        assert_eq!(restored.tiles[3].rotation_deg, 90);
        assert_eq!(restored.settings.colors[&id_key("home")], [31, 32, 33]);
        assert!(restored.settings.fill && restored.sessions.is_empty());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn prefetch_and_move_overlapping_frames() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.tour_active = true;
        app.tour_last_tick = Instant::now() - Duration::from_secs(5);
        app.tour_tick(&ctx);
        assert!(app.warm.is_empty());
        app.tour_last_tick = Instant::now() - Duration::from_secs(8);
        app.tour_tick(&ctx);
        assert_eq!(app.warm.len(), 2);
        assert_eq!(
            app.desired_channels_for_source("office"),
            vec![(1, 1), (2, 1), (3, 1)]
        );
        for (id, ch, color) in [("home", 1, 45), ("office", 2, 90)] {
            app.sessions[id]
                .sender(app.events_tx.clone())
                .send(SessionEvent::Frame {
                    delivery: None,
                    source_id: id.into(),
                    channel: ch,
                    frame: DecodedFrame {
                        width: 2,
                        height: 2,
                        rgba: vec![color; 16],
                    },
                })
                .unwrap();
        }
        app.drain_events(&ctx);
        let old_id = app.tiles[0].texture.as_ref().unwrap().id();
        app.tour_last_tick = Instant::now() - Duration::from_secs(11);
        app.tour_tick(&ctx);
        assert_eq!(app.tiles[0].last_frame.as_ref().unwrap().rgba[0], 90);
        assert_eq!(app.tiles[2].texture.as_ref().unwrap().id(), old_id);
        assert_eq!(app.tiles[2].last_frame.as_ref().unwrap().rgba[0], 45);
        assert!(app.tiles[1].last_frame.is_none() && app.warm.is_empty());
        assert_eq!(
            app.desired_channels_for_source("home"),
            vec![(1, 1), (2, 1)]
        );
        app.tour_last_tick = Instant::now() - Duration::from_secs(8);
        app.tour_tick(&ctx);
        assert!(!app.warm.is_empty());
        app.stop_tour();
        assert!(app.warm.is_empty());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn replace_stalled_camera_and_change_quality() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.settings.skip_inactive = true;
        app.tiles[1].started = Instant::now() - Duration::from_secs(30);
        app.tour_tick(&ctx);
        let next = app.tiles[1].assignment.as_ref().unwrap();
        assert_eq!((&*next.source_id, next.channel), ("office", 2));
        app.tiles[1].area = 700. * 400.;
        app.update_quality(false);
        assert_eq!(app.tiles[1].assignment.as_ref().unwrap().stream, 0);
        assert_eq!(app.tiles[2].assignment.as_ref().unwrap().stream, 1);
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn prefetch_runs_even_when_one_tile_is_still_waiting() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.tour_active = true;
        app.settings.skip_inactive = true;
        app.settings.prefetch = true;
        app.tiles[0].last_frame_at = None;
        app.tiles[0].started = Instant::now();
        app.tour_last_tick = Instant::now() - Duration::from_secs(8);
        app.tour_tick(&ctx);
        assert_eq!(app.warm.len(), 2);
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn hide_channel_from_rotate_and_stretch_view_persist() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.tour_active = true;
        app.apply_tour_page(0, &ctx);
        assert_eq!(app.tiles[1].assignment.as_ref().unwrap().channel, 2);

        // Hide currently visible home ch 2 while rotating: it leaves the playlist
        // and is swapped out immediately without resetting other healthy tiles.
        app.set_hidden_from_rotate("home", 2, true, &ctx);
        assert!(app.is_hidden_from_rotate("home", 2));
        assert!(!app.tour_playlist().contains(&("home".into(), 2)));
        assert_ne!(
            app.tiles[1]
                .assignment
                .as_ref()
                .map(|a| (a.source_id.as_str(), a.channel)),
            Some(("home", 2))
        );

        // Also stays excluded in custom scope.
        app.settings.rotate_scope = "custom".into();
        app.settings.tour_cameras.insert(id_key("home"), vec![1, 2, 3]);
        assert_eq!(
            app.tour_playlist(),
            vec![("home".into(), 1), ("home".into(), 3)]
        );

        // Stretch mode persists on both settings and saved views.
        app.settings.set_scale_mode(ScaleMode::Stretch);
        app.settings
            .views
            .insert("Wall".into(), app.capture_view());
        app.save_current_settings();

        let mut restored = ChannelOneApp::from_settings(&ctx, app.settings_path.clone());
        assert!(restored.is_hidden_from_rotate("home", 2));
        assert_eq!(restored.settings.scale_mode(), ScaleMode::Stretch);
        restored.settings.set_scale_mode(ScaleMode::Fit);
        let wall = restored.settings.views["Wall"].clone();
        restored.load_view(wall, false, &ctx);
        assert_eq!(restored.settings.scale_mode(), ScaleMode::Stretch);

        // Unhiding restores the channel to the rotation playlist.
        restored.set_hidden_from_rotate("home", 2, false, &ctx);
        assert!(!restored.is_hidden_from_rotate("home", 2));
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn bookmark_popover_width_stays_stable_across_frames() {
        let ctx = egui::Context::default();
        configure_dark_theme(&ctx);
        let mut app = setup(&ctx);

        for populated in [false, true] {
            if populated {
                app.settings
                    .views
                    .insert("Lobby Grid".into(), app.capture_view());
                app.settings.views.insert(
                    "Very Long Camera Wall Preset Name That Should Truncate Cleanly".into(),
                    app.capture_view(),
                );
            }
            let mut popup_id = None;
            let mut sizes = Vec::new();
            for frame in 0..16 {
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 760.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::TopBottomPanel::top("test_views_bar").show(ctx, |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let id = ui.make_persistent_id("views_menu_btn");
                                if frame == 0 {
                                    ui.memory_mut(|m| m.open_popup(id));
                                    popup_id = Some(id);
                                }
                                app.views_menu(ui, ctx);
                            });
                        });
                    },
                );
                if let Some(id) = popup_id {
                    if let Some(rect) = ctx.memory(|m| m.area_rect(id)) {
                        sizes.push((rect.width(), rect.height()));
                    }
                }
            }
            assert!(sizes.len() >= 10, "Popup should have rendered: {sizes:?}");
            let settled = sizes[2];
            let final_sz = *sizes.last().unwrap();
            assert!(
                (final_sz.0 - settled.0).abs() < 1.0
                    && (final_sz.1 - settled.1).abs() < 1.0
                    && final_sz.0 < 300.0
                    && final_sz.1 < 300.0,
                "Bookmark popover (populated={populated}) expanded across frames: {sizes:?}"
            );
        }
        std::fs::remove_file(app.settings_path).unwrap();
    }
}
