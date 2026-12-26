//! Viewer controls shared by the live and demo windows.
use super::*;
use crate::app::icons::{self, Icon};
use crate::i18n::{self, Language};

fn source_swatch(ui: &mut egui::Ui, id: &str, color: &mut [u8; 3], tip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(14.), Sense::click());
    let mut rgb = Color32::from_rgb(color[0], color[1], color[2]);
    ui.painter().circle_filled(
        rect.center(),
        if response.hovered() { 5.8 } else { 4.8 },
        rgb,
    );
    let popup = ui.make_persistent_id(("change-color", id));
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let response = response.on_hover_text(tip);
    egui::popup::popup_above_or_below_widget(
        ui,
        popup,
        &response,
        egui::AboveOrBelow::Below,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.spacing_mut().slider_width = 240.;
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

fn channel_label(lang: Language, ch: u16, name: &str) -> String {
    if name == format!("Channel {ch:02}") {
        match lang {
            Language::En => format!("Channel {ch:02}"),
            Language::Th => format!("ช่อง {ch:02}"),
        }
    } else {
        format!("{ch:02} · {name}")
    }
}

fn capsule_frame() -> Frame {
    Frame::new()
        .fill(BG_SURFACE)
        .corner_radius(7.)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .inner_margin(Margin::symmetric(3, 2))
}

fn seg_text_btn(ui: &mut egui::Ui, label: &str, selected: bool, min_w: f32, tip: &str) -> bool {
    let font = egui::FontId::proportional(11.5);
    let fg = if selected {
        Color32::from_rgb(144, 238, 204)
    } else {
        TEXT_MAIN
    };
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    let w = (galley.size().x + 10.).max(min_w).ceil();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if selected {
            Color32::from_rgb(26, 58, 50)
        } else if resp.hovered() {
            Color32::from_rgb(33, 45, 58)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected {
            Stroke::new(1.0_f32, Color32::from_rgb(64, 150, 122))
        } else {
            Stroke::NONE
        };
        ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
        if stroke != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(5), stroke, egui::StrokeKind::Inside);
        }
        let text_col = if selected {
            Color32::from_rgb(144, 238, 204)
        } else if resp.hovered() {
            TEXT_MAIN
        } else {
            Color32::from_rgb(176, 194, 211)
        };
        ui.painter().galley(
            Pos2::new(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_col,
        );
    }
    resp.on_hover_text(tip).clicked()
}

fn draw_brand_mark(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(5), Color32::from_rgb(24, 54, 47));
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0_f32, Color32::from_rgb(76, 178, 144)),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .circle_stroke(rect.center(), 4.5, Stroke::new(1.5_f32, ACCENT_MINT));
        ui.painter().circle_filled(rect.center(), 1.8, ACCENT_MINT);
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
                self.banner = self
                    .lang()
                    .pick(
                        "Select a channel or assign a camera to the grid first.",
                        "กรุณาเลือกช่องกล้องหรือลากกล้องลงในกริดก่อน",
                    )
                    .into();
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

    fn show_transport(&self, ui: &mut egui::Ui, compact: bool) {
        let lang = self.lang();
        let live = self.sessions.len();
        let relay = self.aggregate_transport() == TransportMode::Relay;
        let mixed = relay
            && self
                .source_transport
                .values()
                .any(|m| *m == TransportMode::Direct);
        let label = i18n::transport_badge(
            lang,
            live,
            self.settings.allow_relay,
            relay,
            mixed,
            !self.source_transport.is_empty(),
        );
        let (bg, fg, dot, outline) = if relay || (live == 0 && self.settings.allow_relay) {
            (
                Color32::from_rgb(44, 34, 19),
                ACCENT_AMBER,
                ACCENT_AMBER,
                Color32::from_rgb(94, 70, 32),
            )
        } else if live > 0 {
            (
                Color32::from_rgb(18, 42, 36),
                Color32::from_rgb(142, 240, 204),
                ACCENT_MINT,
                Color32::from_rgb(42, 92, 77),
            )
        } else {
            (
                Color32::from_rgb(20, 28, 37),
                TEXT_MUTED,
                Color32::from_rgb(98, 168, 144),
                BORDER_SUBTLE,
            )
        };
        let resp = Frame::new()
            .fill(bg)
            .corner_radius(10.)
            .stroke(Stroke::new(1.0_f32, outline))
            .inner_margin(Margin::symmetric(if compact { 6 } else { 8 }, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(7.), Sense::hover());
                    ui.painter().circle_filled(dr.center(), 3.0, dot);
                    if !compact {
                        ui.label(RichText::new(&label).size(10.5).strong().color(fg));
                    }
                });
            })
            .response;
        resp.on_hover_text(label);
    }

    pub(super) fn open_debug_log(&mut self) {
        let lang = self.lang();
        match diag::open_log_in_os() {
            Ok(path) => {
                self.banner = match lang {
                    Language::En => format!("Debug log: {}", path.display()),
                    Language::Th => format!("ไฟล์บันทึก: {}", path.display()),
                };
                self.banner_is_error = false;
            }
            Err(err) => {
                self.banner = match lang {
                    Language::En => format!("Debug log at {} ({err})", diag::log_path().display()),
                    Language::Th => {
                        format!("ไฟล์บันทึกอยู่ที่ {} ({err})", diag::log_path().display())
                    }
                };
                self.banner_is_error = true;
            }
        }
    }

    pub(super) fn render_top_bar(&mut self, ctx: &egui::Context) {
        if self.fullscreen {
            return;
        }
        let lang = self.lang();
        let win_w = ctx.screen_rect().width();
        let show_brand_text = win_w >= 1180.0;
        let compact_transport = win_w < 1020.0;
        let full_grid_presets = win_w >= 960.0;
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 33, 44)))
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 5.;
                ui.spacing_mut().interact_size.y = 26.;
                ui.horizontal(|ui| {
                    // ── Left: Sidebar toggle + Brand + Live Transport pill
                    if icons::icon_btn(
                        ui,
                        Icon::Sidebar,
                        self.show_sidebar,
                        None,
                        26.0,
                        lang.pick("Toggle camera sidebar", "ซ่อน/แสดงแถบรายการกล้อง"),
                    )
                    .clicked()
                    {
                        self.show_sidebar = !self.show_sidebar;
                    }
                    draw_brand_mark(ui);
                    if show_brand_text {
                        ui.label(
                            RichText::new("Channel One")
                                .size(14.5)
                                .strong()
                                .color(TEXT_MAIN),
                        );
                    }
                    self.show_transport(ui, compact_transport);
                    icons::toolbar_divider(ui);

                    // ── Grid Layout capsule
                    capsule_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        let presets: &[(&str, &str)] = if full_grid_presets {
                            &[
                                ("1x1", "1"),
                                ("2x2", "4"),
                                ("1+5", "6"),
                                ("3x3", "9"),
                                ("4x3", "12"),
                                ("4x4", "16"),
                            ]
                        } else {
                            &[("1x1", "1"), ("2x2", "4"), ("3x3", "9"), ("4x4", "16")]
                        };
                        for &(key, label) in presets {
                            let tip = if key == "1+5" {
                                lang.pick("1+5 featured grid", "กริด 1+5 ช่องหลักใหญ่").to_owned()
                            } else {
                                key.replace('x', "×")
                            };
                            if seg_text_btn(ui, label, self.layout.key == key, 22., &tip) {
                                self.set_layout(resolve_layout(key));
                            }
                        }
                        icons::icon_menu_button(
                            ui,
                            "layouts_menu",
                            Icon::Grid,
                            None,
                            false,
                            22.0,
                            lang.pick("More grid layouts", "เลย์เอาต์กริดเพิ่มเติม"),
                            |ui| {
                                for spec in all_presets() {
                                    if ui
                                        .selectable_label(spec.key == self.layout.key, &spec.label)
                                        .clicked()
                                    {
                                        self.set_layout(spec);
                                        icons::close_popup(ui);
                                    }
                                }
                                ui.separator();
                                if ui
                                    .button(lang.pick(
                                        "Custom (Cols × Rows)…",
                                        "กำหนดเอง (คอลัมน์ × แถว)…",
                                    ))
                                    .clicked()
                                {
                                    self.custom_grid_modal = CustomGridModal {
                                        cols: self.layout.cols,
                                        rows: self.layout.rows,
                                        open: true,
                                    };
                                    icons::close_popup(ui);
                                }
                            },
                        );
                    });
                    icons::toolbar_divider(ui);

                    // ── Paging & Auto-Rotate capsule
                    capsule_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        if icons::icon_btn(
                            ui,
                            Icon::Prev,
                            false,
                            None,
                            22.0,
                            lang.pick("Previous camera page", "หน้ากล้องก่อนหน้า"),
                        )
                        .clicked()
                        {
                            self.step_page(false, ctx);
                        }
                        if icons::icon_btn(
                            ui,
                            Icon::Next,
                            false,
                            None,
                            22.0,
                            lang.pick("Next camera page", "หน้ากล้องถัดไป"),
                        )
                        .clicked()
                        {
                            self.step_page(true, ctx);
                        }
                        if icons::icon_btn(
                            ui,
                            Icon::Rotate,
                            self.tour_active,
                            None,
                            22.0,
                            if self.tour_active {
                                lang.pick("Stop auto-rotate", "หยุดหมุนกล้องอัตโนมัติ")
                            } else {
                                lang.pick("Start auto-rotate patrol", "เริ่มหมุนหน้ากล้องอัตโนมัติ")
                            },
                        )
                        .clicked()
                        {
                            if self.tour_active {
                                self.stop_tour();
                            } else if !self.sources.is_empty() {
                                self.tour_active = true;
                                self.apply_tour_page(self.tour_page, ctx);
                            }
                        }
                        let sec_label = match lang {
                            Language::En => format!("{}s", self.settings.rotate_interval),
                            Language::Th => format!("{}วิ", self.settings.rotate_interval),
                        };
                        icons::dropdown_menu_button(
                            ui,
                            "rotate_cfg_popup",
                            &sec_label,
                            if self.tour_active {
                                ACCENT_MINT
                            } else {
                                TEXT_MUTED
                            },
                            Color32::TRANSPARENT,
                            Stroke::NONE,
                            22.0,
                            210.0,
                            lang.pick(
                                "Rotation interval, scope & playback options",
                                "ตั้งค่าเวลาหมุน ขอบเขตกล้อง และตัวเลือกการเล่น",
                            ),
                            |ui| self.rotation_menu(ui, ctx),
                        );
                    });

                    // ── Right controls (laid out right-to-left)
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.;

                        // Primary Connect / Stop button
                        let live = !self.sessions.is_empty();
                        let (btn_icon, btn_lbl, btn_bg, btn_fg, btn_stroke) = if live {
                            (
                                Icon::Stop,
                                lang.pick("Stop", "หยุด"),
                                Color32::from_rgb(76, 30, 38),
                                Color32::from_rgb(255, 198, 204),
                                Stroke::new(1.0_f32, Color32::from_rgb(142, 54, 66)),
                            )
                        } else {
                            (
                                Icon::Play,
                                lang.pick("Connect", "เชื่อมต่อ"),
                                ACCENT_MINT,
                                Color32::from_rgb(10, 32, 28),
                                Stroke::NONE,
                            )
                        };
                        if icons::pill_button(ui, btn_icon, btn_lbl, btn_bg, btn_fg, btn_stroke, 26.0)
                            .on_hover_text(if live {
                                lang.pick("Disconnect all cameras", "ตัดการเชื่อมต่อกล้องทั้งหมด")
                            } else {
                                lang.pick("Connect cameras in grid", "เชื่อมต่อกล้องในกริด")
                            })
                            .clicked()
                        {
                            self.toggle_live(ctx);
                        }

                        // Instant Language toggle pill (EN / ไทย)
                        if icons::pill_button(
                            ui,
                            Icon::Globe,
                            lang.short_label(),
                            BG_SURFACE,
                            Color32::from_rgb(196, 214, 230),
                            Stroke::new(1.0_f32, BORDER_SUBTLE),
                            26.0,
                        )
                        .on_hover_text(lang.pick(
                            "Switch language to ไทย (Thai)",
                            "สลับภาษาเป็น English (อังกฤษ)",
                        ))
                        .clicked()
                        {
                            let next = lang.toggle();
                            self.settings.set_lang(next);
                            self.save_current_settings();
                            self.banner = next
                                .pick("Language switched to English.", "เปลี่ยนภาษาเป็นภาษาไทยแล้ว")
                                .into();
                            self.banner_is_error = false;
                        }

                        // Settings gear popover
                        icons::icon_menu_button(
                            ui,
                            "settings_popover",
                            Icon::Settings,
                            None,
                            false,
                            26.0,
                            lang.pick("Settings & diagnostics", "ตั้งค่าและบันทึกการทำงาน"),
                            |ui| {
                                ui.set_min_width(235.0);
                                ui.label(
                                    RichText::new(lang.pick("Playback & Network", "การเล่นและเครือข่าย"))
                                        .size(11.5)
                                        .strong()
                                        .color(TEXT_MUTED),
                                );
                                if ui
                                    .checkbox(
                                        &mut self.settings.auto_reconnect,
                                        lang.pick("Auto-reconnect", "เชื่อมต่อใหม่อัตโนมัติ"),
                                    )
                                    .changed()
                                {
                                    for session in self.sessions.values() {
                                        session.set_auto_reconnect(self.settings.auto_reconnect);
                                    }
                                    self.save_current_settings();
                                }
                                if ui
                                    .checkbox(
                                        &mut self.settings.skip_inactive,
                                        lang.pick(
                                            "Skip inactive cameras in rotation",
                                            "ข้ามกล้องที่ไม่มีภาพระหว่างหมุน",
                                        ),
                                    )
                                    .changed()
                                {
                                    self.refresh_tour(ctx);
                                }
                                if ui
                                    .checkbox(
                                        &mut self.settings.resume_live,
                                        lang.pick(
                                            "Resume live streams on startup",
                                            "เชื่อมต่อสตรีมอัตโนมัติเมื่อเปิดแอป",
                                        ),
                                    )
                                    .changed()
                                {
                                    self.save_current_settings();
                                }
                                if ui
                                    .checkbox(
                                        &mut self.settings.allow_relay,
                                        lang.pick(
                                            "Allow relay fallback (V3 only)",
                                            "อนุญาตรีเลย์สำรอง (เฉพาะ V3)",
                                        ),
                                    )
                                    .on_hover_text(lang.pick(
                                        "Applies to EasyLive V3 only. P2P(A) stays direct only.",
                                        "ใช้ได้เฉพาะ EasyLive V3 เท่านั้น ส่วน P2P(A) จะเชื่อมต่อตรงเสมอ",
                                    ))
                                    .changed()
                                {
                                    self.standby.clear();
                                    self.sync_active_session_channels();
                                    let ids: Vec<_> = self
                                        .sources
                                        .iter()
                                        .filter(|s| {
                                            s.kind == SourceKind::EasyLive
                                                && self.sessions.contains_key(&s.source_id)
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
                                ui.separator();
                                if icons::menu_row_button(
                                    ui,
                                    Icon::Log,
                                    lang.pick("Open P2P(A) Debug Log", "เปิดไฟล์บันทึก P2P(A)"),
                                    None,
                                ) {
                                    self.open_debug_log();
                                    icons::close_popup(ui);
                                }
                                if icons::menu_row_button(
                                    ui,
                                    Icon::Trash,
                                    lang.pick("Clear all grid tiles", "ล้างช่องกริดทั้งหมด"),
                                    Some(ACCENT_RED),
                                ) {
                                    self.clear_all_tiles();
                                    icons::close_popup(ui);
                                }
                            },
                        );

                        // Fullscreen
                        if icons::icon_btn(
                            ui,
                            Icon::Fullscreen,
                            false,
                            None,
                            26.0,
                            lang.pick(
                                "Fullscreen video wall (F or F11, Esc to exit)",
                                "เต็มหน้าจอ (กด F หรือ F11, กด Esc เพื่อออก)",
                            ),
                        )
                        .clicked()
                        {
                            self.fullscreen = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                        }

                        // Record selected tile
                        let recording = self.tiles[self.selected_tile].recorder.is_some();
                        if icons::icon_btn(
                            ui,
                            Icon::Record,
                            recording,
                            recording.then_some(ACCENT_RED),
                            26.0,
                            if recording {
                                lang.pick(
                                    "Stop MP4 recording on selected tile",
                                    "หยุดบันทึกวิดีโอ MP4 ในช่องที่เลือก",
                                )
                            } else {
                                lang.pick(
                                    "Record selected tile to MP4",
                                    "บันทึกวิดีโอ MP4 จากช่องที่เลือก",
                                )
                            },
                        )
                        .clicked()
                        {
                            self.toggle_recording(self.selected_tile);
                        }

                        // Snapshot selected tile
                        if icons::icon_btn(
                            ui,
                            Icon::Camera,
                            false,
                            None,
                            26.0,
                            lang.pick(
                                "Save PNG snapshot of selected tile",
                                "บันทึกภาพนิ่ง PNG ของช่องที่เลือก",
                            ),
                        )
                        .clicked()
                        {
                            self.take_snapshot(self.selected_tile);
                        }

                        // Views menu
                        self.views_menu(ui, ctx);
                        icons::toolbar_divider(ui);

                        // Scale Mode icon capsule (Fit / Fill / Stretch)
                        capsule_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 2.;
                            let scale_mode = self.settings.scale_mode();
                            for (icon, mode, tip) in [
                                (
                                    Icon::Stretch,
                                    ScaleMode::Stretch,
                                    lang.pick(
                                        "Stretch video to fill tile",
                                        "ยืดภาพให้เต็มช่อง",
                                    ),
                                ),
                                (
                                    Icon::Fill,
                                    ScaleMode::Fill,
                                    lang.pick(
                                        "Fill tile (crop edges, keep ratio)",
                                        "เต็มกรอบ (ตัดขอบ รักษาสัดส่วน)",
                                    ),
                                ),
                                (
                                    Icon::Fit,
                                    ScaleMode::Fit,
                                    lang.pick(
                                        "Fit complete frame inside tile",
                                        "พอดีกรอบ (แสดงภาพครบทั้งเฟรม)",
                                    ),
                                ),
                            ] {
                                if icons::icon_btn(ui, icon, scale_mode == mode, None, 22.0, tip)
                                    .clicked()
                                {
                                    self.settings.set_scale_mode(mode);
                                    self.save_current_settings();
                                }
                            }
                        });

                        // Compact Stream Quality pill menu
                        let quality_short = if self.settings.auto_quality {
                            lang.pick("Auto", "ออโต้")
                        } else if self.settings.default_stream == 0 {
                            "HD"
                        } else {
                            "SD"
                        };
                        icons::dropdown_menu_button(
                            ui,
                            "quality_menu_btn",
                            quality_short,
                            TEXT_MAIN,
                            BG_SURFACE,
                            Stroke::new(1.0_f32, BORDER_SUBTLE),
                            26.0,
                            165.0,
                            lang.pick(
                                "Stream quality (Auto switches HD on large tiles, SD on small tiles)",
                                "คุณภาพสตรีม (อัตโนมัติจะเลือก HD เมื่อช่องใหญ่ และ SD เมื่อช่องเล็ก)",
                            ),
                            |ui| {
                                for (label, auto, stream) in [
                                    (lang.pick("Auto quality", "คุณภาพอัตโนมัติ"), true, 1),
                                    (lang.pick("Substream (SD)", "สตรีมรอง (SD)"), false, 1),
                                    (lang.pick("Mainstream (HD)", "สตรีมหลัก (HD)"), false, 0),
                                ] {
                                    let active = self.settings.auto_quality == auto
                                        && (auto || self.settings.default_stream == stream);
                                    if ui.selectable_label(active, label).clicked() {
                                        self.settings.auto_quality = auto;
                                        self.settings.default_stream = stream;
                                        self.update_quality(true);
                                        self.save_current_settings();
                                        icons::close_popup(ui);
                                    }
                                }
                            },
                        );
                    });
                });
            });
    }

    pub(super) fn clear_all_tiles(&mut self) {
        self.disconnect_all();
        for i in 0..self.tiles.len() {
            self.reset_tile(i);
        }
        self.last_page = None;
        self.maximized_tile = None;
        self.save_current_settings();
    }

    fn rotation_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang();
        let mut changed = false;
        ui.label(
            RichText::new(lang.pick("Rotation Interval", "ระยะเวลาหมุนหน้ากล้อง"))
                .size(11.0)
                .strong()
                .color(TEXT_MUTED),
        );
        for sec in [5, 10, 15, 30, 60, 120] {
            changed |= ui
                .selectable_value(
                    &mut self.settings.rotate_interval,
                    sec,
                    i18n::every_secs(lang, sec),
                )
                .changed();
        }
        ui.horizontal(|ui| {
            ui.label(lang.pick("Custom", "กำหนดเอง"));
            changed |= ui
                .add(
                    egui::DragValue::new(&mut self.settings.rotate_interval)
                        .range(2..=600)
                        .suffix(lang.pick("s", " วิ")),
                )
                .changed();
        });
        ui.separator();
        self.tour_scope_menu(ui, ctx);
        ui.separator();
        changed |= ui
            .checkbox(
                &mut self.settings.prefetch,
                lang.pick("Prefetch next page", "โหลดหน้าถัดไปล่วงหน้า"),
            )
            .changed();
        if ui
            .checkbox(
                &mut self.settings.warm_standby,
                lang.pick(
                    "Keep recent cameras warm (12s)",
                    "คงการเชื่อมต่อกล้องล่าสุดไว้ (12 วิ)",
                ),
            )
            .changed()
        {
            if !self.settings.warm_standby {
                self.standby.clear();
            }
            changed = true;
        }
        let fill = ui
            .checkbox(
                &mut self.settings.always_fill,
                lang.pick("Always fill grid", "เติมให้เต็มกริดเสมอ"),
            )
            .changed();
        let skip = ui
            .checkbox(
                &mut self.settings.skip_inactive,
                lang.pick("Skip inactive cameras", "ข้ามกล้องที่ไม่มีภาพ"),
            )
            .changed();
        changed |= ui
            .checkbox(
                &mut self.settings.rotate_pause_maximized,
                lang.pick(
                    "Pause while tile is maximized",
                    "หยุดหมุนชั่วคราวเมื่อขยายช่อง",
                ),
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
    lang: Language,
    src: &SourceSpec,
    ch: Option<u16>,
    connected: bool,
    hidden_from_rotate: bool,
    action: &mut Option<SourceAction>,
) {
    let id = &src.source_id;
    if let Some(ch) = ch {
        if ui.button(i18n::assign_ch_label(lang, ch)).clicked() {
            *action = Some(SourceAction::Assign((id.clone(), ch)));
            ui.close_menu();
        }
        if ui
            .button(lang.pick("Add to next empty tile", "เพิ่มลงช่องว่างถัดไป"))
            .clicked()
        {
            *action = Some(SourceAction::Add((id.clone(), ch)));
            ui.close_menu();
        }
        let rotate_label = if hidden_from_rotate {
            i18n::include_ch_rotate(lang, ch)
        } else {
            i18n::hide_ch_rotate(lang, ch)
        };
        if ui.button(rotate_label).clicked() {
            *action = Some(SourceAction::ToggleHideRotate((id.clone(), ch)));
            ui.close_menu();
        }
        ui.separator();
    }
    if ui
        .button(lang.pick("Fill grid from this source", "เติมกริดจากแหล่งนี้"))
        .clicked()
    {
        *action = Some(SourceAction::Fill((id.clone(), ch.unwrap_or(1))));
        ui.close_menu();
    }
    ui.menu_button(lang.pick("Source color", "สีประจำแหล่ง"), |ui| {
        for (idx, rgb) in COLORS.into_iter().enumerate() {
            let label = i18n::color_name(lang, idx);
            if ui
                .button(
                    RichText::new(format!("●  {label}"))
                        .color(Color32::from_rgb(rgb[0], rgb[1], rgb[2])),
                )
                .clicked()
            {
                *action = Some(SourceAction::Color(id.clone(), Some(rgb)));
                ui.close_menu();
            }
        }
        if ui
            .button(lang.pick("Automatic color", "สีอัตโนมัติ"))
            .clicked()
        {
            *action = Some(SourceAction::Color(id.clone(), None));
            ui.close_menu();
        }
    });
    if ui
        .button(lang.pick("Test connection", "ทดสอบการเชื่อมต่อ"))
        .clicked()
    {
        *action = Some(SourceAction::Test(id.clone()));
        ui.close_menu();
    }
    if connected
        && ui
            .button(lang.pick("Disconnect source", "ตัดการเชื่อมต่อแหล่งนี้"))
            .clicked()
    {
        *action = Some(SourceAction::Disconnect(id.clone()));
        ui.close_menu();
    }
    ui.separator();
    if ui
        .button(
            RichText::new(lang.pick("Remove source", "ลบแหล่งนี้")).color(ACCENT_RED),
        )
        .clicked()
    {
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
            .default_width(248.)
            .min_width(220.)
            .max_width(360.)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 33, 44)))
                    .inner_margin(Margin {
                        left: 8,
                        right: 8,
                        top: 8,
                        bottom: 6,
                    }),
            )
            .show(ctx, |ui| self.sidebar_contents(ui, ctx));
    }

    fn sidebar_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang();
        ui.spacing_mut().item_spacing.y = 6.;

        // ── Compact 1-row Quick-Add Source Bar (+ Cloud | + P2P(A) | + LAN)
        ui.columns(3, |cols| {
            cols[0].spacing_mut().item_spacing.x = 0.;
            cols[1].spacing_mut().item_spacing.x = 0.;
            cols[2].spacing_mut().item_spacing.x = 0.;
            if cols[0]
                .add_sized(
                    [cols[0].available_width(), 27.],
                    egui::Button::new(
                        RichText::new(lang.pick("+ Cloud", "+ คลาวด์"))
                            .size(11.5)
                            .strong()
                            .color(Color32::from_rgb(10, 32, 28)),
                    )
                    .fill(ACCENT_MINT)
                    .stroke(Stroke::NONE)
                    .corner_radius(6.),
                )
                .on_hover_text(lang.pick(
                    "Sign in to EasyLive V3 + P2P(A)",
                    "เข้าสู่ระบบ EasyLive V3 + P2P(A)",
                ))
                .clicked()
            {
                self.easylive_modal.open = true;
                self.easylive_modal.error.clear();
            }
            if cols[1]
                .add_sized(
                    [cols[1].available_width(), 27.],
                    egui::Button::new(RichText::new("+ P2P(A)").size(11.5).color(TEXT_MAIN))
                        .fill(BG_SURFACE)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(6.),
                )
                .on_hover_text(lang.pick(
                    "Sign in to Easy7 P2P(A) only (direct only)",
                    "เข้าสู่ระบบ Easy7 P2P(A) เท่านั้น (เชื่อมต่อตรง)",
                ))
                .clicked()
            {
                self.open_standalone_a_login();
            }
            if cols[2]
                .add_sized(
                    [cols[2].available_width(), 27.],
                    egui::Button::new(RichText::new("+ LAN").size(11.5).color(TEXT_MAIN))
                        .fill(BG_SURFACE)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(6.),
                )
                .on_hover_text(lang.pick(
                    "Add LAN NVR or RTSP URL",
                    "เพิ่มเครื่องบันทึก LAN หรือลิงก์ RTSP",
                ))
                .clicked()
            {
                self.add_source_modal.open = true;
                self.add_source_modal.error.clear();
            }
        });

        self.account_list(ui, ctx);

        // ── Search Box with icon + clear button
        Frame::new()
            .fill(BG_SURFACE)
            .corner_radius(7.)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    let (sr, _) = ui.allocate_exact_size(Vec2::splat(13.), Sense::hover());
                    icons::draw_icon(ui.painter(), sr, Icon::Search, TEXT_MUTED);
                    let clear_w = if self.source_filter.is_empty() { 0. } else { 20. };
                    ui.add_enabled(
                        !self.sources.is_empty(),
                        egui::TextEdit::singleline(&mut self.source_filter)
                            .frame(false)
                            .hint_text(
                                RichText::new(lang.pick("Search cameras…", "ค้นหากล้องหรือช่อง…"))
                                    .size(12.)
                                    .color(TEXT_MUTED),
                            )
                            .desired_width((ui.available_width() - clear_w).max(60.)),
                    );
                    if !self.source_filter.is_empty()
                        && icons::icon_btn(
                            ui,
                            Icon::Close,
                            false,
                            Some(TEXT_MUTED),
                            16.0,
                            lang.pick("Clear search", "ล้างคำค้นหา"),
                        )
                        .clicked()
                    {
                        self.source_filter.clear();
                    }
                });
            });

        // ── Full-height Source Tree
        let mut action = None;
        let height = (ui.available_height() - 32.).max(60.);
        Frame::new()
            .fill(BG_DARK)
            .corner_radius(8.)
            .stroke(Stroke::new(1_f32, Color32::from_rgb(26, 36, 48)))
            .inner_margin(4.)
            .show(ui, |ui| {
                ui.set_height(height);
                ui.set_width(ui.available_width());
                if self.sources.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(24.);
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(26.), Sense::hover());
                            icons::draw_icon(
                                ui.painter(),
                                ir,
                                Icon::Camera,
                                Color32::from_rgb(76, 94, 112),
                            );
                            ui.add_space(8.);
                            ui.label(
                                RichText::new(lang.pick(
                                    "No camera sources yet",
                                    "ยังไม่มีแหล่งกล้อง",
                                ))
                                .size(12.5)
                                .strong()
                                .color(Color32::from_rgb(176, 194, 211)),
                            );
                            ui.add_space(4.);
                            ui.label(
                                RichText::new(lang.pick(
                                    "Use + Cloud, + P2P(A), or + LAN above.",
                                    "กดปุ่ม + คลาวด์, + P2P(A) หรือ + LAN ด้านบน",
                                ))
                                .size(11.)
                                .color(TEXT_MUTED),
                            );
                        });
                    });
                } else {
                    ScrollArea::vertical()
                        .id_salt("camera_tree")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.source_tree(ui, ctx, &mut action);
                        });
                }
            });

        // ── Slim Bottom Quick-Action Bar
        let selected = self
            .selected_source_id
            .clone()
            .filter(|id| self.sources.iter().any(|s| &s.source_id == id));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            if ui
                .add_enabled(
                    selected.is_some(),
                    egui::Button::new(
                        RichText::new(lang.pick("Fill grid", "เติมลงกริด")).size(11.5),
                    )
                    .min_size(Vec2::new(76., 24.))
                    .corner_radius(6.),
                )
                .on_hover_text(lang.pick(
                    "Fill all grid tiles from the selected recorder",
                    "เติมกล้องจากเครื่องบันทึกที่เลือกลงทุกช่องในกริด",
                ))
                .clicked()
            {
                action = selected
                    .clone()
                    .map(|id| SourceAction::Fill((id, self.selected_channel.unwrap_or(1))));
            }
            if ui
                .add_enabled(
                    selected.is_some(),
                    egui::Button::new(
                        RichText::new(lang.pick("Add tile", "เพิ่มช่อง")).size(11.5),
                    )
                    .min_size(Vec2::new(70., 24.))
                    .corner_radius(6.),
                )
                .on_hover_text(lang.pick(
                    "Add selected channel to next empty tile",
                    "เพิ่มช่องที่เลือกลงในช่องว่างถัดไป",
                ))
                .clicked()
            {
                action = selected
                    .clone()
                    .map(|id| SourceAction::Add((id, self.selected_channel.unwrap_or(1))));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::icon_btn(
                    ui,
                    Icon::Trash,
                    false,
                    Some(TEXT_MUTED),
                    24.0,
                    lang.pick("Clear all tiles", "ล้างกริดทั้งหมด"),
                )
                .clicked()
                {
                    self.clear_all_tiles();
                }
            });
        });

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
        let lang = self.lang();
        let query = self.source_filter.trim().to_lowercase();
        let mut changed = false;
        let mut matched = false;
        let visible_cams: HashSet<(&str, u16)> = self
            .tiles
            .iter()
            .take(self.layout.count())
            .filter_map(|t| {
                t.assignment
                    .as_ref()
                    .map(|a| (a.source_id.as_str(), a.channel))
            })
            .collect();

        ui.spacing_mut().item_spacing = Vec2::new(3., 2.);
        ui.spacing_mut().button_padding = Vec2::new(4., 2.);
        ui.spacing_mut().interact_size.y = 22.;
        ui.spacing_mut().indent = 12.;
        ui.visuals_mut().indent_has_left_vline = false;

        for src in &self.sources {
            let id = &src.source_id;
            let selected = self.selected_source_id.as_ref() == Some(id);
            let connected = self.sessions.contains_key(id);
            let (kind_tag, kind_bg, kind_fg) = match src.kind {
                SourceKind::EasyLive => (
                    "V3",
                    Color32::from_rgb(20, 44, 58),
                    Color32::from_rgb(122, 206, 248),
                ),
                SourceKind::P2pa => (
                    "P2P",
                    Color32::from_rgb(20, 48, 41),
                    Color32::from_rgb(133, 228, 193),
                ),
                SourceKind::Lan => (
                    "LAN",
                    Color32::from_rgb(26, 38, 56),
                    Color32::from_rgb(142, 184, 244),
                ),
                SourceKind::Rtsp => (
                    "RTSP",
                    Color32::from_rgb(44, 32, 58),
                    Color32::from_rgb(204, 172, 248),
                ),
            };
            let show_all = query.is_empty()
                || src.name.to_lowercase().contains(&query)
                || kind_tag.to_lowercase().contains(&query);
            if !show_all
                && !src
                    .channels
                    .iter()
                    .any(|(ch, cap)| channel_label(lang, *ch, cap).to_lowercase().contains(&query))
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
                    changed |= source_swatch(
                        ui,
                        id,
                        color,
                        lang.pick("Change source color", "เปลี่ยนสีประจำแหล่ง"),
                    );
                    source_rgb = *color;

                    // Compact protocol badge
                    Frame::new()
                        .fill(kind_bg)
                        .corner_radius(3.)
                        .inner_margin(Margin::symmetric(4, 1))
                        .show(ui, |ui| {
                            ui.label(RichText::new(kind_tag).size(9.5).strong().color(kind_fg));
                        });

                    // Live status dot if connected
                    if connected {
                        let dot_col = match self.source_transport.get(id) {
                            Some(TransportMode::Relay) => ACCENT_AMBER,
                            Some(TransportMode::Direct) => ACCENT_MINT,
                            _ => Color32::from_rgb(138, 168, 210),
                        };
                        let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 3.0, dot_col);
                    }

                    let name_w = (ui.available_width() - 22.).max(40.);
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        src.name.clone(),
                        egui::FontId::proportional(12.5),
                        if selected && self.selected_channel.is_none() {
                            ACCENT_MINT
                        } else {
                            TEXT_MAIN
                        },
                    );
                    job.wrap.max_rows = 1;
                    job.wrap.max_width = name_w;
                    job.wrap.break_anywhere = true;
                    let response = ui.add(
                        egui::Label::new(job)
                            .sense(Sense::click())
                            .selectable(false),
                    );
                    if let Some(status) = self.source_status.get(id) {
                        response.clone().on_hover_text(status);
                    }
                    if response.clicked() || response.secondary_clicked() {
                        *action = Some(SourceAction::Select(id.clone(), None));
                    }
                    if response.double_clicked() {
                        *action = Some(SourceAction::Fill((id.clone(), 1)));
                    }
                    response.context_menu(|ui| {
                        source_menu(ui, lang, src, None, connected, false, action)
                    });

                    // Quick "Fill grid" icon button on right
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_btn(
                            ui,
                            Icon::Grid,
                            false,
                            Some(TEXT_MUTED),
                            18.0,
                            lang.pick("Fill grid with this source", "เติมกล้องแหล่งนี้ลงกริด"),
                        )
                        .clicked()
                        {
                            *action = Some(SourceAction::Fill((id.clone(), 1)));
                        }
                    });
                })
                .body(|ui| {
                    let dot_color = Color32::from_rgb(source_rgb[0], source_rgb[1], source_rgb[2]);
                    for (ch, cap) in &src.channels {
                        let label = channel_label(lang, *ch, cap);
                        if !show_all && !label.to_lowercase().contains(&query) {
                            continue;
                        }
                        let hidden_rotate = self.is_hidden_from_rotate(id, *ch);
                        let on_grid = visible_cams.contains(&(id.as_str(), *ch));
                        let active = selected && self.selected_channel == Some(*ch);
                        let (row, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 23.),
                            Sense::click_and_drag(),
                        );
                        let hovered = response.hovered();
                        let icon_rect = Rect::from_min_size(
                            Pos2::new(row.right() - 21., row.center().y - 9.),
                            Vec2::splat(18.),
                        );
                        let icon_hovered = hovered
                            && ui.rect_contains_pointer(icon_rect)
                            && (hidden_rotate || hovered);
                        if ui.is_rect_visible(row) {
                            if active || hovered {
                                ui.painter().rect_filled(
                                    row,
                                    5.,
                                    if active {
                                        Color32::from_rgb(28, 48, 60)
                                    } else {
                                        Color32::from_rgb(22, 32, 43)
                                    },
                                );
                            }
                            let dot_pos = row.left_center() + Vec2::new(10., 0.);
                            if on_grid {
                                ui.painter().circle_stroke(
                                    dot_pos,
                                    4.5,
                                    Stroke::new(
                                        1.2_f32,
                                        Color32::from_rgba_unmultiplied(
                                            source_rgb[0],
                                            source_rgb[1],
                                            source_rgb[2],
                                            150,
                                        ),
                                    ),
                                );
                            }
                            ui.painter().circle_filled(
                                dot_pos,
                                if on_grid { 2.8 } else { 2.3 },
                                if hidden_rotate {
                                    Color32::from_rgba_unmultiplied(
                                        source_rgb[0],
                                        source_rgb[1],
                                        source_rgb[2],
                                        80,
                                    )
                                } else {
                                    dot_color
                                },
                            );
                            let right_reserve = if hidden_rotate || hovered { 24. } else { 6. };
                            let text_color = if hidden_rotate {
                                TEXT_MUTED
                            } else if on_grid {
                                Color32::from_rgb(245, 250, 255)
                            } else {
                                Color32::from_rgb(214, 226, 238)
                            };
                            let mut job = egui::text::LayoutJob::simple_singleline(
                                label,
                                egui::FontId::proportional(12.2),
                                text_color,
                            );
                            job.wrap.max_rows = 1;
                            job.wrap.max_width = (row.width() - 20. - right_reserve).max(8.);
                            job.wrap.break_anywhere = true;
                            let text = ui.fonts(|f| f.layout_job(job));
                            ui.painter().galley(
                                row.left_center() + Vec2::new(20., -text.size().y * 0.5),
                                text,
                                text_color,
                            );
                            if hidden_rotate {
                                if icon_hovered {
                                    ui.painter().rect_filled(
                                        icon_rect,
                                        CornerRadius::same(4),
                                        Color32::from_rgb(42, 56, 70),
                                    );
                                }
                                icons::draw_icon(
                                    ui.painter(),
                                    icon_rect.shrink(3.),
                                    Icon::EyeOff,
                                    if icon_hovered { ACCENT_MINT } else { TEXT_MUTED },
                                );
                            } else if hovered {
                                if icon_hovered {
                                    ui.painter().rect_filled(
                                        icon_rect,
                                        CornerRadius::same(4),
                                        Color32::from_rgb(36, 62, 56),
                                    );
                                }
                                icons::draw_icon(
                                    ui.painter(),
                                    icon_rect.shrink(3.5),
                                    Icon::Plus,
                                    if icon_hovered { ACCENT_MINT } else { TEXT_MUTED },
                                );
                            }
                        }
                        response.dnd_set_drag_payload(CameraDrag::Camera((id.clone(), *ch)));
                        if response.secondary_clicked() {
                            *action = Some(SourceAction::Select(id.clone(), Some(*ch)));
                        }
                        if response.clicked() && icon_hovered {
                            if hidden_rotate {
                                *action = Some(SourceAction::ToggleHideRotate((id.clone(), *ch)));
                            } else {
                                *action = Some(SourceAction::Add((id.clone(), *ch)));
                            }
                        } else if response.double_clicked() {
                            *action = Some(SourceAction::Add((id.clone(), *ch)));
                        } else if response.clicked() {
                            *action = Some(SourceAction::Assign((id.clone(), *ch)));
                        }
                        let tip = if hidden_rotate {
                            lang.pick(
                                "Hidden from auto-rotate · Click eye icon to include",
                                "ซ่อนจากการหมุนอัตโนมัติ · คลิกไอคอนตาเพื่อนำกลับมา",
                            )
                        } else if icon_hovered {
                            lang.pick("Add to next empty tile", "เพิ่มลงช่องว่างถัดไป")
                        } else {
                            lang.pick(
                                "Click to show in selected tile · Drag onto any tile · Right-click for options",
                                "คลิกเพื่อแสดงในช่องที่เลือก · ลากวางลงช่องใดก็ได้ · คลิกขวาเพื่อดูตัวเลือก",
                            )
                        };
                        response.on_hover_text(tip).context_menu(|ui| {
                            source_menu(ui, lang, src, Some(*ch), connected, hidden_rotate, action)
                        });
                    }
                });
        }
        if !matched {
            ui.centered_and_justified(|ui| {
                ui.colored_label(
                    TEXT_MUTED,
                    lang.pick("No matching cameras.", "ไม่พบกล้องที่ตรงกับคำค้นหา"),
                );
            });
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
        configure_fonts(&ctx);
        configure_dark_theme(&ctx);
        let mut app = setup(&ctx);
        app.source_filter = "channel 03".into();

        let render = |app: &mut ChannelOneApp| {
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
                        let w = t.galley.size().x;
                        text.push((t.galley.text().to_owned(), t.pos, w));
                    }
                }
            }
            text
        };

        // English mode at 860x540
        let text_en = render(&mut app);
        ctx.fonts(|fonts| {
            for glyph in "◀▶•×…·°ไทยกล้อง".chars() {
                assert!(
                    fonts.has_glyph(&egui::FontId::proportional(13.), glyph),
                    "Unsupported UI glyph {glyph}"
                );
            }
        });
        for label in [
            "Stop",
            "EN",
            "Auto",
            "15s",
            "+ Cloud",
            "+ P2P(A)",
            "+ LAN",
            "Channel 03",
            "Fill grid",
            "Add tile",
        ] {
            assert!(
                text_en
                    .iter()
                    .any(|(s, pos, _)| s == label && pos.y < 540. && pos.x < 860.),
                "Missing EN control {label}: {text_en:?}"
            );
        }
        let rotate_en = text_en.iter().find(|(s, _, _)| s == "15s").unwrap();
        let quality_en = text_en.iter().find(|(s, _, _)| s == "Auto").unwrap();
        assert!(
            rotate_en.1.x + rotate_en.2 + 8.0 < quality_en.1.x,
            "EN top-bar left/right collision: rotate={rotate_en:?}, quality={quality_en:?}"
        );
        assert!(!text_en.iter().any(|(s, _, _)| s == "Channel 04"));

        // Thai mode at 860x540
        app.settings.set_lang(Language::Th);
        app.source_filter = "03".into();
        let text_th = render(&mut app);
        for label in [
            "หยุด",
            "ไทย",
            "ออโต้",
            "15วิ",
            "+ คลาวด์",
            "+ P2P(A)",
            "+ LAN",
            "ช่อง 03",
            "เติมลงกริด",
            "เพิ่มช่อง",
        ] {
            assert!(
                text_th
                    .iter()
                    .any(|(s, pos, _)| s == label && pos.y < 540. && pos.x < 860.),
                "Missing TH control {label}: {text_th:?}"
            );
        }
        let rotate_th = text_th.iter().find(|(s, _, _)| s == "15วิ").unwrap();
        let quality_th = text_th.iter().find(|(s, _, _)| s == "ออโต้").unwrap();
        assert!(
            rotate_th.1.x + rotate_th.2 + 8.0 < quality_th.1.x,
            "TH top-bar left/right collision: rotate={rotate_th:?}, quality={quality_th:?}"
        );
        assert!(!text_th.iter().any(|(s, _, _)| s == "ช่อง 04"));
        std::fs::remove_file(app.settings_path).unwrap();
    }
}
