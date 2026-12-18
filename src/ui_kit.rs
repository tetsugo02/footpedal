//! 見た目の部品: 配色、キーキャップ、セグメント切り替え、ペダルの絵、カード。

use egui::{
    Color32, CornerRadius, FontId, Margin, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, WidgetType, epaint::Shadow, pos2, vec2,
};

/// 画面全体の配色。ライト / ダークで切り替える。
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub header: Color32,
    pub card: Color32,
    pub card_stroke: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub track: Color32,
    pub track_hover: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub err: Color32,
    pub err_soft: Color32,
    pub key_fill: Color32,
    pub key_edge: Color32,
    pub key_stroke: Color32,
    pub pedal: Color32,
    pub pedal_ridge: Color32,
    pub pedal_base: Color32,
    pub shadow: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const LIGHT: Palette = Palette {
    bg: rgb(0xF3, 0xF4, 0xF7),
    header: rgb(0xFF, 0xFF, 0xFF),
    card: rgb(0xFF, 0xFF, 0xFF),
    card_stroke: rgb(0xE2, 0xE5, 0xEB),
    text: rgb(0x1F, 0x24, 0x30),
    weak: rgb(0x6B, 0x72, 0x80),
    accent: rgb(0x2F, 0x6F, 0xED),
    accent_soft: rgb(0xE7, 0xEF, 0xFE),
    track: rgb(0xEC, 0xEE, 0xF2),
    track_hover: rgb(0xE1, 0xE4, 0xEA),
    ok: rgb(0x1E, 0x9E, 0x5A),
    warn: rgb(0xD9, 0x77, 0x06),
    warn_soft: rgb(0xFE, 0xF3, 0xE2),
    err: rgb(0xDC, 0x3E, 0x3E),
    err_soft: rgb(0xFD, 0xEB, 0xEB),
    key_fill: rgb(0xFF, 0xFF, 0xFF),
    key_edge: rgb(0xC6, 0xCB, 0xD5),
    key_stroke: rgb(0xD3, 0xD7, 0xDF),
    pedal: rgb(0x3A, 0x3F, 0x4B),
    pedal_ridge: rgb(0x57, 0x5D, 0x6B),
    pedal_base: rgb(0x24, 0x27, 0x2F),
    shadow: Color32::from_black_alpha(18),
};

pub const DARK: Palette = Palette {
    bg: rgb(0x15, 0x17, 0x1C),
    header: rgb(0x1C, 0x1F, 0x25),
    card: rgb(0x20, 0x23, 0x2A),
    card_stroke: rgb(0x2F, 0x33, 0x3D),
    text: rgb(0xE7, 0xE9, 0xED),
    weak: rgb(0x9A, 0xA1, 0xAD),
    accent: rgb(0x5B, 0x8C, 0xFF),
    accent_soft: rgb(0x22, 0x30, 0x4E),
    track: rgb(0x2A, 0x2E, 0x36),
    track_hover: rgb(0x34, 0x39, 0x44),
    ok: rgb(0x3C, 0xC2, 0x7B),
    warn: rgb(0xF0, 0x9A, 0x37),
    warn_soft: rgb(0x3A, 0x2C, 0x18),
    err: rgb(0xF0, 0x6A, 0x6A),
    err_soft: rgb(0x3D, 0x1F, 0x22),
    key_fill: rgb(0x2D, 0x31, 0x3A),
    key_edge: rgb(0x12, 0x14, 0x18),
    key_stroke: rgb(0x3B, 0x40, 0x4B),
    pedal: rgb(0x4A, 0x50, 0x5E),
    pedal_ridge: rgb(0x60, 0x67, 0x78),
    pedal_base: rgb(0x0D, 0x0E, 0x11),
    shadow: Color32::from_black_alpha(70),
};

pub fn palette(ui: &Ui) -> Palette {
    if ui.visuals().dark_mode { DARK } else { LIGHT }
}

/// egui 全体のスタイルを設定する。
pub fn apply_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        let p = if s.visuals.dark_mode { DARK } else { LIGHT };
        use egui::FontFamily::{Monospace, Proportional};
        s.text_styles = [
            (TextStyle::Heading, FontId::new(22.0, Proportional)),
            (TextStyle::Body, FontId::new(14.0, Proportional)),
            (TextStyle::Button, FontId::new(14.0, Proportional)),
            (TextStyle::Small, FontId::new(11.5, Proportional)),
            (TextStyle::Monospace, FontId::new(12.5, Monospace)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.combo_height = 360.0;

        let v = &mut s.visuals;
        v.panel_fill = p.bg;
        v.window_fill = p.card;
        v.window_stroke = Stroke::new(1.0_f32, p.card_stroke);
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(10);
        v.extreme_bg_color = p.card;
        v.faint_bg_color = p.track;
        v.override_text_color = None;
        v.hyperlink_color = p.accent;
        v.selection.bg_fill = p.accent;
        v.selection.stroke = Stroke::new(1.5_f32, p.accent);
        v.text_edit_bg_color = Some(p.card);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_stroke);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        v.widgets.inactive.weak_bg_fill = p.track;
        v.widgets.inactive.bg_fill = p.track;
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        v.widgets.hovered.weak_bg_fill = p.track_hover;
        v.widgets.hovered.bg_fill = p.track_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.card_stroke);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        v.widgets.active.weak_bg_fill = p.track_hover;
        v.widgets.active.bg_fill = p.track_hover;
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
        v.widgets.open.weak_bg_fill = p.track_hover;
        v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: p.shadow };
        v.window_shadow = Shadow { offset: [0, 8], blur: 28, spread: 0, color: p.shadow };
    });
}

/// `max_w` に収まるよう、必要なら字を小さくして 1 行に組む (最小 9.5pt)。
pub fn fit_galley(ui: &Ui, text: &str, size: f32, max_w: f32, color: Color32) -> std::sync::Arc<egui::Galley> {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(size), color);
    if galley.size().x <= max_w || max_w <= 0.0 {
        return galley;
    }
    let smaller = (size * max_w / galley.size().x).max(9.5);
    ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(smaller), color)
}

/// 見出し用の太字フォント。
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(crate::fonts::BOLD.into()))
}

fn button_impl(ui: &mut Ui, text: &str, enabled: bool, primary: bool) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let p = palette(ui);
        let color = match (enabled, primary) {
            (false, _) => p.weak.gamma_multiply(0.7),
            (true, true) => Color32::WHITE,
            (true, false) => p.text,
        };
        let font = if primary { bold(14.0) } else { FontId::proportional(13.5) };
        let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
        let h = if primary { 34.0 } else { 30.0 };
        let size = vec2(galley.size().x + if primary { 32.0 } else { 24.0 }, h);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let hovered = enabled && resp.hovered();
        let fill = match (enabled, primary) {
            (false, _) => p.track,
            (true, true) if resp.is_pointer_button_down_on() => lerp_color(p.accent, Color32::BLACK, 0.2),
            (true, true) if hovered => lerp_color(p.accent, Color32::BLACK, 0.1),
            (true, true) => p.accent,
            (true, false) if hovered => p.track_hover,
            (true, false) => p.track,
        };
        ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
        resp
    })
    .inner
}

/// 白い文字の主ボタン。
pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    button_impl(ui, text, enabled, true)
}

/// 控えめなボタン。
pub fn ghost_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    button_impl(ui, text, enabled, false)
}

/// 丸い状態表示 (● 接続中 など)。
pub fn status_pill(ui: &mut Ui, color: Color32, text: &str) -> Response {
    let p = palette(ui);
    let font = FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, p.text);
    let size = vec2(galley.size().x + 34.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let bg = color.gamma_multiply(0.14);
    ui.painter().rect_filled(rect, CornerRadius::same(14), bg);
    ui.painter().circle_filled(pos2(rect.left() + 15.0, rect.center().y), 4.5, color);
    ui.painter().galley(
        pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        p.text,
    );
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    resp
}

/// 小さなバッジ (変更あり など)。
pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(11.5), fg);
    let size = galley.size() + vec2(16.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    resp
}

/// 小見出し。
pub fn section(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(egui::RichText::new(text).size(11.5).strong().color(palette(ui).weak));
}

#[derive(Clone, Copy, PartialEq)]
pub enum KeySize {
    Small,
    Large,
}

fn paint_keycap(ui: &Ui, rect: Rect, galley: std::sync::Arc<egui::Galley>, pressed: bool, on: bool) {
    let p = palette(ui);
    let r = CornerRadius::same(7);
    let depth = if pressed { 1.0 } else { 3.0 };
    let painter = ui.painter();
    painter.rect_filled(rect, r, if on { p.accent.gamma_multiply(0.75) } else { p.key_edge });
    let top = Rect::from_min_max(rect.min + vec2(0.0, 3.0 - depth), rect.max - vec2(0.0, depth));
    let fill = if on { p.accent } else { p.key_fill };
    let stroke = if on { Stroke::NONE } else { Stroke::new(1.0_f32, p.key_stroke) };
    painter.rect(top, r, fill, stroke, StrokeKind::Inside);
    let color = if on { Color32::WHITE } else { p.text };
    painter.galley(top.center() - galley.size() / 2.0, galley, color);
}

fn keycap_galley(ui: &Ui, text: &str, size: KeySize) -> (std::sync::Arc<egui::Galley>, Vec2) {
    let (font, pad, min_w) = match size {
        KeySize::Small => (FontId::proportional(13.0), vec2(8.0, 4.0), 26.0),
        KeySize::Large => (FontId::proportional(21.0), vec2(13.0, 8.0), 46.0),
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, palette(ui).text);
    let s = vec2((galley.size().x + pad.x * 2.0).max(min_w), galley.size().y + pad.y * 2.0 + 3.0);
    (galley, s)
}

/// キーキャップ (表示のみ)。
pub fn keycap(ui: &mut Ui, text: &str, size: KeySize) -> Response {
    let (galley, s) = keycap_galley(ui, text, size);
    let (rect, resp) = ui.allocate_exact_size(s, Sense::hover());
    paint_keycap(ui, rect, galley, false, false);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    resp
}

/// キーキャップを横に並べて中央に置く (例: ⌘ + C)。`note` は右に小さく添える。
/// 幅が足りなければ小さいキーキャップで描く (高さは `size` のまま)。
pub fn keycap_row(ui: &mut Ui, caps: &[String], size: KeySize, note: Option<&str>) {
    let p = palette(ui);
    let gap = 6.0;
    let measure = |size| {
        let measured: Vec<_> = caps.iter().map(|c| keycap_galley(ui, c, size)).collect();
        let note_galley = note.map(|n| ui.painter().layout_no_wrap(n.to_owned(), FontId::proportional(12.0), p.weak));
        let mut total: f32 =
            measured.iter().map(|(_, s)| s.x).sum::<f32>() + gap * (caps.len().saturating_sub(1)) as f32;
        if let Some(g) = &note_galley {
            total += gap + g.size().x;
        }
        (measured, note_galley, total)
    };
    let (mut measured, mut note_galley, mut total) = measure(size);
    let h = measured.iter().map(|(_, s)| s.y).fold(0.0, f32::max);
    if total > ui.available_width() && size == KeySize::Large {
        (measured, note_galley, total) = measure(KeySize::Small);
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    // それでも入らなければ左寄せにする (右にはみ出した分はカードの余白に収まる)
    let total = total.min(rect.width());
    let mut x = rect.center().x - total / 2.0;
    for (galley, s) in measured {
        let r = Rect::from_min_size(pos2(x, rect.top() + (h - s.y) / 2.0), s);
        paint_keycap(ui, r, galley, false, false);
        x += s.x + gap;
    }
    if let Some(g) = note_galley {
        ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, p.weak);
    }
    let label = caps.join(" + ");
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &label));
}

/// 押し込み式のキーキャップ (チェックボックス代わり)。
pub fn keycap_toggle(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    let (galley, s) = keycap_galley(ui, text, KeySize::Small);
    let (rect, mut resp) = ui.allocate_exact_size(s + vec2(6.0, 4.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let pressed = *on || resp.is_pointer_button_down_on();
    let rect = if resp.hovered() && !*on { rect.translate(vec2(0.0, -0.5)) } else { rect };
    paint_keycap(ui, rect, galley, pressed, *on);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let checked = *on;
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, checked, text));
    resp
}

/// セグメント切り替え (iOS / macOS 風)。選ばれていれば true を返す。
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let p = palette(ui);
    let h = 30.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), p.track);
    let n = options.len().max(1) as f32;
    let seg_w = (rect.width() - 4.0) / n;
    let mut changed = false;
    for (i, (v, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(
            rect.min + vec2(2.0 + seg_w * i as f32, 2.0),
            vec2(seg_w, h - 4.0),
        );
        let id = ui.id().with(("seg", label, i));
        let resp = ui.interact(r, id, Sense::click());
        let selected = *value == *v;
        if selected {
            ui.painter().add(Shadow { offset: [0, 1], blur: 4, spread: 0, color: p.shadow }.as_shape(r, CornerRadius::same(7)));
            ui.painter().rect(r, CornerRadius::same(7), p.card, Stroke::new(1.0_f32, p.card_stroke), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(7), p.track_hover);
        }
        let color = if selected { p.text } else { p.weak };
        // 狭いウィンドウでも隣の区画にはみ出さないよう、入らなければ字を小さくする
        let galley = fit_galley(ui, label, 13.0, r.width() - 8.0, color);
        ui.painter_at(r).galley(r.center() - galley.size() / 2.0, galley, color);
        if resp.hovered() && !selected {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && !selected {
            *value = *v;
            changed = true;
        }
        resp.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, *label));
    }
    changed
}

/// カード (角丸・影付き)。`highlight` を渡すと枠をその色にする。
pub fn card<R>(ui: &mut Ui, highlight: Option<Color32>, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = palette(ui);
    let stroke = match highlight {
        Some(c) => Stroke::new(1.5_f32, c),
        None => Stroke::new(1.0_f32, p.card_stroke),
    };
    egui::Frame::new()
        .fill(p.card)
        .stroke(stroke)
        .corner_radius(14)
        .inner_margin(Margin::same(16))
        .shadow(Shadow { offset: [0, 2], blur: 10, spread: 0, color: p.shadow })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// ペダルの絵。`glow` (0..1) が正のときは光らせる (踏まれたとき)。
pub fn pedal(ui: &mut Ui, size: Vec2, glow: f32) -> Response {
    let p = palette(ui);
    let (w, h) = (size.x, size.y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect.expand(8.0));
    let cx = rect.center().x;
    let bottom_w = w - 24.0;
    let top_w = bottom_w * 0.76;
    let top = rect.top() + 6.0;
    let bot = rect.bottom() - 13.0;
    let _ = h;

    // 台座
    let base = Rect::from_center_size(pos2(cx, rect.bottom() - 7.0), vec2(bottom_w + 22.0, 11.0));
    painter.rect_filled(base, CornerRadius::same(6), p.pedal_base);

    // ペダル面 (手前が広い台形)
    let pts = |inset: f32| -> Vec<Pos2> {
        vec![
            pos2(cx - top_w / 2.0 + inset, top + inset),
            pos2(cx + top_w / 2.0 - inset, top + inset),
            pos2(cx + bottom_w / 2.0 - inset, bot - inset),
            pos2(cx - bottom_w / 2.0 + inset, bot - inset),
        ]
    };
    if glow > 0.0 {
        let halo = vec![
            pos2(cx - top_w / 2.0 - 6.0, top - 6.0),
            pos2(cx + top_w / 2.0 + 6.0, top - 6.0),
            pos2(cx + bottom_w / 2.0 + 6.0, bot + 6.0),
            pos2(cx - bottom_w / 2.0 - 6.0, bot + 6.0),
        ];
        painter.add(Shape::convex_polygon(halo, p.accent.gamma_multiply(0.35 * glow), Stroke::NONE));
    }
    let face = if glow > 0.0 { lerp_color(p.pedal, p.accent, glow) } else { p.pedal };
    painter.add(Shape::convex_polygon(pts(0.0), face, Stroke::new(1.0_f32, p.pedal_base)));

    // 滑り止めの溝
    let ridge = if glow > 0.0 { lerp_color(p.pedal_ridge, Color32::WHITE, glow * 0.5) } else { p.pedal_ridge };
    let n = ((bot - top) / 11.0).floor().max(2.0) as usize;
    for i in 0..n {
        let t = (i as f32 + 1.0) / (n as f32 + 1.0);
        let y = top + (bot - top) * t;
        let half = (top_w + (bottom_w - top_w) * t) / 2.0 - 9.0;
        painter.line_segment([pos2(cx - half, y), pos2(cx + half, y)], Stroke::new(2.0_f32, ridge));
    }
    resp
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
