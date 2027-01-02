//! Visual language for Legion Lite, modelled on LOQVerse / Legion Space:
//! a pure-black canvas, thin cool-grey outlines, small radii, Space Grotesk
//! numerals and a single mode-reactive accent (quiet blue, balanced white,
//! performance red, max-power orange, custom purple).

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, InnerResponse, Margin, Mesh, Painter,
    Pos2, Rect, Shadow, Stroke, TextStyle, Ui, Vec2,
};
use std::cell::Cell;
use std::sync::Arc;

// Surfaces ---------------------------------------------------------------
// LOQVerse paints the whole window black and uses barely-lifted blue-grey
// cards (#0A0C0F) with #272B32 hairline borders.
pub const BG: Color32 = Color32::from_rgb(0, 0, 0);
pub const BG_2: Color32 = Color32::from_rgb(9, 10, 12);
pub const SIDEBAR: Color32 = Color32::from_rgb(7, 8, 10);
pub const CARD: Color32 = Color32::from_rgb(10, 12, 15);
pub const CARD_2: Color32 = Color32::from_rgb(20, 22, 27);
pub const CARD_HOVER: Color32 = Color32::from_rgb(29, 32, 39);
pub const BORDER: Color32 = Color32::from_rgb(39, 43, 50);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(27, 30, 36);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(66, 71, 81);
pub const TRACK: Color32 = Color32::from_rgb(27, 29, 35);

// Text -------------------------------------------------------------------
pub const TEXT: Color32 = Color32::from_rgb(248, 248, 251);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(214, 216, 224);
pub const MUTED: Color32 = Color32::from_rgb(165, 165, 176);
pub const FAINT: Color32 = Color32::from_rgb(106, 108, 120);

// Accents ----------------------------------------------------------------
/// Default / Quiet-mode blue (#368AFF in LOQVerse).
pub const ACCENT: Color32 = Color32::from_rgb(54, 138, 255);
pub const ACCENT_2: Color32 = Color32::from_rgb(110, 196, 255);
pub const ACCENT_BRIGHT: Color32 = Color32::from_rgb(158, 208, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(15, 33, 58);
pub const RED: Color32 = Color32::from_rgb(255, 72, 80);
pub const ORANGE: Color32 = Color32::from_rgb(255, 170, 84);
pub const YELLOW: Color32 = Color32::from_rgb(240, 201, 110);
pub const GREEN: Color32 = Color32::from_rgb(97, 209, 162);
pub const PURPLE: Color32 = Color32::from_rgb(231, 87, 255);

// Thermal-mode accent colours (LOQVerse Motion palette, extended to the
// five firmware profiles this Lenovo driver exposes).
pub const MODE_QUIET: Color32 = Color32::from_rgb(54, 138, 255);
pub const MODE_BALANCED: Color32 = Color32::from_rgb(235, 238, 246);
pub const MODE_PERFORMANCE: Color32 = Color32::from_rgb(255, 48, 56);
pub const MODE_EXTREME: Color32 = Color32::from_rgb(255, 138, 61);
pub const MODE_CUSTOM: Color32 = PURPLE;

/// LOQVerse cards use a tight 4px radius.
pub const RADIUS: u8 = 4;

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

/// Relative luminance (0..1), used to pick readable text on accent fills.
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// Black or white text depending on which reads better on `fill`.
pub fn contrast_text(fill: Color32) -> Color32 {
    if luminance(fill) > 0.42 {
        Color32::from_rgb(10, 11, 14)
    } else {
        Color32::WHITE
    }
}

pub fn pretty_mode(raw: &str) -> String {
    legion_core::stats::mode_label(raw)
}

/// Accent for a firmware power profile. The whole interface follows the
/// active mode, just like LOQVerse's animated Motion colour.
pub fn mode_color(mode: Option<&str>) -> Color32 {
    let Some(m) = mode else { return ACCENT };
    let m = m.to_ascii_lowercase();
    if m.contains("quiet") || m.contains("low-power") || m.contains("power-saver") || m.contains("silent") {
        MODE_QUIET
    } else if m.contains("max") || m.contains("extreme") {
        MODE_EXTREME
    } else if m.contains("performance") || m.contains("perf") {
        MODE_PERFORMANCE
    } else if m.contains("custom") {
        MODE_CUSTOM
    } else if m.contains("balance") || m.contains("intelligent") {
        MODE_BALANCED
    } else {
        ACCENT
    }
}

// The currently animated interface accent, set once per frame by the app and
// read by the many free-form painter widgets that have no `&App`.
thread_local! {
    static ACCENT_NOW: Cell<Color32> = const { Cell::new(ACCENT) };
}

pub fn set_accent(c: Color32) {
    ACCENT_NOW.with(|a| a.set(c));
}

// User preferences that painter-only widgets (no `&App`) need: temperature
// unit and reduced motion, both set once per frame from Settings.
thread_local! {
    static TEMP_F: Cell<bool> = const { Cell::new(false) };
    static REDUCED: Cell<bool> = const { Cell::new(false) };
    static REDUCE_RENDER: Cell<bool> = const { Cell::new(false) };
}

pub fn set_temp_unit_fahrenheit(on: bool) {
    TEMP_F.with(|c| c.set(on));
}

pub fn temp_is_fahrenheit() -> bool {
    TEMP_F.with(|c| c.get())
}

pub fn set_reduced_motion(on: bool) {
    REDUCED.with(|c| c.set(on));
}

pub fn reduced_motion() -> bool {
    REDUCED.with(|c| c.get())
}

pub fn set_reduce_rendering(on: bool) {
    REDUCE_RENDER.with(|c| c.set(on));
}

/// True when the user enabled the lighter render path: flat background
/// instead of the glow mesh, line-only graphs, instant dial values.
pub fn reduce_rendering() -> bool {
    REDUCE_RENDER.with(|c| c.get())
}

/// Format a Celsius reading in the user's preferred unit.
pub fn fmt_temp(celsius: f32) -> String {
    if temp_is_fahrenheit() {
        format!("{:.0}\u{b0}F", celsius * 1.8 + 32.0)
    } else {
        format!("{celsius:.0}\u{b0}C")
    }
}

/// Active mode accent for this frame (falls back to the quiet blue).
pub fn ac() -> Color32 {
    ACCENT_NOW.with(|a| a.get())
}

// Fonts ------------------------------------------------------------------

const FONT_MANROPE: &[u8] = include_bytes!("../fonts/Manrope_400Regular.ttf");
const FONT_SPACE_GROTESK: &[u8] = include_bytes!("../fonts/SpaceGrotesk_400Regular.ttf");

pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals(visuals());
    ctx.style_mut(|style| {
        style.animation_time = 0.16;
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size = Vec2::new(28.0, 26.0);
        style.spacing.slider_width = 200.0;
        style.spacing.indent = 16.0;
        style.visuals.selection.bg_fill = alpha(ACCENT, 56);
        style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        style.text_styles = [
            (TextStyle::Heading, FontId::new(27.0, FontFamily::Monospace)),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// Apply the mode-reactive parts of the style every frame. Mirrors
/// LOQVerse's `tuning::style`: grey-20 widget fills blended with the accent.
pub fn apply_dynamic_style(ctx: &egui::Context, accent: Color32) {
    ctx.style_mut(|style| {
        let v = &mut style.visuals;
        v.selection.bg_fill = accent.gamma_multiply(0.22);
        v.selection.stroke = Stroke::new(1.0_f32, accent);
        v.hyperlink_color = accent;
        for (state, strength) in [
            (&mut v.widgets.inactive, 0.02_f32),
            (&mut v.widgets.hovered, 0.09),
            (&mut v.widgets.active, 0.16),
            (&mut v.widgets.open, 0.10),
        ] {
            state.corner_radius = rad(4);
            let fill = Color32::from_gray(20).blend(accent.gamma_multiply(strength));
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(28).blend(accent.gamma_multiply(strength)));
            state.fg_stroke.color = TEXT;
        }
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Bundled LOQVerse pairing: Manrope for UI text, Space Grotesk for
    // numerals / headings (egui's Monospace family is repurposed for it).
    fonts
        .font_data
        .insert("manrope".to_owned(), Arc::new(FontData::from_static(FONT_MANROPE)));
    fonts.font_data.insert(
        "space-grotesk".to_owned(),
        Arc::new(FontData::from_static(FONT_SPACE_GROTESK)),
    );

    // System Noto faces keep CJK / unusual glyph coverage and provide the
    // semibold/bold weights the app's information-dense layouts rely on.
    let noto_regular = [
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = noto_regular {
        fonts
            .font_data
            .insert("noto".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    let noto_semibold = [
        "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/noto/NotoSans-Medium.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = noto_semibold {
        fonts
            .font_data
            .insert("noto-semibold".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    let noto_bold = [
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = noto_bold {
        fonts
            .font_data
            .insert("noto-bold".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "manrope".to_owned());
    if fonts.font_data.contains_key("noto") {
        prop.push("noto".to_owned());
    }

    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, "space-grotesk".to_owned());

    // Named weight families. Manrope ships a single static weight here, so
    // semibold/bold fall back to the installed Noto weights when available
    // and to Manrope otherwise (never a missing family).
    let base_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut semibold = Vec::new();
    if fonts.font_data.contains_key("noto-semibold") {
        semibold.push("noto-semibold".to_owned());
    }
    semibold.extend(base_prop.iter().cloned());
    fonts.families.insert(FontFamily::Name("semibold".into()), semibold);

    let mut bold = Vec::new();
    if fonts.font_data.contains_key("noto-bold") {
        bold.push("noto-bold".to_owned());
    }
    bold.extend(base_prop);
    fonts.families.insert(FontFamily::Name("bold".into()), bold);

    ctx.set_fonts(fonts);
}

fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = Color32::from_rgb(12, 14, 18);
    v.extreme_bg_color = BG_2;
    v.faint_bg_color = CARD;
    v.code_bg_color = BG_2;
    v.selection.bg_fill = alpha(ACCENT, 56);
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
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, MUTED);
    v.widgets.noninteractive.corner_radius = rad(4);
    v.widgets.inactive.bg_fill = CARD_2;
    v.widgets.inactive.weak_bg_fill = CARD_2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(28));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = rad(4);
    v.widgets.hovered.bg_fill = CARD_HOVER;
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(46));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = rad(4);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.corner_radius = rad(4);
    v.widgets.open.bg_fill = CARD_2;
    v.widgets.open.weak_bg_fill = CARD_2;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = rad(4);
    v
}

// Frames -----------------------------------------------------------------

/// Standard LOQVerse content card: #0A0C0F fill, #272B32 hairline, 4px.
pub struct Panel;

pub fn card_frame() -> Panel {
    Panel
}

impl Panel {
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::same(15))
            .show(ui, add_contents)
    }
}

pub fn pill_frame(color: Color32) -> Frame {
    Frame::new()
        .fill(mix(CARD_2, color, 0.10))
        .stroke(Stroke::new(1.0_f32, alpha(color, 90)))
        .corner_radius(rad(4))
        .inner_margin(Margin::symmetric(8, 3))
}

// Painting ---------------------------------------------------------------

/// LOQVerse-style ambient mode glow: a dense vertex mesh with an exponential
/// radial falloff, tinted by the active mode accent. Painted over the black
/// canvas behind the instrument cluster and cards. `center_y` is the
/// normalized height of the glow centre (0 = top, 1 = bottom).
pub fn mode_glow(painter: &Painter, bounds: Rect, accent: Color32, center_y: f32) {
    painter.rect_filled(bounds, 0.0, Color32::from_rgb(6, 7, 9));
    if reduce_rendering() {
        return;
    }
    // The 41x25 falloff mesh (with two exp() calls per vertex) is identical
    // for a given size/accent/centre, so cache it and clone per frame
    // instead of recomputing hundreds of exponentials at 60-120 fps.
    type GlowKey = (i32, i32, i32, i32, u32, u32, u32, u32);
    thread_local! {
        static GLOW_CACHE: std::cell::RefCell<Option<(GlowKey, Mesh)>> =
            const { std::cell::RefCell::new(None) };
    }
    let key: GlowKey = (
        bounds.min.x.to_bits() as i32,
        bounds.min.y.to_bits() as i32,
        bounds.width().to_bits() as i32,
        bounds.height().to_bits() as i32,
        u32::from_le_bytes(accent.to_srgba_unmultiplied()),
        center_y.to_bits(),
        0,
        0,
    );
    let mesh = GLOW_CACHE.with(|c| {
        let mut slot = c.borrow_mut();
        let hit = matches!(&*slot, Some((k, _)) if *k == key);
        if !hit {
            *slot = Some((key, build_mode_glow(bounds, accent, center_y)));
        }
        slot.as_ref().unwrap().1.clone()
    });
    painter.add(egui::Shape::mesh(mesh));
}

fn build_mode_glow(bounds: Rect, accent: Color32, center_y: f32) -> Mesh {
    const COLS: u32 = 40;
    const ROWS: u32 = 24;
    let stride = COLS + 1;
    let mut mesh = Mesh::default();
    for row in 0..=ROWS {
        for col in 0..=COLS {
            let x = col as f32 / COLS as f32;
            let y = row as f32 / ROWS as f32;
            let d = (x - 0.5).powi(2) * 7.0 + (y - center_y).powi(2) * 4.0;
            let strength = 0.12 * (-d * 3.0).exp() + 0.045 * (-d).exp();
            mesh.colored_vertex(
                Pos2::new(bounds.min.x + bounds.width() * x, bounds.min.y + bounds.height() * y),
                accent.gamma_multiply(strength),
            );
            if row > 0 && col > 0 {
                let i = row * stride + col;
                mesh.add_triangle(i - stride - 1, i - stride, i);
                mesh.add_triangle(i - stride - 1, i, i - 1);
            }
        }
    }
    mesh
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

/// The circular Legion "O" mark, drawn as three broken arcs.
pub fn draw_legion_mark(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let width = (radius * 0.38).max(1.5);
    let r = radius - width * 0.5;
    for (start, sweep) in [(-92.0_f32, 94.0_f32), (28.0, 94.0), (148.0, 94.0)] {
        arc(painter, center, r, width, start, sweep, color);
    }
}

/// Rounded progress arc with round caps.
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
