//! Viewer controls shared by the live and demo windows.
use super::*;

fn primary(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        RichText::new(label)
            .strong()
            .color(Color32::from_rgb(10, 36, 32)),
    )
    .fill(ACCENT_MINT)
    .stroke(Stroke::NONE)
    .corner_radius(7.)
}

fn source_swatch(ui: &mut egui::Ui, id: &str, color: &mut [u8; 3]) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.), Sense::click());
    let mut rgb = Color32::from_rgb(color[0], color[1], color[2]);
    ui.painter()
        .circle_filled(rect.center(), if response.hovered() { 7.5 } else { 6.5 }, rgb);
    let popup = ui.make_persistent_id(("change-color", id));
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let response = response.on_hover_text("Change source color");
    egui::popup::popup_above_or_below_widget(
        ui,
        popup,
        &response,
        egui::AboveOrBelow::Below,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.spacing_mut().slider_width = 260.;
            egui::color_picker::color_picker_color32(
                ui,
                &mut rgb,
                egui::color_picker::Alpha::Opaque,
            )
        },
    );
    let next = [rgb.r(), rgb.g(), rgb.b()];
    let changed = *color != next;
    *color = next;
    changed
}

fn channel_label(ch: u16, name: &str) -> String {
    if name == format!("Channel {ch:02}") {
        name.into()
    } else {
        format!("Ch {ch:02}  {name}")
    }
}

impl ChannelOneApp {
    pub(super) fn capture_name(&self, idx: usize, ext: &str) -> String {
        let a = self.tiles[idx].assignment.as_ref().unwrap();
        let name = self
            .sources
            .iter()
            .find(|s| s.source_id == a.source_id)
            .map_or("source", |s| s.name.as_str());
        let clean: String = name
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            .take(24)
            .collect();
        format!(
            "{}_ch{:02}_{}.{}",
            if clean.is_empty() { "source" } else { &clean },
            a.channel,
            Local::now().format("%Y%m%d_%H%M%S_%3f"),
            ext
        )
    }

    fn toggle_live(&mut self, ctx: &egui::Context) {
        if !self.sessions.is_empty() {
            self.disconnect_all();
            return;
        }
        let ids: HashSet<_> = self
            .tiles
            .iter()
            .take(self.layout.count())
            .filter_map(|t| t.assignment.as_ref().map(|a| a.source_id.clone()))
            .collect();
        if ids.is_empty() {
            if let Some(id) = self.selected_source_id.clone() {
                self.assign_channel_to_tile(
                    self.selected_tile,
                    &id,
                    self.selected_channel.unwrap_or(1),
                    self.settings.default_stream,
                    ctx,
                );
            } else {
                self.banner = "Select a channel or assign a camera to the grid first.".into();
                self.banner_is_error = false;
            }
        } else {
            for id in ids {
                self.ensure_source_connected(&id, ctx);
            }
        }
    }

    fn step_page(&mut self, forward: bool, ctx: &egui::Context) {
        if self.tour_active {
            let page = if forward {
                self.tour_page + 1
            } else {
                self.tour_page + self.tour_total_pages() - 1
            };
            self.apply_tour_page(page, ctx);
            return;
        }
        let (id, old) = if let Some((id, offset)) = self
            .last_page
            .as_ref()
            .filter(|(id, _)| self.sources.iter().any(|s| &s.source_id == id))
        {
            (id.clone(), *offset)
        } else if let Some(a) = &self.tiles[self.selected_tile].assignment {
            (a.source_id.clone(), 0)
        } else if let Some(id) = self
            .selected_source_id
            .as_ref()
            .or_else(|| self.sources.first().map(|s| &s.source_id))
        {
            (id.clone(), 0)
        } else {
            return;
        };
        let size = self.layout.count();
        let count = self
            .sources
            .iter()
            .find(|s| s.source_id == id)
            .map_or(0, |s| s.channels.len());
        let offset = if !forward {
            old.saturating_sub(size)
        } else if old + size < count {
            old + size
        } else {
            count.saturating_sub(size)
        };
        self.fill_page(&id, offset, !self.sessions.is_empty(), ctx);
    }

    fn add_camera(&mut self, id: &str, ch: u16, ctx: &egui::Context) {
        let n = self.layout.count();
        let visible = &self.tiles[..n];
        let target = if let Some(i) = visible.iter().position(|t| {
            t.assignment
                .as_ref()
                .is_some_and(|a| a.source_id == id && a.channel == ch)
        }) {
            self.selected_tile = i;
            if self.maximized_tile.is_some() {
                self.maximized_tile = Some(i);
            }
            self.ensure_source_connected(id, ctx);
            return;
        } else if let Some(i) = visible.iter().position(|t| t.assignment.is_none()) {
            i
        } else if let Some(next) = [1, 2, 4, 6, 8, 9, 12, 16, 20, 25]
            .into_iter()
            .find(|&count| count > n)
        {
            self.set_layout(resolve_layout(&next.to_string()));
            n
        } else {
            self.selected_tile
        };
        self.selected_tile = target;
        self.maximized_tile = None;
        self.assign_channel_to_tile(target, id, ch, self.settings.default_stream, ctx);
    }

    fn show_transport(&self, ui: &mut egui::Ui) {
        let live = self.sessions.len();
        let relay = self.aggregate_transport() == TransportMode::Relay;
        let mixed = relay
            && self
                .source_transport
                .values()
                .any(|m| *m == TransportMode::Direct);
        let label = if live == 0 {
            if self.settings.allow_relay {
                "DIRECT FIRST · RELAY ON".to_owned()
            } else {
                "DIRECT ONLY".into()
            }
        } else if mixed {
            format!("{live} SOURCES · MIXED")
        } else if relay {
            format!("{live} LIVE · RELAY")
        } else if self.source_transport.is_empty() {
            format!("CONNECTING ({live})")
        } else {
            format!("{live} LIVE · DIRECT")
        };
        let (bg, fg, outline) = if relay || (live == 0 && self.settings.allow_relay) {
            (
                Color32::from_rgb(48, 37, 21),
                ACCENT_AMBER,
                Color32::from_rgb(102, 76, 34),
            )
        } else {
            (
                Color32::from_rgb(22, 41, 37),
                Color32::from_rgb(142, 240, 204),
                Color32::from_rgb(38, 77, 66),
            )
        };
        Frame::new()
            .fill(bg)
            .corner_radius(6.)
            .stroke(Stroke::new(1_f32, outline))
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.label(RichText::new(label).size(11.).strong().color(fg));
            });
    }

    pub(super) fn render_top_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(BG_DARK)
                    .inner_margin(Margin::symmetric(12, 10)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.;
                ui.spacing_mut().interact_size.y = 30.;
                ui.spacing_mut().button_padding.x = 11.;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(egui::Button::new("Sources").selected(self.show_sidebar))
                        .clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }
                    ui.label(
                        RichText::new("Channel One")
                            .size(19.)
                            .strong()
                            .color(TEXT_MAIN),
                    );
                    self.show_transport(ui);
                    self.views_menu(ui, ctx);
                    if ui
                        .button("Logs")
                        .on_hover_text(format!(
                            "Open P2P(A) debug log ({})",
                            diag::log_path().display()
                        ))
                        .clicked()
                    {
                        match diag::open_log_in_os() {
                            Ok(path) => {
                                self.banner = format!("Debug log: {}", path.display());
                                self.banner_is_error = false;
                            }
                            Err(err) => {
                                self.banner = format!(
                                    "Debug log at {} ({err})",
                                    diag::log_path().display()
                                );
                                self.banner_is_error = true;
                            }
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(primary(if self.sessions.is_empty() {
                                "Connect"
                            } else {
                                "Stop all"
                            }))
                            .clicked()
                        {
                            self.toggle_live(ctx);
                        }
                        if ui
                            .button("Fullscreen")
                            .on_hover_text("Show the grid only (F or F11). Esc returns.")
                            .clicked()
                        {
                            self.fullscreen = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                        }
                        let recording = self.tiles[self.selected_tile].recorder.is_some();
                        if ui
                            .button(if recording {
                                "Stop recording"
                            } else {
                                "Record"
                            })
                            .clicked()
                        {
                            self.toggle_recording(self.selected_tile);
                        }
                        if ui
                            .button("Snapshot")
                            .on_hover_text("Save the selected camera as a PNG")
                            .clicked()
                        {
                            self.take_snapshot(self.selected_tile);
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.spacing_mut().button_padding.x = 8.;
                    for (key, label) in [
                        ("1x1", "1"),
                        ("2x2", "4"),
                        ("1+5", "6"),
                        ("3x3", "9"),
                        ("4x3", "12"),
                        ("4x4", "16"),
                    ] {
                        let button = egui::Button::new(label)
                            .selected(self.layout.key == key)
                            .corner_radius(5.)
                            .min_size(Vec2::new(31., 26.));
                        if ui
                            .add(button)
                            .on_hover_text(if key == "1+5" {
                                "1+5 featured".into()
                            } else {
                                key.replace('x', "×")
                            })
                            .clicked()
                        {
                            self.set_layout(resolve_layout(key));
                        }
                    }
                    ui.menu_button("Layouts", |ui| {
                        for spec in all_presets() {
                            if ui
                                .selectable_label(spec.key == self.layout.key, &spec.label)
                                .clicked()
                            {
                                self.set_layout(spec);
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button("Custom (Cols × Rows)…").clicked() {
                            self.custom_grid_modal = CustomGridModal {
                                cols: self.layout.cols,
                                rows: self.layout.rows,
                                open: true,
                            };
                            ui.close_menu();
                        }
                    });
                    // Match the Qt toolbar's stretch on both sides of the paging controls.
                    let remaining = ui.max_rect().right() - ui.cursor().left();
                    ui.add_space(((remaining - 416.) / 2.).max(1.));
                    for (label, forward, tip) in [
                        ("◀", false, "Previous channel page"),
                        ("▶", true, "Next channel page"),
                    ] {
                        if ui.button(label).on_hover_text(tip).clicked() {
                            self.step_page(forward, ctx);
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(if self.tour_active {
                                "Rotating"
                            } else {
                                "Rotate"
                            })
                            .selected(self.tour_active),
                        )
                        .on_hover_text("Cycle through camera pages")
                        .clicked()
                    {
                        if self.tour_active {
                            self.stop_tour();
                        } else if !self.sources.is_empty() {
                            self.tour_active = true;
                            self.apply_tour_page(self.tour_page, ctx);
                        }
                    }
                    let interval = ui
                        .menu_button(format!("{}s    ", self.settings.rotate_interval), |ui| {
                            self.rotation_menu(ui, ctx)
                        })
                        .response
                        .on_hover_text("Rotation interval, scope and playback options");
                    let center = interval.rect.right_center() - Vec2::new(11., 0.);
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![
                            center + Vec2::new(-4., -2.),
                            center + Vec2::new(4., -2.),
                            center + Vec2::new(0., 2.5),
                        ],
                        TEXT_MUTED,
                        Stroke::NONE,
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let scale_mode = self.settings.scale_mode();
                        for (label, mode, tip) in [
                            (
                                "Stretch",
                                ScaleMode::Stretch,
                                "Stretch video to fill the entire tile",
                            ),
                            ("Fill", ScaleMode::Fill, "Crop edges to fill the tile"),
                            ("Fit", ScaleMode::Fit, "Show the complete frame"),
                        ] {
                            if ui
                                .add(egui::Button::new(label).selected(scale_mode == mode))
                                .on_hover_text(tip)
                                .clicked()
                            {
                                self.settings.set_scale_mode(mode);
                                self.save_current_settings();
                            }
                        }
                        let quality = if self.settings.auto_quality {
                            "Auto quality"
                        } else if self.settings.default_stream == 0 {
                            "Mainstream"
                        } else {
                            "Substream"
                        };
                        egui::ComboBox::from_id_salt("quality")
                            .selected_text(quality)
                            .width(115.)
                            .show_ui(ui, |ui| {
                                for (label, auto, stream) in [
                                    ("Auto quality", true, 1),
                                    ("Substream", false, 1),
                                    ("Mainstream", false, 0),
                                ] {
                                    if ui.selectable_label(quality == label, label).clicked() {
                                        self.settings.auto_quality = auto;
                                        self.settings.default_stream = stream;
                                        self.update_quality(true);
                                        self.save_current_settings();
                                    }
                                }
                            });
                    });
                });
            });
    }

    fn rotation_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut changed = false;
        for sec in [5, 10, 15, 30, 60, 120] {
            changed |= ui
                .selectable_value(
                    &mut self.settings.rotate_interval,
                    sec,
                    format!("Every {sec}s"),
                )
                .changed();
        }
        ui.horizontal(|ui| {
            ui.label("Custom");
            changed |= ui
                .add(
                    egui::DragValue::new(&mut self.settings.rotate_interval)
                        .range(2..=600)
                        .suffix("s"),
                )
                .changed();
        });
        ui.separator();
        self.tour_scope_menu(ui, ctx);
        ui.separator();
        changed |= ui
            .checkbox(&mut self.settings.prefetch, "Prefetch next page")
            .changed();
        if ui
            .checkbox(
                &mut self.settings.warm_standby,
                "Keep recent cameras warm (12s)",
            )
            .changed()
        {
            if !self.settings.warm_standby {
                self.standby.clear();
            }
            changed = true;
        }
        let fill = ui
            .checkbox(&mut self.settings.always_fill, "Always fill grid")
            .changed();
        let skip = ui
            .checkbox(&mut self.settings.skip_inactive, "Skip inactive cameras")
            .changed();
        changed |= ui
            .checkbox(
                &mut self.settings.rotate_pause_maximized,
                "Pause while tile is maximized",
            )
            .changed();
        if fill || skip {
            self.refresh_tour(ctx);
        } else if changed {
            self.warm.clear();
            self.sync_active_session_channels();
            self.save_current_settings();
        }
    }

    fn refresh_tour(&mut self, ctx: &egui::Context) {
        self.warm.clear();
        self.skipped.clear();
        self.main_failed.clear();
        if self.tour_active {
            self.apply_tour_page(self.tour_page, ctx);
        }
        self.sync_active_session_channels();
        self.save_current_settings();
    }
}

enum SourceAction {
    Assign(Camera),
    Add(Camera),
    Fill(Camera),
    ToggleHideRotate(Camera),
    Select(String, Option<u16>),
    Test(String),
    Disconnect(String),
    Remove(String),
    Color(String, Option<[u8; 3]>),
}

fn source_menu(
    ui: &mut egui::Ui,
    src: &SourceSpec,
    ch: Option<u16>,
    connected: bool,
    hidden_from_rotate: bool,
    action: &mut Option<SourceAction>,
) {
    let id = &src.source_id;
    if let Some(ch) = ch {
        if ui
            .button(format!("Assign Ch {ch:02} to selected tile"))
            .clicked()
        {
            *action = Some(SourceAction::Assign((id.clone(), ch)));
            ui.close_menu();
        }
        if ui.button("Add to next empty tile").clicked() {
            *action = Some(SourceAction::Add((id.clone(), ch)));
            ui.close_menu();
        }
        let rotate_label = if hidden_from_rotate {
            format!("Include Ch {ch:02} in rotate")
        } else {
            format!("Hide Ch {ch:02} from rotate")
        };
        if ui.button(rotate_label).clicked() {
            *action = Some(SourceAction::ToggleHideRotate((id.clone(), ch)));
            ui.close_menu();
        }
        ui.separator();
    }
    if ui.button("Fill grid from this source").clicked() {
        *action = Some(SourceAction::Fill((id.clone(), ch.unwrap_or(1))));
        ui.close_menu();
    }
    ui.menu_button("Source color", |ui| {
        for (label, rgb) in [
            "Mint", "Blue", "Amber", "Lilac", "Coral", "Cyan", "Pink", "Lime",
        ]
        .into_iter()
        .zip(COLORS)
        {
            if ui
                .button(
                    RichText::new(format!("•  {label}"))
                        .color(Color32::from_rgb(rgb[0], rgb[1], rgb[2])),
                )
                .clicked()
            {
                *action = Some(SourceAction::Color(id.clone(), Some(rgb)));
                ui.close_menu();
            }
        }
        if ui.button("Automatic color").clicked() {
            *action = Some(SourceAction::Color(id.clone(), None));
            ui.close_menu();
        }
    });
    if ui.button("Test login").clicked() {
        *action = Some(SourceAction::Test(id.clone()));
        ui.close_menu();
    }
    if connected && ui.button("Disconnect source").clicked() {
        *action = Some(SourceAction::Disconnect(id.clone()));
        ui.close_menu();
    }
    ui.separator();
    if ui.button("Remove source").clicked() {
        *action = Some(SourceAction::Remove(id.clone()));
        ui.close_menu();
    }
}

impl ChannelOneApp {
    pub(super) fn render_sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_sidebar || self.fullscreen {
            return;
        }
        egui::SidePanel::left("sources_sidebar")
            .default_width(287.)
            .min_width(252.)
            .max_width(380.)
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin {
                left: 12,
                right: 4,
                top: 0,
                bottom: 0,
            }))
            .show(ctx, |ui| self.sidebar_contents(ui, ctx));
    }

    fn sidebar_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.spacing_mut().item_spacing.y = 7.;
        ui.spacing_mut().interact_size.y = 30.;
        ui.columns(2, |cols| {
            if cols[0]
                .add_sized([cols[0].available_width(), 30.], primary("+ EasyLive"))
                .clicked()
            {
                self.easylive_modal.open = true;
                self.easylive_modal.error.clear();
            }
            if cols[1]
                .add_sized(
                    [cols[1].available_width(), 30.],
                    egui::Button::new("+ LAN / RTSP"),
                )
                .clicked()
            {
                self.add_source_modal.open = true;
                self.add_source_modal.error.clear();
            }
        });
        self.account_list(ui, ctx);
        ui.add_enabled(
            !self.sources.is_empty(),
            egui::TextEdit::singleline(&mut self.source_filter)
                .hint_text(RichText::new("Filter sources or channels…").color(TEXT_MUTED))
                .margin(Margin::symmetric(12, 8))
                .background_color(Color32::from_rgb(27, 36, 46))
                .desired_width(f32::INFINITY),
        );
        let mut action = None;
        let height = (ui.available_height() - 159.).max(40.);
        Frame::new()
            .fill(BG_PANEL)
            .corner_radius(8.)
            .stroke(Stroke::new(1_f32, BORDER_SUBTLE))
            .inner_margin(4.)
            .show(ui, |ui| {
                ui.set_height(height);
                ui.set_width(ui.available_width());
                if self.sources.is_empty() {
                    ui.label(
                        RichText::new(
                            "Sign in to EasyLive or Easy7 P2P(A), or add a camera by address.",
                        )
                        .size(12.)
                        .color(TEXT_MUTED),
                    );
                } else {
                    ScrollArea::vertical()
                        .id_salt("camera_tree")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.source_tree(ui, ctx, &mut action);
                        });
                }
            });
        let selected = self
            .selected_source_id
            .clone()
            .filter(|id| self.sources.iter().any(|s| &s.source_id == id));
        ui.columns(2, |cols| {
            if cols[0]
                .add_enabled(
                    selected.is_some(),
                    egui::Button::new("Add to grid")
                        .min_size(Vec2::new(cols[0].available_width(), 28.)),
                )
                .on_hover_text("Add to the next empty tile and expand the grid if needed")
                .clicked()
            {
                action = selected
                    .clone()
                    .map(|id| SourceAction::Add((id, self.selected_channel.unwrap_or(1))));
            }
            if cols[1]
                .add_enabled(
                    selected.is_some(),
                    egui::Button::new("Fill grid")
                        .min_size(Vec2::new(cols[1].available_width(), 28.)),
                )
                .clicked()
            {
                action = selected
                    .clone()
                    .map(|id| SourceAction::Fill((id, self.selected_channel.unwrap_or(1))));
            }
            if cols[0]
                .add_enabled(
                    selected.is_some(),
                    egui::Button::new("Test login")
                        .min_size(Vec2::new(cols[0].available_width(), 28.)),
                )
                .clicked()
            {
                action = selected.clone().map(SourceAction::Test);
            }
            if cols[1]
                .add_sized(
                    [cols[1].available_width(), 28.],
                    egui::Button::new("Clear grid"),
                )
                .clicked()
            {
                self.disconnect_all();
                for i in 0..self.tiles.len() {
                    self.reset_tile(i);
                }
                self.last_page = None;
                self.maximized_tile = None;
                self.save_current_settings();
            }
        });
        ui.spacing_mut().interact_size.y = 18.;
        ui.spacing_mut().icon_width = 14.;
        ui.visuals_mut().widgets.inactive.bg_fill = BG_DARK;
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1_f32, BORDER_SUBTLE);
        ui.visuals_mut().widgets.inactive.fg_stroke.color = Color32::from_rgb(201, 216, 229);
        if ui
            .checkbox(
                &mut self.settings.skip_inactive,
                "Skip inactive cameras in rotation",
            )
            .changed()
        {
            self.refresh_tour(ctx);
        }
        if ui
            .checkbox(&mut self.settings.auto_reconnect, "Auto-reconnect")
            .changed()
        {
            for session in self.sessions.values() {
                session.set_auto_reconnect(self.settings.auto_reconnect);
            }
            self.save_current_settings();
        }
        if ui
            .checkbox(&mut self.settings.allow_relay, "Allow relay fallback")
            .on_hover_text("Applies to V3 only. P2P(A) stays direct only.")
            .changed()
        {
            self.standby.clear();
            self.sync_active_session_channels();
            // Apply the new policy to existing V3 sessions, including fallback connections.
            let ids: Vec<_> = self
                .sources
                .iter()
                .filter(|s| {
                    s.kind == SourceKind::EasyLive && self.sessions.contains_key(&s.source_id)
                })
                .map(|s| s.source_id.clone())
                .collect();
            for id in ids {
                self.disconnect_source(&id);
                if !self.desired_channels_for_source(&id).is_empty() {
                    self.ensure_source_connected(&id, ctx);
                }
            }
            self.save_current_settings();
        }
        if let Some(action) = action {
            self.handle_source(action, ctx);
        }
    }

    fn source_tree(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        action: &mut Option<SourceAction>,
    ) {
        let query = self.source_filter.trim().to_lowercase();
        let mut changed = false;
        let mut matched = false;
        ui.spacing_mut().item_spacing = Vec2::new(3., 2.);
        ui.spacing_mut().button_padding = Vec2::new(4., 3.);
        ui.spacing_mut().interact_size.y = 22.;
        ui.spacing_mut().indent = 14.;
        ui.visuals_mut().indent_has_left_vline = false;
        for src in &self.sources {
            let id = &src.source_id;
            let selected = self.selected_source_id.as_ref() == Some(id);
            let connected = self.sessions.contains_key(id);
            let kind = match src.kind {
                SourceKind::EasyLive => "CLOUD",
                SourceKind::P2pa => "P2P(A)",
                SourceKind::Lan => "LAN",
                SourceKind::Rtsp => "RTSP",
            };
            let status = match self.source_transport.get(id) {
                Some(TransportMode::Relay) => " [RELAY]",
                Some(TransportMode::Direct) if src.kind == SourceKind::P2pa => " [DIRECT ONLY]",
                Some(TransportMode::Direct) => " [DIRECT]",
                _ if connected => " [LIVE]",
                _ => "",
            };
            let header = format!("[{kind}] {}{status}", src.name);
            let show_all = query.is_empty() || header.to_lowercase().contains(&query);
            if !show_all
                && !src
                    .channels
                    .iter()
                    .any(|(ch, cap)| channel_label(*ch, cap).to_lowercase().contains(&query))
            {
                continue;
            }
            matched = true;
            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ctx,
                ui.make_persistent_id(("source", id, !query.is_empty())),
                !query.is_empty()
                    || self.sources.len() <= 3
                    || matches!(src.kind, SourceKind::P2pa | SourceKind::EasyLive),
            );
            if !query.is_empty() {
                state.set_open(true);
            }
            let mut source_rgb = *self
                .settings
                .colors
                .entry(id_key(id))
                .or_insert(COLORS[0]);
            state
                .show_header(ui, |ui| {
                    let color = self.settings.colors.entry(id_key(id)).or_insert(COLORS[0]);
                    changed |= source_swatch(ui, id, color);
                    source_rgb = *color;
                    let response = ui.add(egui::SelectableLabel::new(
                        selected && self.selected_channel.is_none(),
                        RichText::new(&header).size(13.).color(TEXT_MAIN),
                    ));
                    if let Some(status) = self.source_status.get(id) {
                        response.clone().on_hover_text(status);
                    }
                    if response.clicked() || response.secondary_clicked() {
                        *action = Some(SourceAction::Select(id.clone(), None));
                    }
                    if response.double_clicked() {
                        *action = Some(SourceAction::Fill((id.clone(), 1)));
                    }
                    response.context_menu(|ui| source_menu(ui, src, None, connected, false, action));
                })
                .body(|ui| {
                    let dot_color = Color32::from_rgb(source_rgb[0], source_rgb[1], source_rgb[2]);
                    for (ch, cap) in &src.channels {
                        let label = channel_label(*ch, cap);
                        if !show_all && !label.to_lowercase().contains(&query) {
                            continue;
                        }
                        let hidden_rotate = self.is_hidden_from_rotate(id, *ch);
                        let active = selected && self.selected_channel == Some(*ch);
                        let (row, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 22.),
                            Sense::click_and_drag(),
                        );
                        if ui.is_rect_visible(row) {
                            if active || response.hovered() {
                                ui.painter().rect_filled(
                                    row,
                                    4.,
                                    if active {
                                        Color32::from_rgb(35, 55, 71)
                                    } else {
                                        Color32::from_rgb(26, 39, 51)
                                    },
                                );
                            }
                            ui.painter().circle_filled(
                                row.left_center() + Vec2::new(11., 0.),
                                2.8,
                                if hidden_rotate {
                                    Color32::from_rgba_unmultiplied(
                                        source_rgb[0],
                                        source_rgb[1],
                                        source_rgb[2],
                                        95,
                                    )
                                } else {
                                    dot_color
                                },
                            );
                            let right_reserve = if hidden_rotate { 54. } else { 4. };
                            let text_color = if hidden_rotate { TEXT_MUTED } else { TEXT_MAIN };
                            let mut job = egui::text::LayoutJob::simple_singleline(
                                label,
                                egui::FontId::proportional(13.),
                                text_color,
                            );
                            job.wrap.max_rows = 1;
                            job.wrap.max_width = (row.width() - 21. - right_reserve).max(8.);
                            job.wrap.break_anywhere = true;
                            let text = ui.fonts(|f| f.layout_job(job));
                            ui.painter().galley(
                                row.left_center() + Vec2::new(21., -text.size().y * 0.5),
                                text,
                                text_color,
                            );
                            if hidden_rotate {
                                let pill = Rect::from_min_size(
                                    Pos2::new(row.right() - 48., row.center().y - 7.5),
                                    Vec2::new(44., 15.),
                                );
                                ui.painter().rect_filled(
                                    pill,
                                    3.,
                                    Color32::from_rgba_unmultiplied(45, 58, 72, 200),
                                );
                                ui.painter().text(
                                    pill.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "HIDDEN",
                                    egui::FontId::proportional(9.),
                                    TEXT_MUTED,
                                );
                            }
                        }
                        response.dnd_set_drag_payload(CameraDrag::Camera((id.clone(), *ch)));
                        if response.secondary_clicked() {
                            *action = Some(SourceAction::Select(id.clone(), Some(*ch)));
                        }
                        if response.double_clicked() {
                            *action = Some(SourceAction::Add((id.clone(), *ch)));
                        } else if response.clicked() {
                            *action = Some(SourceAction::Assign((id.clone(), *ch)));
                        }
                        let response = if hidden_rotate {
                            response.on_hover_text("Hidden from rotate (right-click to include)")
                        } else {
                            response
                        };
                        response.context_menu(|ui| {
                            source_menu(ui, src, Some(*ch), connected, hidden_rotate, action)
                        });
                    }
                });
        }
        if !matched {
            ui.colored_label(TEXT_MUTED, "No matching cameras.");
        }
        if changed {
            self.save_current_settings();
        }
    }

    fn handle_source(&mut self, action: SourceAction, ctx: &egui::Context) {
        if matches!(
            action,
            SourceAction::Add(_) | SourceAction::Fill(_) | SourceAction::Assign(_)
        ) && self.tour_active
        {
            self.stop_tour();
        }
        match action {
            SourceAction::Select(id, ch) => {
                self.selected_source_id = Some(id);
                self.selected_channel = ch;
                if self.tour_active && self.settings.rotate_scope == "selected" {
                    self.apply_tour_page(0, ctx);
                }
            }
            SourceAction::Assign((id, ch)) => {
                self.selected_source_id = Some(id.clone());
                self.selected_channel = Some(ch);
                self.last_page = None;
                self.assign_channel_to_tile(
                    self.selected_tile,
                    &id,
                    ch,
                    self.settings.default_stream,
                    ctx,
                );
            }
            SourceAction::Add((id, ch)) => {
                self.selected_source_id = Some(id.clone());
                self.selected_channel = Some(ch);
                self.last_page = None;
                self.add_camera(&id, ch, ctx);
            }
            SourceAction::Fill((id, ch)) => {
                self.selected_source_id = Some(id.clone());
                let offset = self
                    .sources
                    .iter()
                    .find(|s| s.source_id == id)
                    .and_then(|s| s.channels.iter().position(|(n, _)| *n >= ch))
                    .unwrap_or(0);
                if offset == 0 {
                    self.fill_grid_from_source(&id, ctx);
                } else {
                    self.fill_page(&id, offset, true, ctx);
                }
            }
            SourceAction::ToggleHideRotate((id, ch)) => {
                let hidden = self.is_hidden_from_rotate(&id, ch);
                self.set_hidden_from_rotate(&id, ch, !hidden, ctx);
            }
            SourceAction::Test(id) => self.test_source(&id, ctx),
            SourceAction::Disconnect(id) => self.disconnect_source(&id),
            SourceAction::Remove(id) => {
                self.disconnect_source(&id);
                self.sources.retain(|s| s.source_id != id);
                for i in 0..self.tiles.len() {
                    if self.tiles[i]
                        .assignment
                        .as_ref()
                        .is_some_and(|a| a.source_id == id)
                    {
                        self.reset_tile(i);
                    }
                }
                if self.selected_source_id.as_ref() == Some(&id) {
                    self.selected_source_id = None;
                    self.selected_channel = None;
                }
                self.save_current_settings();
            }
            SourceAction::Color(id, rgb) => {
                let key = id_key(&id);
                if let Some(rgb) = rgb {
                    self.settings.colors.insert(key, rgb);
                } else {
                    self.settings.colors.remove(&key);
                }
                self.save_current_settings();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(ctx: &egui::Context) -> ChannelOneApp {
        let path = std::env::temp_dir().join(format!("channel-ui-{}.json", rand::random::<u64>()));
        let mut settings = AppSettings::default();
        settings.layout = "2x2".into();
        settings.custom_sources.push(SavedSource {
            source_id: "home".into(),
            name: "Front Gate".into(),
            kind: "lan".into(),
            host: "test.invalid".into(),
            port: 3000,
            username: String::new(),
            url: String::new(),
            channel_count: 12,
        });
        save_settings(&path, &settings).unwrap();
        let mut app = ChannelOneApp::from_settings(ctx, path);
        app.sessions
            .insert("home".into(), SessionHandle::mock("home"));
        app
    }

    #[test]
    fn late_events_do_not_affect_a_replacement_session() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.fill_grid_from_source("home", &ctx);
        let old = app.sessions["home"].sender(app.events_tx.clone());
        // Keep both handles alive to test identity independently of cancellation.
        let _retiring = app
            .sessions
            .insert("home".into(), SessionHandle::mock("home"))
            .unwrap();
        let current = app.sessions["home"].sender(app.events_tx.clone());
        current
            .send(SessionEvent::Status {
                source_id: "home".into(),
                text: "New connection".into(),
            })
            .unwrap();
        for event in [
            SessionEvent::Status {
                source_id: "home".into(),
                text: "Old connection".into(),
            },
            SessionEvent::Transport {
                source_id: "home".into(),
                mode: TransportMode::Relay,
            },
            SessionEvent::ChannelCount {
                source_id: "home".into(),
                count: 100,
            },
            SessionEvent::Frame {
                source_id: "home".into(),
                channel: 1,
                delivery: None,
                frame: DecodedFrame {
                    width: 2,
                    height: 2,
                    rgba: vec![99; 16],
                },
            },
            SessionEvent::Stopped {
                source_id: "home".into(),
                message: "Login failed".into(),
            },
        ] {
            old.send(event).unwrap();
        }
        app.drain_events(&ctx);
        assert!(app.sessions.contains_key("home"));
        assert_eq!(app.source_status["home"], "New connection");
        assert!(!app.source_transport.contains_key("home"));
        assert_eq!(
            app.sources
                .iter()
                .find(|s| s.source_id == "home")
                .unwrap()
                .channels
                .len(),
            12
        );
        assert!(app.tiles[0].last_frame.is_none());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn duplicate_and_hidden_tiles_share_pixels_even_when_rotated() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.fill_grid_from_source("home", &ctx);
        app.set_tile_camera(1, "home", 1, 1);
        app.tiles[1].rotation_deg = 90;
        app.maximized_tile = Some(0);
        let frame = DecodedFrame {
            width: 2,
            height: 3,
            rgba: vec![7; 24],
        };
        let original = frame.rgba.as_ptr();
        app.sessions["home"]
            .sender(app.events_tx.clone())
            .send(SessionEvent::Frame {
                source_id: "home".into(),
                channel: 1,
                delivery: None,
                frame,
            })
            .unwrap();
        app.drain_events(&ctx);
        let first = app.tiles[0].last_frame.as_ref().unwrap();
        let second = app.tiles[1].last_frame.as_ref().unwrap();
        assert_eq!(first.rgba.as_ptr(), original);
        assert!(Arc::ptr_eq(first, second));
        assert!(Arc::ptr_eq(first, &oriented(first, 0)));
        assert_eq!(oriented(second, 90).width, 3);
        assert!(app.tiles[1].texture.is_none());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn implicit_recording_stop_reports_failed_finalization() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.fill_grid_from_source("home", &ctx);
        let path = app.settings_path.with_extension("mp4");
        app.tiles[2].recorder = Some(Mp4Recorder::new(path.clone()));
        app.set_layout(resolve_layout("1x1"));
        assert!(app.tiles[2].recorder.is_none());
        assert_eq!(app.finalizing.len(), 1);
        let until = Instant::now() + Duration::from_secs(10);
        while !app.finalizing.is_empty() && Instant::now() < until {
            app.poll_recordings();
            thread::sleep(Duration::from_millis(10));
        }
        assert!(app.banner_is_error);
        assert_eq!(app.recording_errors.len(), 1);
        assert!(!path.exists());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn selected_channel_assignment_paging_and_expansion() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.selected_tile = 2;
        app.handle_source(SourceAction::Assign(("home".into(), 3)), &ctx);
        assert_eq!(app.selected_tile, 2);
        assert_eq!(app.tiles[2].assignment.as_ref().unwrap().channel, 3);
        app.handle_source(SourceAction::Fill(("home".into(), 3)), &ctx);
        assert_eq!(
            app.desired_channels_for_source("home"),
            [(3, 1), (4, 1), (5, 1), (6, 1)]
        );
        app.step_page(true, &ctx);
        assert_eq!(
            app.desired_channels_for_source("home"),
            [(7, 1), (8, 1), (9, 1), (10, 1)]
        );
        app.step_page(false, &ctx);
        app.add_camera("home", 5, &ctx);
        assert_eq!(app.selected_tile, 2);
        assert_eq!(app.layout.count(), 4);
        app.add_camera("home", 11, &ctx);
        assert_eq!(app.layout.count(), 6);
        assert_eq!(app.selected_tile, 4);
        assert!(app.capture_name(4, "png").starts_with("FrontGate_ch11_"));
        app.disconnect_all();
        app.step_page(false, &ctx);
        assert!(app.sessions.is_empty());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn fullscreen_esc_and_hidden_camera_texture_refresh() {
        let ctx = egui::Context::default();
        let mut app = setup(&ctx);
        app.fill_grid_from_source("home", &ctx);
        app.maximized_tile = Some(0);
        for channel in [1, 2] {
            app.sessions["home"]
                .sender(app.events_tx.clone())
                .send(SessionEvent::Frame {
                    delivery: None,
                    source_id: "home".into(),
                    channel,
                    frame: DecodedFrame {
                        width: 2,
                        height: 2,
                        rgba: vec![channel as u8; 16],
                    },
                })
                .unwrap();
        }
        app.drain_events(&ctx);
        assert!(app.tiles[0].texture.is_some() && app.tiles[1].texture.is_none());
        assert_eq!(app.tiles[1].last_frame.as_ref().unwrap().rgba[0], 2);
        for (key, fullscreen, zoomed) in [
            (egui::Key::F, true, true),
            (egui::Key::Escape, false, true),
            (egui::Key::Escape, false, false),
            (egui::Key::F11, true, false),
        ] {
            let input = egui::RawInput {
                events: vec![true, false]
                    .into_iter()
                    .map(|pressed| egui::Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: false,
                        modifiers: Default::default(),
                    })
                    .collect(),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                app.handle_shortcuts(ctx);
                app.render_video_wall(ctx);
            });
            assert_eq!(app.fullscreen, fullscreen);
            assert_eq!(app.maximized_tile.is_some(), zoomed);
        }
        assert!(app.tiles[1].texture.is_some());
        app.disconnect_all();
        assert!(app.tiles[0].texture.is_none() && app.tiles[1].last_frame.is_none());
        std::fs::remove_file(app.settings_path).unwrap();
    }

    #[test]
    fn controls_and_source_filter_render_at_minimum_window_size() {
        let ctx = egui::Context::default();
        configure_dark_theme(&ctx);
        let mut app = setup(&ctx);
        app.source_filter = "channel 03".into();
        let mut text = Vec::new();
        for _ in 0..3 {
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(860., 540.))),
                    ..Default::default()
                },
                |ctx| {
                    app.render_top_bar(ctx);
                    app.render_status_bar(ctx);
                    app.render_sidebar(ctx);
                    app.render_video_wall(ctx);
                },
            );
            text.clear();
            for item in output.shapes {
                if let egui::Shape::Text(t) = item.shape {
                    text.push((t.galley.text().to_owned(), t.pos));
                }
            }
        }
        ctx.fonts(|fonts| {
            for glyph in "◀▶•×…·°".chars() {
                assert!(
                    fonts.has_glyph(&egui::FontId::proportional(13.), glyph),
                    "Unsupported toolbar glyph {glyph}"
                );
            }
        });
        for label in [
            "Stop all",
            "Snapshot",
            "Rotate",
            "Channel 03",
            "Fit",
            "Fill",
            "Add to grid",
            "Clear grid",
            "Allow relay fallback",
        ] {
            assert!(
                text.iter()
                    .any(|(s, pos)| s == label && pos.y < 540. && pos.x < 860.),
                "Missing control {label}: {text:?}"
            );
        }
        assert!(!text.iter().any(|(s, _)| s == "Channel 04"));
        std::fs::remove_file(app.settings_path).unwrap();
    }
}
