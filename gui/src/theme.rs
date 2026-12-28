//! Visual language for Legion Lite: dark charcoal surfaces, restrained accent
//! colours and a small set of reusable painting helpers.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Mesh, Painter, Pos2, Rect, Shadow,
    Stroke, TextStyle, Vec2,
};
use std::sync::Arc;

// Surfaces ---------------------------------------------------------------
// Near-black, cool panels with a thin outline, like Legion Space.
pub const BG: Color32 = Color32::from_rgb(6, 9, 13);
pub const BG_2: Color32 = Color32::from_rgb(10, 16, 22);
pub const SIDEBAR: Color32 = Color32::from_rgb(4, 7, 10);
pub const CARD: Color32 = Color32::from_rgb(12, 18, 24);
pub const CARD_2: Color32 = Color32::from_rgb(16, 25, 34);
pub const CARD_HOVER: Color32 = Color32::from_rgb(21, 35, 48);
pub const BORDER: Color32 = Color32::from_rgb(34, 49, 61);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(22, 34, 43);
pub const TRACK: Color32 = Color32::from_rgb(26, 40, 51);

// Text -------------------------------------------------------------------
pub const TEXT: Color32 = Color32::from_rgb(233, 246, 251);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(179, 199, 211);
pub const MUTED: Color32 = Color32::from_rgb(123, 144, 158);
pub const FAINT: Color32 = Color32::from_rgb(78, 99, 112);

// Accents ----------------------------------------------------------------
pub const ACCENT: Color32 = Color32::from_rgb(46, 230, 197);
pub const ACCENT_2: Color32 = Color32::from_rgb(39, 199, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(11, 58, 56);
pub const RED: Color32 = Color32::from_rgb(255, 93, 108);
pub const ORANGE: Color32 = Color32::from_rgb(255, 171, 94);
pub const YELLOW: Color32 = Color32::from_rgb(255, 209, 102);
pub const GREEN: Color32 = Color32::from_rgb(69, 230, 160);
pub const PURPLE: Color32 = Color32::from_rgb(177, 140, 255);

pub const RADIUS: u8 = 12;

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

/// Temperature color used by gauges and charts.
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

pub fn load_color(pct: f32) -> Color32 {
    if pct >= 90.0 {
        RED
    } else if pct >= 70.0 {
        ORANGE
    } else {
        ACCENT
    }
}

pub fn pretty_mode(raw: &str) -> String {
    legion_core::stats::mode_label(raw)
}

/// Accent color for the active power mode. This drives the main-menu chrome,
/// hero banner and mode chips so the whole UI reflects the current profile.
///
/// - Quiet / low-power            → teal
/// - Balanced                     → cyan
/// - Balanced performance         → yellow
/// - Performance                  → orange
/// - Max power                    → red
/// - Custom                       → purple
pub fn mode_color(mode: Option<&str>) -> Color32 {
    match mode {
        Some("low-power") | Some("quiet") => ACCENT,
        Some("balanced") => ACCENT_2,
        Some("balanced-performance") => YELLOW,
        Some("performance") => ORANGE,
        Some("max-power") => RED,
        Some("custom") => PURPLE,
        _ => ACCENT,
    }
}

/// One-line explanation shown under a power mode name.
pub fn mode_desc(raw: &str) -> &'static str {
    match raw {
        "low-power" => "Longest battery life",
        "quiet" => "Silent, cool running",
        "balanced" => "Everyday balance",
        "balanced-performance" => "Extra headroom",
        "performance" => "High sustained power",
        "max-power" => "Maximum output",
        "custom" => "Your own curves",
        _ => "Platform profile",
    }
}

// Fonts ------------------------------------------------------------------

pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals(visuals());
    ctx.style_mut(|style| {
        style.animation_time = 0.14;
        style.spacing.item_spacing = Vec2::new(10.0, 9.0);
        style.spacing.button_padding = Vec2::new(14.0, 7.0);
        style.spacing.interact_size = Vec2::new(30.0, 30.0);
        style.spacing.slider_width = 180.0;
        style.spacing.indent = 18.0;
        style.visuals.selection.bg_fill = alpha(ACCENT, 55);
        style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        style.text_styles = [
            (TextStyle::Heading, FontId::new(26.0, FontFamily::Name("bold".into()))),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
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
    v.extreme_bg_color = Color32::from_rgb(10, 14, 22);
    v.faint_bg_color = CARD;
    v.code_bg_color = Color32::from_rgb(11, 16, 26);
    v.selection.bg_fill = alpha(ACCENT, 65);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT_2;
    v.warn_fg_color = ORANGE;
    v.error_fg_color = RED;
    v.window_corner_radius = rad(14);
    v.window_shadow = Shadow {
        offset: [0, 12],
        blur: 36,
        spread: 0,
        color: Color32::from_black_alpha(170),
    };
    v.popup_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.menu_corner_radius = rad(10);
    v.slider_trailing_fill = true;
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SOFT);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_SOFT);
    v.widgets.noninteractive.corner_radius = rad(8);
    v.widgets.inactive.bg_fill = CARD_2;
    v.widgets.inactive.weak_bg_fill = CARD_2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = rad(8);
    v.widgets.hovered.bg_fill = CARD_HOVER;
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, mix(BORDER, ACCENT, 0.5));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = rad(8);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.corner_radius = rad(8);
    v.widgets.open.bg_fill = CARD_2;
    v.widgets.open.weak_bg_fill = CARD_2;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = rad(8);
    v
}

// Frames -----------------------------------------------------------------

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
        .corner_radius(rad(RADIUS))
        .inner_margin(Margin::same(18))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 26,
            spread: 0,
            color: Color32::from_black_alpha(80),
        })
}

pub fn pill_frame(color: Color32) -> Frame {
    Frame::new()
        .fill(alpha(color, 24))
        .stroke(Stroke::new(1.0_f32, alpha(color, 90)))
        .corner_radius(rad(255))
        .inner_margin(Margin::symmetric(10, 4))
}

// Painting ---------------------------------------------------------------

/// Ambient app background: a smooth near-black gradient with a cool teal
/// wash in the top-right and a faint blue wash in the bottom-left. Opaque
/// vertex colours avoid the over-bright linear-space alpha blending.
pub fn paint_background(painter: &Painter, rect: Rect) {
    let cols = 3usize;
    let rows = 3usize;
    let mut mesh = Mesh::default();
    for y in 0..rows {
        for x in 0..cols {
            let fx = x as f32 / (cols - 1) as f32;
            let fy = y as f32 / (rows - 1) as f32;
            let pos = Pos2::new(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy);
            let base = mix(BG_2, BG, fy * 0.85);
            let tint = if x == cols - 1 && y == 0 {
                0.09
            } else if x == 0 && y == rows - 1 {
                0.05
            } else if x == cols - 1 && y == rows - 1 {
                0.03
            } else {
                0.0
            };
            mesh.colored_vertex(pos, mix(base, ACCENT_2, tint));
        }
    }
    for y in 0..rows - 1 {
        for x in 0..cols - 1 {
            let i = (y * cols + x) as u32;
            mesh.add_triangle(i, i + 1, i + cols as u32);
            mesh.add_triangle(i + 1, i + cols as u32 + 1, i + cols as u32);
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
    let mut prev = None;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let a0 = (start_deg + sweep_deg * t0).to_radians();
        let a1 = (start_deg + sweep_deg * t1).to_radians();
        let p0 = Pos2::new(center.x + radius * a0.cos(), center.y + radius * a0.sin());
        let p1 = Pos2::new(center.x + radius * a1.cos(), center.y + radius * a1.sin());
        let color = mix(from, to, (t0 + t1) * 0.5);
        painter.line_segment([p0, p1], Stroke::new(width, color));
        prev = Some(p1);
    }
    if let Some(end) = prev {
        painter.circle_filled(end, width * 0.5, to);
    }
    let a0 = start_deg.to_radians();
    painter.circle_filled(
        Pos2::new(center.x + radius * a0.cos(), center.y + radius * a0.sin()),
        width * 0.5,
        from,
    );
}

/// Hexagonal icon badge, the recurring Legion Space motif.
pub fn hex_badge(painter: &Painter, center: Pos2, radius: f32, fill: Color32, stroke: Color32) {
    let pts: Vec<Pos2> = legion_core::geom::hex_path(center.x, center.y, radius, 1.0)
        .into_iter()
        .map(|(x, y)| Pos2::new(x, y))
        .collect();
    painter.add(egui::Shape::convex_polygon(pts.clone(), fill, Stroke::new(1.0_f32, stroke)));
}

/// Vertical louvered background for the hero banner, drawn as thin stripes
/// with soft gaps so it reads as a textured panel rather than a flat fill.
pub fn hero_stripes(painter: &Painter, rect: Rect, color: Color32) {
    let w = 7.0_f32;
    let gap = 3.0_f32;
    let n = ((rect.width() + gap) / (w + gap)).ceil() as usize;
    let step = (rect.width() + gap) / n as f32;
    // Opaque, pre-mixed stripes. Translucent fills are blended in linear space
    // by the glow renderer, which made a 5% white overlay look almost grey.
    let strip_color = mix(BG_2, color, 0.12);
    let mut x = rect.left();
    for _ in 0..n {
        let strip = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(step - gap, rect.height()));
        painter.rect_filled(strip, 2.0, strip_color);
        x += step;
    }
}

/// Rounded progress arc. Draws the background track and the filled part with
/// rounded ends (small circles at the ends).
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
    // Rounded caps.
    if let (Some(first), Some(last)) = (pts.first(), pts.last()) {
        painter.circle_filled(*first, width / 2.0, color);
        painter.circle_filled(*last, width / 2.0, color);
    }
}

/// Soft glow behind a filled arc.
pub fn arc_glow(painter: &Painter, center: Pos2, radius: f32, width: f32, start_deg: f32, sweep_deg: f32, color: Color32) {
    arc(painter, center, radius, width * 2.0, start_deg, sweep_deg, alpha(color, 20));
}
