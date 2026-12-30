//! Visual language for Legion Lite: near-black Legion Space surfaces, thin
//! technical outlines, chamfered panels and a restrained electric-blue accent.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, InnerResponse, Margin, Mesh, Painter,
    Pos2, Rect, Shadow, Stroke, TextStyle, Ui, Vec2,
};
use std::sync::Arc;

// Surfaces ---------------------------------------------------------------
// Opaque, low-chroma charcoal layers. No bright gradients: the Legion Space
// look comes from thin borders and one accent colour, not from glow everywhere.
pub const BG: Color32 = Color32::from_rgb(5, 8, 12);
pub const BG_2: Color32 = Color32::from_rgb(9, 13, 18);
pub const SIDEBAR: Color32 = Color32::from_rgb(7, 10, 14);
pub const CARD: Color32 = Color32::from_rgb(14, 19, 25);
pub const CARD_2: Color32 = Color32::from_rgb(18, 25, 33);
pub const CARD_HOVER: Color32 = Color32::from_rgb(23, 33, 44);
pub const BORDER: Color32 = Color32::from_rgb(34, 45, 58);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(23, 32, 42);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(53, 69, 86);
pub const TRACK: Color32 = Color32::from_rgb(25, 36, 48);

// Text -------------------------------------------------------------------
pub const TEXT: Color32 = Color32::from_rgb(241, 246, 251);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(194, 205, 216);
pub const MUTED: Color32 = Color32::from_rgb(137, 151, 166);
pub const FAINT: Color32 = Color32::from_rgb(84, 99, 114);

// Accents ----------------------------------------------------------------
/// Primary Legion blue, used for selection, links and live values.
pub const ACCENT: Color32 = Color32::from_rgb(47, 155, 255);
pub const ACCENT_2: Color32 = Color32::from_rgb(57, 199, 242);
pub const ACCENT_BRIGHT: Color32 = Color32::from_rgb(98, 186, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(15, 42, 70);
pub const RED: Color32 = Color32::from_rgb(255, 96, 111);
pub const ORANGE: Color32 = Color32::from_rgb(255, 174, 92);
pub const YELLOW: Color32 = Color32::from_rgb(244, 208, 110);
pub const GREEN: Color32 = Color32::from_rgb(62, 221, 156);

pub const RADIUS: u8 = 6;

pub fn rad(n: u8) -> CornerRadius {
    CornerRadius::same(n)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lighten(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::WHITE, t)
}

/// Temperature colour used by gauges and charts.
pub fn temp_color(celsius: f32) -> Color32 {
    if celsius >= 90.0 {
        RED
    } else if celsius >= 80.0 {
        ORANGE
    } else if celsius >= 65.0 {
        YELLOW
    } else {
        GREEN
    }
}

pub fn pretty_mode(raw: &str) -> String {
    legion_core::stats::mode_label(raw)
}

/// Accent for the active power mode. Legion Space keeps its electric blue in
/// every mode, so the UI does too.
pub fn mode_color(_mode: Option<&str>) -> Color32 {
    ACCENT
}

// Fonts ------------------------------------------------------------------

pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals(visuals());
    ctx.style_mut(|style| {
        style.animation_time = 0.12;
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size = Vec2::new(28.0, 28.0);
        style.spacing.slider_width = 200.0;
        style.spacing.indent = 16.0;
        style.visuals.selection.bg_fill = alpha(ACCENT, 70);
        style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        style.text_styles = [
            (TextStyle::Heading, FontId::new(24.0, FontFamily::Name("bold".into()))),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
        ]
        .into();
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut loaded = false;
    for (name, paths) in [
        (
            "noto",
            &[
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            ][..],
        ),
        (
            "noto-semibold",
            &[
                "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
                "/usr/share/fonts/noto/NotoSans-Medium.ttf",
                "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            ][..],
        ),
        (
            "noto-bold",
            &[
                "/usr/share/fonts/noto/NotoSans-Bold.ttf",
                "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            ][..],
        ),
    ] {
        if let Some(bytes) = paths.iter().find_map(|p| std::fs::read(p).ok()) {
            fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            loaded = true;
        }
    }
    if loaded {
        let prop = fonts.families.entry(FontFamily::Proportional).or_default();
        if fonts.font_data.contains_key("noto") {
            prop.insert(0, "noto".to_owned());
        }
        let mut semibold = Vec::new();
        let mut bold = Vec::new();
        if fonts.font_data.contains_key("noto-semibold") {
            semibold.push("noto-semibold".to_owned());
        }
        if fonts.font_data.contains_key("noto") {
            semibold.push("noto".to_owned());
            bold.push("noto".to_owned());
        }
        if fonts.font_data.contains_key("noto-bold") {
            bold.insert(0, "noto-bold".to_owned());
        }
        semibold.extend(prop.iter().cloned());
        bold.extend(prop.iter().cloned());
        if !semibold.is_empty() {
            fonts.families.insert(FontFamily::Name("semibold".into()), semibold);
        }
        if !bold.is_empty() {
            fonts.families.insert(FontFamily::Name("bold".into()), bold);
        }
    }
    // Always provide the named families, even on systems without Noto, so
    // `FontFamily::Name("bold")` never falls through to a missing family.
    let prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts
        .families
        .entry(FontFamily::Name("semibold".into()))
        .or_insert_with(|| prop.clone());
    fonts.families.entry(FontFamily::Name("bold".into())).or_insert(prop);
    ctx.set_fonts(fonts);
}

fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = BG_2;
    v.faint_bg_color = CARD;
    v.code_bg_color = BG_2;
    v.selection.bg_fill = alpha(ACCENT, 70);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT_BRIGHT;
    v.warn_fg_color = ORANGE;
    v.error_fg_color = RED;
    v.window_corner_radius = rad(6);
    v.window_shadow = Shadow {
        offset: [0, 12],
        blur: 36,
        spread: 0,
        color: Color32::from_black_alpha(180),
    };
    v.popup_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    v.menu_corner_radius = rad(4);
    v.slider_trailing_fill = true;
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SOFT);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_SOFT);
    v.widgets.noninteractive.corner_radius = rad(3);
    v.widgets.inactive.bg_fill = CARD_2;
    v.widgets.inactive.weak_bg_fill = CARD_2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = rad(3);
    v.widgets.hovered.bg_fill = CARD_HOVER;
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, mix(BORDER, ACCENT, 0.6));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = rad(3);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.corner_radius = rad(3);
    v.widgets.open.bg_fill = CARD_2;
    v.widgets.open.weak_bg_fill = CARD_2;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = rad(3);
    v
}

// Frames -----------------------------------------------------------------

/// Legion Space panel: a thin outline with small raised tabs in the corners,
/// like the "Lighting Profile" box on the Windows dashboard.
pub struct Panel;

pub fn card_frame() -> Panel {
    Panel
}

impl Panel {
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        // Reserve a slot so the outline is painted behind the contents once
        // their size is known.
        let slot = ui.painter().add(egui::Shape::Noop);
        let out = Frame::new().inner_margin(Margin::same(18)).show(ui, add_contents);
        ui.painter().set(slot, panel_shape(out.response.rect));
        out
    }
}

fn panel_shape(rect: Rect) -> egui::Shape {
    let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    let tab = (rect.width() * 0.09).min(96.0);
    let (cut, step) = (8.0_f32, 5.0_f32);
    let points = vec![
        Pos2::new(l + cut, t),
        Pos2::new(l + tab, t),
        Pos2::new(l + tab + step, t + step),
        Pos2::new(r - tab - step, t + step),
        Pos2::new(r - tab, t),
        Pos2::new(r - cut, t),
        Pos2::new(r, t + cut),
        Pos2::new(r, b - cut),
        Pos2::new(r - cut, b),
        Pos2::new(r - tab, b),
        Pos2::new(r - tab - step, b - step),
        Pos2::new(l + tab + step, b - step),
        Pos2::new(l + tab, b),
        Pos2::new(l + cut, b),
        Pos2::new(l, b - cut),
        Pos2::new(l, t + cut),
    ];
    // The outline is not convex, so fill it with rectangles and stroke it on top.
    egui::Shape::Vec(vec![
        egui::Shape::rect_filled(rect.shrink2(Vec2::new(0.0, step)), CornerRadius::ZERO, CARD),
        egui::Shape::rect_filled(
            Rect::from_min_max(Pos2::new(l + cut, t), Pos2::new(l + tab, t + step)),
            CornerRadius::ZERO,
            CARD,
        ),
        egui::Shape::rect_filled(
            Rect::from_min_max(Pos2::new(r - tab, t), Pos2::new(r - cut, t + step)),
            CornerRadius::ZERO,
            CARD,
        ),
        egui::Shape::rect_filled(
            Rect::from_min_max(Pos2::new(l + cut, b - step), Pos2::new(l + tab, b)),
            CornerRadius::ZERO,
            CARD,
        ),
        egui::Shape::rect_filled(
            Rect::from_min_max(Pos2::new(r - tab, b - step), Pos2::new(r - cut, b)),
            CornerRadius::ZERO,
            CARD,
        ),
        egui::Shape::closed_line(points, Stroke::new(1.0_f32, BORDER)),
    ])
}

pub fn pill_frame(color: Color32) -> Frame {
    Frame::new()
        .fill(mix(CARD_2, color, 0.10))
        .stroke(Stroke::new(1.0_f32, alpha(color, 80)))
        .corner_radius(rad(4))
        .inner_margin(Margin::symmetric(8, 3))
}

// Painting ---------------------------------------------------------------

/// Flat near-black app background with a barely-there cool wash at the top
/// right. Kept opaque so the glow renderer never washes colours out.
pub fn paint_background(painter: &Painter, rect: Rect) {
    let cols = 3usize;
    let rows = 2usize;
    let mut mesh = Mesh::default();
    for y in 0..rows {
        for x in 0..cols {
            let fx = x as f32 / (cols - 1) as f32;
            let fy = y as f32 / (rows - 1) as f32;
            let pos = Pos2::new(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy);
            let base = mix(BG_2, BG, (fy * 0.7 + fx * 0.15).min(1.0));
            let tint = if x == cols - 1 && y == 0 { 0.03 } else { 0.0 };
            mesh.colored_vertex(pos, mix(base, ACCENT, tint));
        }
    }
    for y in 0..rows - 1 {
        for x in 0..cols - 1 {
            let i = (y * cols + x) as u32;
            mesh.add_triangle(i, i + 1, i + cols as u32);
            mesh.add_triangle(i + 1, i + cols as u32, i + cols as u32 + 1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Smooth radial glow built from a triangle fan. Both colours should be
/// opaque; use `mix(BG, accent, t)` for the inner one.
pub fn radial_glow(painter: &Painter, center: Pos2, radius: f32, inner: Color32, outer: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, inner);
    let steps = 48usize;
    for i in 0..=steps {
        let a = i as f32 / steps as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()), outer);
    }
    for i in 1..=steps as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Arc with a colour gradient along its length and rounded caps.
#[allow(clippy::too_many_arguments)]
pub fn arc_gradient(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    width: f32,
    start_deg: f32,
    sweep_deg: f32,
    from: Color32,
    to: Color32,
) {
    if sweep_deg.abs() < 0.5 {
        return;
    }
    let steps = ((sweep_deg.abs() / 2.5).ceil() as usize).max(2);
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let a0 = (start_deg + sweep_deg * t0).to_radians();
        let a1 = (start_deg + sweep_deg * t1).to_radians();
        let p0 = Pos2::new(center.x + radius * a0.cos(), center.y + radius * a0.sin());
        let p1 = Pos2::new(center.x + radius * a1.cos(), center.y + radius * a1.sin());
        let color = mix(from, to, (t0 + t1) * 0.5);
        painter.line_segment([p0, p1], Stroke::new(width, color));
    }
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + sweep_deg).to_radians();
    painter.circle_filled(
        Pos2::new(center.x + radius * a0.cos(), center.y + radius * a0.sin()),
        width * 0.5,
        from,
    );
    painter.circle_filled(
        Pos2::new(center.x + radius * a1.cos(), center.y + radius * a1.sin()),
        width * 0.5,
        to,
    );
}

/// Hexagonal icon badge, the recurring Legion Space motif.
pub fn hex_badge(painter: &Painter, center: Pos2, radius: f32, fill: Color32, stroke: Color32) {
    let pts: Vec<Pos2> = legion_core::geom::hex_path(center.x, center.y, radius, 1.0)
        .into_iter()
        .map(|(x, y)| Pos2::new(x, y))
        .collect();
    painter.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, stroke)));
}

/// The circular Legion "O" mark, drawn as three broken arcs. Used for the
/// sidebar brand, the hero watermark and the About dialog.
pub fn draw_legion_mark(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let width = (radius * 0.38).max(1.5);
    let r = radius - width * 0.5;
    for (start, sweep) in [(-92.0_f32, 94.0_f32), (28.0, 94.0), (148.0, 94.0)] {
        arc(painter, center, r, width, start, sweep, color);
    }
}

/// Vertical louvred hero texture, tinted toward the Legion blue. Opaque
/// stripe colours keep the look crisp under the OpenGL glow renderer.
pub fn hero_stripes(painter: &Painter, rect: Rect) {
    let p = painter.with_clip_rect(rect);
    p.rect_filled(rect, rad(RADIUS), Color32::from_rgb(5, 9, 16));
    let pitch = 10.0_f32;
    let gap = 4.0_f32;
    let n = (rect.width() / pitch).ceil() as usize + 1;
    let blue = Color32::from_rgb(30, 88, 235);
    for i in 0..n {
        let x = rect.left() + i as f32 * pitch;
        let fx = ((x + 3.0 - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        // Brightest left-of-centre and toward the upper half, fading out on
        // the right edge, matching the blue louvre banner in Legion Space.
        let horizontal = (1.0 - ((fx - 0.38) / 0.48).abs()).clamp(0.0, 1.0);
        let ripple = 0.88 + 0.12 * ((i as f32 * 0.9).sin() * 0.5 + 0.5);
        let intensity = (0.16 + 0.76 * horizontal.powf(1.15)) * ripple;
        let top = mix(Color32::from_rgb(6, 11, 22), blue, intensity);
        let bottom = mix(Color32::from_rgb(4, 7, 12), blue, intensity * 0.42);
        let stripe = Rect::from_min_size(
            Pos2::new(x, rect.top()),
            Vec2::new((pitch - gap).min(rect.right() - x), rect.height()),
        );
        if stripe.width() <= 0.0 {
            continue;
        }
        let mid_y = rect.top() + rect.height() * 0.62;
        let top_rect = Rect::from_min_max(stripe.min, Pos2::new(stripe.right(), mid_y));
        let bot_rect = Rect::from_min_max(Pos2::new(stripe.left(), mid_y), stripe.max);
        p.rect_filled(top_rect, 0.0, top);
        p.rect_filled(bot_rect, 0.0, bottom);
    }
    // Soft dark vignette behind the headline so white type stays readable
    // even on top of the brightest louvres.
    let mut mesh = Mesh::default();
    let cols = 5usize;
    for i in 0..cols {
        let f = i as f32 / (cols - 1) as f32;
        let x = rect.left() + rect.width() * (0.12 + f * 0.76);
        let colour = Color32::from_rgba_unmultiplied(4, 8, 14, if i == 0 || i == cols - 1 { 0 } else { 130 });
        mesh.colored_vertex(Pos2::new(x, rect.top()), colour);
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), colour);
    }
    for i in 0..cols - 1 {
        let k = i as u32 * 2;
        mesh.add_triangle(k, k + 1, k + 2);
        mesh.add_triangle(k + 1, k + 2, k + 3);
    }
    p.add(egui::Shape::mesh(mesh));
    // Fade the bottom edge back into the page background.
    let mut fade = Mesh::default();
    let y0 = rect.bottom() - 30.0;
    for i in 0..5 {
        let f = i as f32 / 4.0;
        let x = rect.left() + rect.width() * f;
        fade.colored_vertex(Pos2::new(x, y0), Color32::from_rgba_unmultiplied(5, 8, 12, 0));
        fade.colored_vertex(Pos2::new(x, rect.bottom()), Color32::from_rgba_unmultiplied(5, 8, 12, 220));
    }
    for i in 0..4 {
        let k = i as u32 * 2;
        fade.add_triangle(k, k + 1, k + 2);
        fade.add_triangle(k + 1, k + 2, k + 3);
    }
    p.add(egui::Shape::mesh(fade));
}

/// Rounded progress arc. Draws the filled part and round caps (small circles
/// at the ends).
pub fn arc(painter: &Painter, center: Pos2, radius: f32, width: f32, start_deg: f32, sweep_deg: f32, color: Color32) {
    if sweep_deg.abs() < 0.5 {
        return;
    }
    let steps = ((sweep_deg.abs() / 3.0).ceil() as usize).max(2);
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = (start_deg + sweep_deg * i as f32 / steps as f32).to_radians();
        pts.push(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
    painter.add(egui::Shape::line(pts.clone(), Stroke::new(width, color)));
    if let (Some(first), Some(last)) = (pts.first(), pts.last()) {
        painter.circle_filled(*first, width / 2.0, color);
        painter.circle_filled(*last, width / 2.0, color);
    }
}

/// Soft glow behind a filled arc.
pub fn arc_glow(painter: &Painter, center: Pos2, radius: f32, width: f32, start_deg: f32, sweep_deg: f32, color: Color32) {
    arc(painter, center, radius, width * 2.0, start_deg, sweep_deg, alpha(color, 18));
}
