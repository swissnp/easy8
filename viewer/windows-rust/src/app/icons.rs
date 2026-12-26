//! Crisp, DPI-independent vector icons drawn directly with `egui::Painter`.
//! Avoids missing-glyph boxes across Windows/macOS/Linux and keeps toolbars compact.

use eframe::egui::{
    self, Color32, CornerRadius, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sidebar,
    Grid,
    Prev,
    Next,
    Rotate,
    Play,
    Stop,
    Camera,
    Record,
    Fullscreen,
    Settings,
    Log,
    Bookmark,
    Fit,
    Fill,
    Stretch,
    Plus,
    Search,
    EyeOff,
    Trash,
    Maximize,
    Restore,
    RotateCw,
    Close,
    Refresh,
    ChevronDown,
    Globe,
}

pub fn draw_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.21).clamp(1.3, 1.9), color);
    let thin = Stroke::new((s * 0.16).clamp(1.1, 1.5), color);

    match icon {
        Icon::Sidebar => {
            let box_r = Rect::from_center_size(c, Vec2::new(s * 1.75, s * 1.45));
            painter.rect_stroke(box_r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            let split_x = box_r.left() + box_r.width() * 0.36;
            painter.line_segment(
                [Pos2::new(split_x, box_r.top() + 1.), Pos2::new(split_x, box_r.bottom() - 1.)],
                stroke,
            );
        }
        Icon::Grid => {
            let gap = s * 0.22;
            let cell = s * 0.68;
            for r in 0..2 {
                for col in 0..2 {
                    let x = c.x - cell - gap * 0.5 + col as f32 * (cell + gap);
                    let y = c.y - cell - gap * 0.5 + r as f32 * (cell + gap);
                    let cr = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));
                    painter.rect_stroke(cr, CornerRadius::same(1), thin, StrokeKind::Inside);
                }
            }
        }
        Icon::Prev => {
            let pts = vec![
                Pos2::new(c.x + s * 0.28, c.y - s * 0.58),
                Pos2::new(c.x - s * 0.32, c.y),
                Pos2::new(c.x + s * 0.28, c.y + s * 0.58),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Next => {
            let pts = vec![
                Pos2::new(c.x - s * 0.28, c.y - s * 0.58),
                Pos2::new(c.x + s * 0.32, c.y),
                Pos2::new(c.x - s * 0.28, c.y + s * 0.58),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Rotate | Icon::Refresh => {
            let r = s * 0.66;
            let mut pts = Vec::with_capacity(14);
            let start = -std::f32::consts::FRAC_PI_4;
            let sweep = std::f32::consts::TAU * 0.74;
            for i in 0..=12 {
                let a = start + sweep * (i as f32 / 12.0);
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, stroke));
            let tip = Pos2::new(c.x + r * start.cos(), c.y + r * start.sin());
            painter.line_segment([tip, tip + Vec2::new(-s * 0.44, s * 0.04)], stroke);
            painter.line_segment([tip, tip + Vec2::new(-s * 0.06, -s * 0.44)], stroke);
        }
        Icon::RotateCw => {
            let r = s * 0.62;
            let mut pts = Vec::with_capacity(12);
            let start = std::f32::consts::FRAC_PI_2;
            let sweep = std::f32::consts::TAU * 0.7;
            for i in 0..=10 {
                let a = start + sweep * (i as f32 / 10.0);
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, stroke));
            let end_a = start + sweep;
            let tip = Pos2::new(c.x + r * end_a.cos(), c.y + r * end_a.sin());
            painter.line_segment([tip, tip + Vec2::new(s * 0.05, -s * 0.42)], stroke);
            painter.line_segment([tip, tip + Vec2::new(-s * 0.42, -s * 0.05)], stroke);
        }
        Icon::Play => {
            let pts = vec![
                Pos2::new(c.x - s * 0.42, c.y - s * 0.58),
                Pos2::new(c.x + s * 0.62, c.y),
                Pos2::new(c.x - s * 0.42, c.y + s * 0.58),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Stop => {
            let sq = Rect::from_center_size(c, Vec2::splat(s * 1.05));
            painter.rect_filled(sq, CornerRadius::same(2), color);
        }
        Icon::Camera => {
            let body = Rect::from_center_size(
                c + Vec2::new(0., s * 0.12),
                Vec2::new(s * 1.72, s * 1.18),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            let top = Rect::from_center_size(
                Pos2::new(c.x, body.top() - s * 0.14),
                Vec2::new(s * 0.66, s * 0.28),
            );
            painter.rect_filled(top, CornerRadius::same(1), color);
            painter.circle_stroke(body.center(), s * 0.34, stroke);
        }
        Icon::Record => {
            painter.circle_stroke(c, s * 0.72, stroke);
            painter.circle_filled(c, s * 0.38, color);
        }
        Icon::Fullscreen | Icon::Maximize => {
            let d = s * 0.68;
            let leg = s * 0.46;
            for (sx, sy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let corner = Pos2::new(c.x + sx * d, c.y + sy * d);
                painter.line_segment(
                    [corner, Pos2::new(corner.x - sx * leg, corner.y)],
                    stroke,
                );
                painter.line_segment(
                    [corner, Pos2::new(corner.x, corner.y - sy * leg)],
                    stroke,
                );
            }
        }
        Icon::Restore => {
            let d = s * 0.24;
            let leg = s * 0.44;
            for (sx, sy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let corner = Pos2::new(c.x + sx * d, c.y + sy * d);
                painter.line_segment(
                    [corner, Pos2::new(corner.x + sx * leg, corner.y)],
                    stroke,
                );
                painter.line_segment(
                    [corner, Pos2::new(corner.x, corner.y + sy * leg)],
                    stroke,
                );
            }
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.36, stroke);
            let r_in = s * 0.56;
            let r_out = s * 0.80;
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = Pos2::new(c.x + r_in * a.cos(), c.y + r_in * a.sin());
                let p1 = Pos2::new(c.x + r_out * a.cos(), c.y + r_out * a.sin());
                painter.line_segment([p0, p1], stroke);
            }
        }
        Icon::Log => {
            let doc = Rect::from_center_size(c, Vec2::new(s * 1.35, s * 1.65));
            painter.rect_stroke(doc, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for dy in [-0.36, 0.0, 0.36] {
                let y = c.y + s * dy;
                painter.line_segment(
                    [Pos2::new(doc.left() + s * 0.3, y), Pos2::new(doc.right() - s * 0.3, y)],
                    thin,
                );
            }
        }
        Icon::Bookmark => {
            let l = c.x - s * 0.48;
            let r = c.x + s * 0.48;
            let t = c.y - s * 0.68;
            let b = c.y + s * 0.72;
            let pts = vec![
                Pos2::new(l, b),
                Pos2::new(l, t),
                Pos2::new(r, t),
                Pos2::new(r, b),
                Pos2::new(c.x, c.y + s * 0.32),
                Pos2::new(l, b),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Fit => {
            let outer = Rect::from_center_size(c, Vec2::new(s * 1.75, s * 1.35));
            let inner = Rect::from_center_size(c, Vec2::new(s * 1.0, s * 0.85));
            painter.rect_stroke(outer, CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_filled(inner, CornerRadius::same(1), color);
        }
        Icon::Fill => {
            let outer = Rect::from_center_size(c, Vec2::new(s * 1.75, s * 1.35));
            let inner = outer.shrink(s * 0.26);
            painter.rect_stroke(outer, CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_filled(inner, CornerRadius::same(1), color);
        }
        Icon::Stretch => {
            let outer = Rect::from_center_size(c, Vec2::new(s * 1.75, s * 1.35));
            painter.rect_stroke(outer, CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.56, c.y), Pos2::new(c.x + s * 0.56, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.56, c.y), Pos2::new(c.x - s * 0.28, c.y - s * 0.28)],
                thin,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.56, c.y), Pos2::new(c.x - s * 0.28, c.y + s * 0.28)],
                thin,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.56, c.y), Pos2::new(c.x + s * 0.28, c.y - s * 0.28)],
                thin,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.56, c.y), Pos2::new(c.x + s * 0.28, c.y + s * 0.28)],
                thin,
            );
        }
        Icon::Plus => {
            let d = s * 0.58;
            painter.line_segment([Pos2::new(c.x - d, c.y), Pos2::new(c.x + d, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - d), Pos2::new(c.x, c.y + d)], stroke);
        }
        Icon::Search => {
            let glass_c = c + Vec2::new(-s * 0.14, -s * 0.14);
            let r = s * 0.50;
            painter.circle_stroke(glass_c, r, stroke);
            painter.line_segment(
                [
                    glass_c + Vec2::splat(r * 0.72),
                    c + Vec2::new(s * 0.68, s * 0.68),
                ],
                stroke,
            );
        }
        Icon::EyeOff => {
            let l = Pos2::new(c.x - s * 0.72, c.y);
            let r = Pos2::new(c.x + s * 0.72, c.y);
            let top = Pos2::new(c.x, c.y - s * 0.45);
            let bot = Pos2::new(c.x, c.y + s * 0.45);
            painter.add(egui::Shape::line(vec![l, top, r, bot, l], thin));
            painter.line_segment(
                [Pos2::new(c.x - s * 0.62, c.y + s * 0.58), Pos2::new(c.x + s * 0.62, c.y - s * 0.58)],
                stroke,
            );
        }
        Icon::Trash => {
            let top_y = c.y - s * 0.52;
            painter.line_segment(
                [Pos2::new(c.x - s * 0.68, top_y), Pos2::new(c.x + s * 0.68, top_y)],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.26, top_y - s * 0.22),
                    Pos2::new(c.x + s * 0.26, top_y - s * 0.22),
                ],
                stroke,
            );
            let bin = Rect::from_min_max(
                Pos2::new(c.x - s * 0.48, top_y),
                Pos2::new(c.x + s * 0.48, c.y + s * 0.68),
            );
            painter.rect_stroke(bin, CornerRadius::same(1), thin, StrokeKind::Inside);
        }
        Icon::Close => {
            let d = s * 0.46;
            painter.line_segment(
                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                stroke,
            );
        }
        Icon::ChevronDown => {
            let pts = vec![
                Pos2::new(c.x - s * 0.48, c.y - s * 0.20),
                Pos2::new(c.x, c.y + s * 0.30),
                Pos2::new(c.x + s * 0.48, c.y - s * 0.20),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Globe => {
            let r = s * 0.72;
            painter.circle_stroke(c, r, thin);
            painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], thin);
            painter.line_segment([Pos2::new(c.x, c.y - r), Pos2::new(c.x, c.y + r)], thin);
        }
    }
}

pub fn icon_btn(
    ui: &mut Ui,
    icon: Icon,
    selected: bool,
    accent: Option<Color32>,
    size: f32,
    tip: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let fg = if let Some(col) = accent {
            col
        } else if selected {
            Color32::from_rgb(138, 232, 198)
        } else if resp.hovered() {
            Color32::from_rgb(242, 247, 252)
        } else {
            Color32::from_rgb(168, 186, 204)
        };
        let bg = if selected {
            Color32::from_rgb(26, 56, 49)
        } else if resp.is_pointer_button_down_on() {
            Color32::from_rgb(33, 47, 61)
        } else if resp.hovered() {
            Color32::from_rgb(28, 39, 51)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected {
            Stroke::new(1.0_f32, Color32::from_rgb(66, 152, 124))
        } else if resp.hovered() {
            Stroke::new(1.0_f32, Color32::from_rgb(46, 62, 78))
        } else {
            Stroke::NONE
        };
        ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        if stroke != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
        }
        draw_icon(ui.painter(), rect.shrink(size * 0.24), icon, fg);
    }
    resp.on_hover_text(tip)
}

pub fn toolbar_divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(5., 18.), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().line_segment(
            [
                Pos2::new(rect.center().x, rect.top() + 1.),
                Pos2::new(rect.center().x, rect.bottom() - 1.),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(35, 47, 60)),
        );
    }
}

pub fn pill_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    fill: Color32,
    fg: Color32,
    stroke: Stroke,
    height: f32,
) -> Response {
    let font = egui::FontId::proportional(12.0);
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    let pad_x = 9.0;
    let icon_sz = 13.0;
    let gap = if label.is_empty() { 0.0 } else { 5.0 };
    let width = (pad_x * 2.0 + icon_sz + gap + galley.size().x).ceil();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if resp.is_pointer_button_down_on() {
            fill.gamma_multiply(0.88)
        } else if resp.hovered() {
            Color32::from_rgb(
                fill.r().saturating_add(12),
                fill.g().saturating_add(12),
                fill.b().saturating_add(12),
            )
        } else {
            fill
        };
        ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
        if stroke != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(7), stroke, StrokeKind::Inside);
        }
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + pad_x + icon_sz * 0.5, rect.center().y),
            Vec2::splat(icon_sz),
        );
        draw_icon(ui.painter(), icon_rect, icon, fg);
        if !label.is_empty() {
            ui.painter().galley(
                Pos2::new(
                    icon_rect.right() + gap,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                fg,
            );
        }
    }
    resp
}

pub fn icon_menu_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    icon: Icon,
    label: Option<&str>,
    selected: bool,
    height: f32,
    tip: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(id_salt);
    let font = egui::FontId::proportional(11.5);
    let fg = if selected {
        Color32::from_rgb(138, 232, 198)
    } else {
        Color32::from_rgb(206, 220, 234)
    };
    let galley = label.map(|t| ui.fonts(|f| f.layout_no_wrap(t.to_owned(), font, fg)));
    let icon_sz = 13.0;
    let chev_sz = 9.0;
    let width = if let Some(g) = &galley {
        8.0 + icon_sz + 4.0 + g.size().x + 3.0 + chev_sz + 7.0
    } else {
        height
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width.ceil(), height), Sense::click());
    let is_open = ui.memory(|m| m.is_popup_open(id));
    if ui.is_rect_visible(rect) {
        let active = selected || is_open;
        let bg = if active {
            Color32::from_rgb(26, 56, 49)
        } else if resp.hovered() {
            Color32::from_rgb(28, 39, 51)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if active {
            Stroke::new(1.0_f32, Color32::from_rgb(66, 152, 124))
        } else if resp.hovered() {
            Stroke::new(1.0_f32, Color32::from_rgb(46, 62, 78))
        } else {
            Stroke::NONE
        };
        ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        if stroke != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
        }
        let icon_fg = if active {
            Color32::from_rgb(138, 232, 198)
        } else if resp.hovered() {
            Color32::from_rgb(242, 247, 252)
        } else {
            Color32::from_rgb(174, 192, 210)
        };
        if let Some(g) = galley {
            let icon_rect = Rect::from_center_size(
                Pos2::new(rect.left() + 8.0 + icon_sz * 0.5, rect.center().y),
                Vec2::splat(icon_sz),
            );
            draw_icon(ui.painter(), icon_rect, icon, icon_fg);
            ui.painter().galley(
                Pos2::new(icon_rect.right() + 4.0, rect.center().y - g.size().y * 0.5),
                g,
                icon_fg,
            );
            let chev_rect = Rect::from_center_size(
                Pos2::new(rect.right() - 7.0 - chev_sz * 0.5, rect.center().y + 0.5),
                Vec2::splat(chev_sz),
            );
            draw_icon(ui.painter(), chev_rect, Icon::ChevronDown, Color32::from_rgb(143, 163, 181));
        } else {
            draw_icon(ui.painter(), rect.shrink(height * 0.24), icon, icon_fg);
        }
    }
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let resp = resp.on_hover_text(tip);
    egui::popup::popup_below_widget(
        ui,
        id,
        &resp,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(180.0);
            add_contents(ui);
        },
    );
}

/// Compact text + crisp vector chevron dropdown trigger (avoids font-dependent `▾` glyphs).
#[allow(clippy::too_many_arguments)]
pub fn dropdown_menu_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    label: &str,
    fg: Color32,
    fill: Color32,
    stroke: Stroke,
    height: f32,
    popup_min_w: f32,
    tip: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(id_salt);
    let font = egui::FontId::proportional(11.5);
    let galley = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font, fg));
    let pad_l = 8.0;
    let pad_r = 6.0;
    let gap = 3.5;
    let chev_sz = 9.0;
    let width = (pad_l + galley.size().x + gap + chev_sz + pad_r).ceil();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let is_open = ui.memory(|m| m.is_popup_open(id));
    if ui.is_rect_visible(rect) {
        let bg = if is_open {
            Color32::from_rgb(26, 56, 49)
        } else if resp.hovered() {
            if fill == Color32::TRANSPARENT {
                Color32::from_rgb(33, 45, 58)
            } else {
                Color32::from_rgb(
                    fill.r().saturating_add(10),
                    fill.g().saturating_add(10),
                    fill.b().saturating_add(10),
                )
            }
        } else {
            fill
        };
        let border = if is_open {
            Stroke::new(1.0_f32, Color32::from_rgb(66, 152, 124))
        } else {
            stroke
        };
        ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        if border != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(6), border, StrokeKind::Inside);
        }
        let text_col = if is_open {
            Color32::from_rgb(138, 232, 198)
        } else {
            fg
        };
        ui.painter().galley(
            Pos2::new(rect.left() + pad_l, rect.center().y - galley.size().y * 0.5),
            galley,
            text_col,
        );
        let chev_rect = Rect::from_center_size(
            Pos2::new(rect.right() - pad_r - chev_sz * 0.5, rect.center().y + 0.5),
            Vec2::splat(chev_sz),
        );
        draw_icon(
            ui.painter(),
            chev_rect,
            Icon::ChevronDown,
            if is_open {
                Color32::from_rgb(138, 232, 198)
            } else {
                Color32::from_rgb(143, 163, 181)
            },
        );
    }
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let resp = resp.on_hover_text(tip);
    egui::popup::popup_below_widget(
        ui,
        id,
        &resp,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(popup_min_w);
            add_contents(ui);
        },
    );
}

pub fn close_popup(ui: &mut Ui) {
    ui.close_menu();
    ui.memory_mut(|m| m.close_popup());
}

pub fn menu_row_button(ui: &mut Ui, icon: Icon, label: &str, color: Option<Color32>) -> bool {
    let text = if let Some(c) = color {
        RichText::new(label).color(c)
    } else {
        RichText::new(label)
    };
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
        draw_icon(
            ui.painter(),
            ir,
            icon,
            color.unwrap_or(Color32::from_rgb(174, 192, 210)),
        );
        clicked = ui.button(text).clicked();
    });
    clicked
}
