//! Custom-painted widgets used by every page.

use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2,
};

// ------------------------------------------------------------------- fonts --

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn semibold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(font_semibold(size))
}

pub fn label(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) {
    // Truncate instead of Extend: Extend ignores the available width and lets
    // text spill over neighbouring widgets, which looks like overlapping text
    // in narrow columns and sidebars.
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap_mode(egui::TextWrapMode::Truncate));
}

/// Paragraph label that wraps inside its column instead of ellipsizing.
pub fn label_wrapped(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap_mode(egui::TextWrapMode::Wrap));
}

/// Painted text that never spills past `max_width`.
///
/// `Painter::text` lays out without wrapping and happily paints over
/// neighbouring cards. This helper shortens the string with an ellipsis
/// instead, which keeps hand-painted cards and chips crisp at any window size.
pub fn paint_text_truncated(
    p: &egui::Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Rect {
    let mut shown = text.to_string();
    let mut galley = p.layout_no_wrap(shown.clone(), font.clone(), color);
    if galley.size().x > max_width && max_width > 0.0 {
        let ellipsis = p.layout_no_wrap("\u{2026}".to_string(), font.clone(), color);
        let limit = (max_width - ellipsis.size().x).max(0.0);
        let mut chars: Vec<char> = text.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            shown = chars.iter().collect();
            galley = p.layout_no_wrap(shown.clone(), font.clone(), color);
            if galley.size().x <= limit {
                break;
            }
        }
        shown.push('\u{2026}');
        galley = p.layout_no_wrap(shown, font, color);
    }
    let rect = anchor.anchor_size(pos, galley.size());
    p.galley(rect.min, galley, color);
    rect
}

// ------------------------------------------------------------------- icons --

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)] // A small icon set; not every glyph is used by every page.
pub enum Icon {
    Home,
    Gauge,
    Fan,
    Battery,
    Keyboard,
    Settings,
    Cpu,
    Gpu,
    Memory,
    Temp,
    Power,
    Bolt,
    Shield,
    Info,
    Refresh,
    Chevron,
    Check,
    Warning,
    Light,
    Display,
    Clock,
    Plug,
    Moon,
    Snowflake,
    Rocket,
    Sliders,
    Copy,
    Close,
    Plus,
    Minus,
    Dot,
    Search,
    Lock,
    Wrench,
    Thermometer,
    Waves,
    ArrowUp,
    ArrowDown,
    Sparkle,
}

fn pt(c: Pos2, s: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(c.x + x * s, c.y + y * s)
}

fn line(p: &egui::Painter, c: Pos2, s: f32, points: &[(f32, f32)], stroke: Stroke) {
    p.add(Shape::line(points.iter().map(|(x, y)| pt(c, s, *x, *y)).collect(), stroke));
}

fn closed(p: &egui::Painter, c: Pos2, s: f32, points: &[(f32, f32)], stroke: Stroke) {
    p.add(Shape::closed_line(
        points.iter().map(|(x, y)| pt(c, s, *x, *y)).collect(),
        stroke,
    ));
}

pub fn draw_icon(p: &egui::Painter, icon: Icon, c: Pos2, size: f32, color: Color32) {
    let s = size.max(2.0);
    let st = Stroke::new((s * 0.13).clamp(1.2, 2.2), color);
    match icon {
        Icon::Home => {
            line(p, c, s, &[(-0.95, 0.05), (0.0, -0.9), (0.95, 0.05)], st);
            line(p, c, s, &[(-0.68, -0.05), (-0.68, 0.85), (0.68, 0.85), (0.68, -0.05)], st);
            line(
                p,
                c,
                s,
                &[(-0.22, 0.85), (-0.22, 0.35), (0.22, 0.35), (0.22, 0.85)],
                Stroke::new(st.width * 0.8, color),
            );
        }
        Icon::Gauge => {
            let r = s * 0.82;
            let mut pts = Vec::new();
            for i in 0..=24 {
                let a = (150.0 + 240.0 * i as f32 / 24.0).to_radians();
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            p.add(Shape::line(pts, st));
            line(p, c, s, &[(0.0, 0.0), (0.55, -0.5)], st);
            p.circle_filled(c, s * 0.12, color);
        }
        Icon::Fan => {
            p.circle_stroke(c, s * 0.88, st);
            for k in 0..4 {
                let a = (45.0 + 90.0 * k as f32).to_radians();
                let start = pt(c, s, 0.12 * a.cos(), 0.12 * a.sin());
                let mid = pt(c, s, 0.48 * (a + 0.35).cos(), 0.48 * (a + 0.35).sin());
                let end = pt(c, s, 0.78 * a.cos(), 0.78 * a.sin());
                p.add(Shape::line(vec![start, mid, end], Stroke::new(st.width * 0.9, color)));
            }
            p.circle_filled(c, s * 0.15, color);
        }
        Icon::Battery => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.55, s * 0.95));
            p.rect_stroke(r, rad(4), st, StrokeKind::Middle);
            p.line_segment(
                [
                    Pos2::new(r.right() + s * 0.12, c.y - s * 0.18),
                    Pos2::new(r.right() + s * 0.12, c.y + s * 0.18),
                ],
                st,
            );
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(r.left() + s * 0.18, r.top() + s * 0.18),
                    Pos2::new(r.left() + s * 0.95, r.bottom() - s * 0.18),
                ),
                rad(2),
                color,
            );
        }
        Icon::Keyboard => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.75, s * 1.05));
            p.rect_stroke(r, rad(3), st, StrokeKind::Middle);
            for row in 0..2 {
                for col in 0..5 {
                    let x = r.left() + s * 0.22 + col as f32 * s * 0.31;
                    let y = r.top() + s * 0.28 + row as f32 * s * 0.32;
                    p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(s * 0.15)), rad(1), color);
                }
            }
            p.line_segment(
                [
                    Pos2::new(r.left() + s * 0.35, r.bottom() - s * 0.2),
                    Pos2::new(r.right() - s * 0.35, r.bottom() - s * 0.2),
                ],
                st,
            );
        }
        Icon::Settings => {
            p.circle_stroke(c, s * 0.34, st);
            p.circle_stroke(c, s * 0.78, st);
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                p.line_segment(
                    [
                        pt(c, s, 0.78 * a.cos(), 0.78 * a.sin()),
                        pt(c, s, 0.98 * a.cos(), 0.98 * a.sin()),
                    ],
                    Stroke::new(st.width * 1.2, color),
                );
            }
        }
        Icon::Cpu => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.15));
            p.rect_stroke(r, rad(3), st, StrokeKind::Middle);
            p.rect_stroke(r.shrink(s * 0.2), rad(2), st, StrokeKind::Middle);
            for k in 0..3 {
                let o = (k as f32 - 1.0) * s * 0.32;
                p.line_segment([Pos2::new(r.left() - s * 0.2, c.y + o), Pos2::new(r.left(), c.y + o)], st);
                p.line_segment([Pos2::new(r.right(), c.y + o), Pos2::new(r.right() + s * 0.2, c.y + o)], st);
                p.line_segment([Pos2::new(c.x + o, r.top() - s * 0.2), Pos2::new(c.x + o, r.top())], st);
                p.line_segment([Pos2::new(c.x + o, r.bottom()), Pos2::new(c.x + o, r.bottom() + s * 0.2)], st);
            }
        }
        Icon::Gpu => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.7, s * 1.1));
            p.rect_stroke(r, rad(3), st, StrokeKind::Middle);
            p.circle_stroke(c, s * 0.38, st);
            for k in 0..3 {
                let a = (k as f32 * 120.0).to_radians();
                p.line_segment(
                    [c, pt(c, s, 0.34 * a.cos(), 0.34 * a.sin())],
                    Stroke::new(st.width * 0.8, color),
                );
            }
            p.line_segment(
                [
                    Pos2::new(r.left() + s * 0.15, r.bottom() + s * 0.18),
                    Pos2::new(r.left() + s * 0.15, r.bottom()),
                ],
                st,
            );
        }
        Icon::Memory => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.6, s * 1.0));
            p.rect_stroke(r, rad(3), st, StrokeKind::Middle);
            for k in 0..3 {
                let y = r.top() + s * 0.28 + k as f32 * s * 0.22;
                p.line_segment(
                    [Pos2::new(r.left() + s * 0.2, y), Pos2::new(r.right() - s * 0.2, y)],
                    Stroke::new(st.width * 0.8, color),
                );
            }
            for k in 0..4 {
                let x = r.left() + s * 0.25 + k as f32 * s * 0.36;
                p.line_segment([Pos2::new(x, r.bottom()), Pos2::new(x, r.bottom() + s * 0.2)], st);
            }
        }
        Icon::Temp | Icon::Thermometer => {
            let x = c.x;
            let top = c.y - s * 0.9;
            let bottom = c.y + s * 0.55;
            p.line_segment([Pos2::new(x - s * 0.18, bottom), Pos2::new(x - s * 0.18, top)], st);
            p.line_segment([Pos2::new(x + s * 0.18, bottom), Pos2::new(x + s * 0.18, top)], st);
            p.add(Shape::line(
                vec![
                    Pos2::new(x - s * 0.18, top),
                    Pos2::new(x, top - s * 0.25),
                    Pos2::new(x + s * 0.18, top),
                ],
                st,
            ));
            p.circle_filled(Pos2::new(x, bottom), s * 0.34, color);
            p.line_segment(
                [Pos2::new(x, bottom - s * 0.15), Pos2::new(x, bottom - s * 0.9)],
                Stroke::new(st.width * 1.4, color),
            );
        }
        Icon::Power => {
            let r = s * 0.82;
            let mut pts = Vec::new();
            for i in 0..=28 {
                let a = (-60.0 + 300.0 * i as f32 / 28.0).to_radians();
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            p.add(Shape::line(pts, st));
            p.line_segment([Pos2::new(c.x, c.y - s * 1.02), Pos2::new(c.x, c.y - s * 0.18)], st);
        }
        Icon::Bolt => {
            closed(
                p,
                c,
                s,
                &[
                    (0.18, -1.0),
                    (-0.55, 0.08),
                    (-0.02, 0.08),
                    (-0.25, 1.0),
                    (0.58, -0.16),
                    (0.05, -0.16),
                ],
                Stroke::new(st.width * 1.15, color),
            );
        }
        Icon::Shield => {
            closed(
                p,
                c,
                s,
                &[
                    (0.0, -0.95),
                    (0.75, -0.55),
                    (0.62, 0.35),
                    (0.0, 0.95),
                    (-0.62, 0.35),
                    (-0.75, -0.55),
                ],
                st,
            );
            line(p, c, s, &[(-0.28, 0.02), (-0.02, 0.28), (0.38, -0.28)], st);
        }
        Icon::Info => {
            p.circle_stroke(c, s * 0.9, st);
            p.circle_filled(Pos2::new(c.x, c.y - s * 0.45), s * 0.11, color);
            p.line_segment([Pos2::new(c.x, c.y - s * 0.12), Pos2::new(c.x, c.y + s * 0.48)], st);
        }
        Icon::Refresh => {
            // Open circular arrow with a solid arrowhead at the leading end.
            let r = s * 0.80;
            let start = -45.0_f32;
            let sweep = 290.0_f32;
            let steps = 30usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let a = (start + sweep * i as f32 / steps as f32).to_radians();
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            p.add(Shape::line(pts, st));
            let a = (start + sweep).to_radians();
            let tip = Pos2::new(c.x + r * a.cos(), c.y + r * a.sin());
            let tangent = Vec2::new(-a.sin(), a.cos());
            let radial = Vec2::new(a.cos(), a.sin());
            let base = tip - tangent * (s * 0.52);
            let left = base + radial * (s * 0.34);
            let right = base - radial * (s * 0.34);
            p.add(Shape::convex_polygon(vec![tip, left, right], color, Stroke::NONE));
        }
        Icon::Chevron => {
            line(p, c, s, &[(-0.25, -0.55), (0.35, 0.0), (-0.25, 0.55)], st);
        }
        Icon::Check => {
            line(
                p,
                c,
                s,
                &[(-0.62, 0.02), (-0.15, 0.5), (0.65, -0.48)],
                Stroke::new(st.width * 1.3, color),
            );
        }
        Icon::Warning => {
            closed(p, c, s, &[(0.0, -0.9), (0.92, 0.8), (-0.92, 0.8)], st);
            p.line_segment([Pos2::new(c.x, c.y - s * 0.35), Pos2::new(c.x, c.y + s * 0.28)], st);
            p.circle_filled(Pos2::new(c.x, c.y + s * 0.52), s * 0.1, color);
        }
        Icon::Light => {
            p.circle_stroke(Pos2::new(c.x, c.y - s * 0.2), s * 0.52, st);
            p.line_segment(
                [
                    Pos2::new(c.x - s * 0.25, c.y + s * 0.42),
                    Pos2::new(c.x + s * 0.25, c.y + s * 0.42),
                ],
                st,
            );
            p.line_segment(
                [
                    Pos2::new(c.x - s * 0.18, c.y + s * 0.65),
                    Pos2::new(c.x + s * 0.18, c.y + s * 0.65),
                ],
                st,
            );
            for k in 0..4 {
                let a = (k as f32 * 90.0 + 45.0).to_radians();
                p.line_segment(
                    [
                        pt(c, s, 0.82 * a.cos(), 0.82 * a.sin() - 0.2),
                        pt(c, s, 1.05 * a.cos(), 1.05 * a.sin() - 0.2),
                    ],
                    Stroke::new(st.width * 0.8, color),
                );
            }
        }
        Icon::Display => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y - s * 0.15), Vec2::new(s * 1.8, s * 1.15));
            p.rect_stroke(r, rad(3), st, StrokeKind::Middle);
            p.line_segment(
                [
                    Pos2::new(c.x - s * 0.4, c.y + s * 0.82),
                    Pos2::new(c.x + s * 0.4, c.y + s * 0.82),
                ],
                st,
            );
            p.line_segment([Pos2::new(c.x, r.bottom()), Pos2::new(c.x, c.y + s * 0.82)], st);
        }
        Icon::Clock => {
            p.circle_stroke(c, s * 0.88, st);
            line(p, c, s, &[(0.0, 0.0), (0.0, -0.5)], st);
            line(p, c, s, &[(0.0, 0.0), (0.42, 0.18)], st);
        }
        Icon::Plug => {
            line(p, c, s, &[(-0.3, -0.9), (-0.3, -0.3)], st);
            line(p, c, s, &[(0.3, -0.9), (0.3, -0.3)], st);
            p.rect_stroke(
                Rect::from_center_size(Pos2::new(c.x, c.y - s * 0.05), Vec2::new(s * 0.95, s * 0.7)),
                rad(3),
                st,
                StrokeKind::Middle,
            );
            p.line_segment([Pos2::new(c.x, c.y + s * 0.3), Pos2::new(c.x, c.y + s * 0.85)], st);
        }
        Icon::Moon => {
            let mut pts = Vec::new();
            for i in 0..=24 {
                let a = (-90.0 + 260.0 * i as f32 / 24.0).to_radians();
                pts.push(Pos2::new(c.x + s * 0.82 * a.cos(), c.y + s * 0.82 * a.sin()));
            }
            p.add(Shape::line(pts, st));
            p.circle_filled(Pos2::new(c.x + s * 0.35, c.y - s * 0.25), s * 0.55, BG);
        }
        Icon::Snowflake => {
            for k in 0..3 {
                let a = (k as f32 * 60.0).to_radians();
                p.line_segment(
                    [
                        pt(c, s, -0.85 * a.cos(), -0.85 * a.sin()),
                        pt(c, s, 0.85 * a.cos(), 0.85 * a.sin()),
                    ],
                    st,
                );
            }
            p.circle_filled(c, s * 0.12, color);
        }
        Icon::Rocket => {
            closed(
                p,
                c,
                s,
                &[
                    (0.0, -0.95),
                    (0.45, -0.2),
                    (0.45, 0.45),
                    (0.0, 0.7),
                    (-0.45, 0.45),
                    (-0.45, -0.2),
                ],
                st,
            );
            p.circle_stroke(Pos2::new(c.x, c.y - 0.15 * s), s * 0.2, st);
            line(p, c, s, &[(-0.45, 0.45), (-0.75, 0.85)], st);
            line(p, c, s, &[(0.45, 0.45), (0.75, 0.85)], st);
        }
        Icon::Sliders => {
            for (k, y) in [-0.55, 0.0, 0.55].iter().enumerate() {
                p.line_segment(
                    [Pos2::new(c.x - s * 0.85, c.y + y * s), Pos2::new(c.x + s * 0.85, c.y + y * s)],
                    Stroke::new(st.width * 0.8, color),
                );
                let x = if k == 1 { 0.35 } else { -0.25 };
                p.circle_filled(Pos2::new(c.x + x * s, c.y + y * s), s * 0.16, color);
            }
        }
        Icon::Copy => {
            let r1 = Rect::from_center_size(Pos2::new(c.x + s * 0.18, c.y + s * 0.18), Vec2::splat(s * 1.05));
            let r2 = Rect::from_center_size(Pos2::new(c.x - s * 0.18, c.y - s * 0.18), Vec2::splat(s * 1.05));
            p.rect_stroke(r2, rad(2), st, StrokeKind::Middle);
            p.rect_stroke(r1, rad(2), st, StrokeKind::Middle);
        }
        Icon::Close => {
            line(p, c, s, &[(-0.6, -0.6), (0.6, 0.6)], st);
            line(p, c, s, &[(0.6, -0.6), (-0.6, 0.6)], st);
        }
        Icon::Plus => {
            line(p, c, s, &[(-0.7, 0.0), (0.7, 0.0)], st);
            line(p, c, s, &[(0.0, -0.7), (0.0, 0.7)], st);
        }
        Icon::Minus => {
            line(p, c, s, &[(-0.7, 0.0), (0.7, 0.0)], st);
        }
        Icon::Dot => {
            p.circle_filled(c, s * 0.38, color);
        }
        Icon::Search => {
            p.circle_stroke(Pos2::new(c.x - s * 0.12, c.y - s * 0.12), s * 0.55, st);
            line(p, c, s, &[(0.3, 0.3), (0.82, 0.82)], st);
        }
        Icon::Lock => {
            p.rect_stroke(
                Rect::from_center_size(Pos2::new(c.x, c.y + s * 0.2), Vec2::new(s * 1.2, s * 0.9)),
                rad(3),
                st,
                StrokeKind::Middle,
            );
            let mut pts = Vec::new();
            for i in 0..=20 {
                let a = (180.0 + 180.0 * i as f32 / 20.0).to_radians();
                pts.push(Pos2::new(c.x + s * 0.42 * a.cos(), c.y - s * 0.15 + s * 0.42 * a.sin()));
            }
            p.add(Shape::line(pts, st));
        }
        Icon::Wrench => {
            p.circle_stroke(Pos2::new(c.x - s * 0.45, c.y - s * 0.45), s * 0.32, st);
            line(p, c, s, &[(-0.2, -0.2), (0.7, 0.7)], Stroke::new(st.width * 1.2, color));
        }
        Icon::Waves => {
            for k in 0..3 {
                let y = c.y + (k as f32 - 1.0) * s * 0.45;
                let mut pts = Vec::new();
                for i in 0..=16 {
                    let x = -0.9 + 1.8 * i as f32 / 16.0;
                    pts.push(Pos2::new(c.x + x * s, y + (x * std::f32::consts::PI * 2.0).sin() * s * 0.16));
                }
                p.add(Shape::line(pts, Stroke::new(st.width * 0.8, color)));
            }
        }
        Icon::ArrowUp => {
            line(p, c, s, &[(0.0, 0.7), (0.0, -0.7)], st);
            line(p, c, s, &[(-0.5, -0.2), (0.0, -0.7), (0.5, -0.2)], st);
        }
        Icon::ArrowDown => {
            line(p, c, s, &[(0.0, -0.7), (0.0, 0.7)], st);
            line(p, c, s, &[(-0.5, 0.2), (0.0, 0.7), (0.5, 0.2)], st);
        }
        Icon::Sparkle => {
            line(p, c, s, &[(0.0, -0.9), (0.0, 0.9)], st);
            line(p, c, s, &[(-0.9, 0.0), (0.9, 0.0)], st);
            line(p, c, s, &[(-0.55, -0.55), (0.55, 0.55)], Stroke::new(st.width * 0.7, color));
            line(p, c, s, &[(0.55, -0.55), (-0.55, 0.55)], Stroke::new(st.width * 0.7, color));
        }
    }
}

pub fn icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw_icon(ui.painter(), icon, rect.center(), size * 0.42, color);
    resp
}

// ------------------------------------------------------------------ switch --

pub fn switch(ui: &mut Ui, on: bool, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(46.0, 26.0), Sense::click());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let t = ui.ctx().animate_bool_with_time(resp.id, on && enabled, 0.16);
    let p = ui.painter();
    let track = mix(
        if enabled { TRACK } else { BORDER_SOFT },
        if enabled { ACCENT } else { TRACK },
        t,
    );
    if on && enabled {
        p.rect_filled(rect.expand(2.0), rad(255), alpha(ACCENT, 24));
    }
    p.rect_filled(rect, rad(255), track);
    let x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
    p.circle_filled(
        Pos2::new(x, rect.center().y),
        9.0,
        if enabled { Color32::WHITE } else { MUTED },
    );
    resp
}

// ------------------------------------------------------------------- chips --

pub fn chip(ui: &mut Ui, text: impl Into<String>, color: Color32, icon_: Option<Icon>) {
    pill_frame(color).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if let Some(i) = icon_ {
                icon(ui, i, 13.0, color);
            }
            label(ui, text, 11.5, color);
        });
    });
}

pub fn status_dot(ui: &mut Ui, color: Color32, text: impl Into<String>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        label(ui, text, 11.5, MUTED);
    });
}

// ------------------------------------------------------------------ header --

pub fn section_header(ui: &mut Ui, title: &str, right: Option<&str>) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 16.0), Sense::hover());
        ui.painter().rect_filled(rect, rad(2), ACCENT);
        ui.add_space(2.0);
        ui.add(egui::Label::new(semibold(title, 15.0).color(TEXT)));
        if let Some(r) = right {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, r, 11.5, MUTED);
            });
        }
    });
}

pub fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .line_segment([rect.left_center(), rect.right_center()], Stroke::new(1.0_f32, BORDER_SOFT));
}

// ------------------------------------------------------------------ button --

pub fn accent_button(ui: &mut Ui, text: &str, icon: Option<Icon>, enabled: bool) -> Response {
    let fill = if enabled { ACCENT } else { CARD_2 };
    let color = if enabled { Color32::WHITE } else { MUTED };
    let _ = icon;
    let button = egui::Button::new(RichText::new(text).font(font_semibold(13.5)).color(color))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, if enabled { lighten(ACCENT, 0.1) } else { BORDER }))
        .corner_radius(rad(9))
        .min_size(Vec2::new(110.0, 36.0));
    ui.add_enabled(enabled, button)
}

pub fn ghost_button(ui: &mut Ui, text: &str, icon: Option<Icon>, enabled: bool) -> Response {
    let color = if enabled { TEXT } else { MUTED };
    let button = egui::Button::new(RichText::new(text).size(13.5).color(color))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(rad(9))
        .min_size(Vec2::new(90.0, 36.0));
    let _ = icon;
    ui.add_enabled(enabled, button)
}

pub fn icon_button(ui: &mut Ui, i: Icon, size: f32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    if hover {
        ui.painter().rect_filled(rect, rad(9), CARD_HOVER);
    }
    draw_icon(ui.painter(), i, rect.center(), size * 0.38, if hover { TEXT } else { MUTED });
    resp.on_hover_text(tooltip)
}

// ------------------------------------------------------------------- cards --

/// Smooth history line with an opaque vertical gradient fill. Values are
/// normalised against `max`; flat data still renders as a calm baseline.
pub fn sparkline(p: &egui::Painter, rect: Rect, values: &std::collections::VecDeque<f32>, max: f32, color: Color32) {
    if rect.width() < 6.0 || rect.height() < 6.0 || values.len() < 2 {
        return;
    }
    let n = values.len();
    let step = rect.width() / (n - 1) as f32;
    let top = mix(CARD, color, 0.30);
    let bottom = mix(CARD, color, 0.03);
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let f = (v / max.max(0.001)).clamp(0.0, 1.0);
            Pos2::new(rect.left() + i as f32 * step, rect.bottom() - 1.0 - f * (rect.height() - 3.0))
        })
        .collect();

    let mut mesh = egui::Mesh::default();
    for (i, point) in pts.iter().enumerate() {
        mesh.colored_vertex(*point, top);
        mesh.colored_vertex(Pos2::new(point.x, rect.bottom()), bottom);
        if i > 0 {
            let k = i as u32 * 2;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k, k + 1);
        }
    }
    p.add(Shape::mesh(mesh));
    p.add(Shape::line(pts, Stroke::new(1.5_f32, color)));
}

#[allow(clippy::too_many_arguments)]
pub fn quick_card(
    ui: &mut Ui,
    width: f32,
    icon_: Icon,
    title: &str,
    sub: &str,
    metric: &str,
    metric_label: &str,
    enabled: bool,
    accent: Color32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 92.0), Sense::click());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let hover = resp.hovered() && enabled;
    let p = ui.painter();
    p.rect_filled(rect, rad(12), if hover { CARD_HOVER } else { CARD });
    p.rect_stroke(
        rect,
        rad(12),
        Stroke::new(1.0_f32, if hover { mix(BORDER, accent, 0.5) } else { BORDER_SOFT }),
        StrokeKind::Inside,
    );
    if hover {
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)), rad(2), accent);
    }
    let ic = Pos2::new(rect.left() + 32.0, rect.center().y);
    p.circle_filled(
        ic,
        20.0,
        mix(
            if hover { CARD_HOVER } else { CARD },
            if enabled { accent } else { MUTED },
            0.18,
        ),
    );
    p.circle_stroke(
        ic,
        20.0,
        Stroke::new(1.0_f32, mix(CARD, if enabled { accent } else { MUTED }, 0.6)),
    );
    draw_icon(p, icon_, ic, 9.0, if enabled { accent } else { MUTED });
    let metric_w = if width >= 300.0 { 78.0 } else { 0.0 };
    let compact = metric_w == 0.0;
    let text_w = (width - 68.0 - metric_w).max(40.0);
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 62.0, rect.center().y - 11.0),
        Align2::LEFT_CENTER,
        title,
        font_semibold(14.0),
        if enabled { TEXT } else { MUTED },
        text_w,
    );
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 62.0, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(11.0),
        if enabled { MUTED } else { FAINT },
        text_w,
    );
    if !compact {
        paint_text_truncated(
            p,
            Pos2::new(rect.right() - 18.0, rect.center().y - 9.0),
            Align2::RIGHT_CENTER,
            metric,
            font_bold(17.0),
            if enabled { accent } else { MUTED },
            metric_w,
        );
        paint_text_truncated(
            p,
            Pos2::new(rect.right() - 18.0, rect.center().y + 10.0),
            Align2::RIGHT_CENTER,
            metric_label,
            FontId::proportional(8.0),
            FAINT,
            metric_w,
        );
    }
    resp
}

/// Compact single-purpose tile used by the Home quick-controls row.
pub fn control_tile(ui: &mut Ui, width: f32, icon_: Icon, title: &str, sub: &str, meta: &str, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 66.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, rad(RADIUS), if hover { CARD_HOVER } else { CARD });
    p.rect_stroke(
        rect,
        rad(RADIUS),
        Stroke::new(1.0_f32, if hover { mix(BORDER, color, 0.55) } else { BORDER_SOFT }),
        StrokeKind::Inside,
    );
    let ic = Pos2::new(rect.left() + 26.0, rect.center().y);
    p.circle_filled(ic, 15.0, mix(CARD, color, if hover { 0.28 } else { 0.18 }));
    draw_icon(p, icon_, ic, 7.0, color);

    let meta_font = font_semibold(10.5);
    let meta_w = (p.layout_no_wrap(meta.to_string(), meta_font.clone(), color).size().x + 18.0).min(width * 0.4);
    let meta_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 16.0 - meta_w * 0.5, rect.center().y),
        Vec2::new(meta_w, 22.0),
    );
    p.rect_filled(meta_rect, rad(255), mix(CARD, color, 0.14));
    paint_text_truncated(
        p,
        meta_rect.center(),
        Align2::CENTER_CENTER,
        meta,
        meta_font,
        color,
        meta_w - 12.0,
    );

    let text_w = (width - 96.0 - meta_w).max(40.0);
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 50.0, rect.top() + 24.0),
        Align2::LEFT_CENTER,
        title,
        font_semibold(13.0),
        TEXT,
        text_w,
    );
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 50.0, rect.top() + 43.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(10.5),
        MUTED,
        text_w,
    );
    resp
}

/// Selectable power-mode tile with a name, description and coloured state.
pub fn profile_tile(ui: &mut Ui, width: f32, name: &str, desc: &str, selected: bool, accent: Color32, glyph: Icon) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 54.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    let fill = if selected {
        mix(CARD, accent, 0.14)
    } else if hover {
        CARD_HOVER
    } else {
        CARD_2
    };
    p.rect_filled(rect, rad(10), fill);
    let stroke = if selected {
        accent
    } else if hover {
        mix(BORDER, accent, 0.5)
    } else {
        BORDER_SOFT
    };
    p.rect_stroke(rect, rad(10), Stroke::new(1.0_f32, stroke), StrokeKind::Inside);
    if selected {
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() + 1.0, rect.top() + 11.0),
                Vec2::new(2.5, rect.height() - 22.0),
            ),
            rad(2),
            accent,
        );
    }
    // Faint mode glyph anchors the right edge of wide tiles.
    draw_icon(
        p,
        glyph,
        Pos2::new(rect.right() - 38.0, rect.center().y),
        7.0,
        mix(fill, accent, 0.42),
    );
    p.circle_filled(Pos2::new(rect.left() + 19.0, rect.center().y), 4.0, accent);
    let text_x = rect.left() + 31.0;
    let text_w = (rect.width() - 58.0).max(20.0);
    paint_text_truncated(
        p,
        Pos2::new(text_x, rect.top() + 21.0),
        Align2::LEFT_CENTER,
        name,
        font_semibold(12.0),
        if selected { TEXT } else { TEXT_SOFT },
        text_w,
    );
    paint_text_truncated(
        p,
        Pos2::new(text_x, rect.top() + 37.0),
        Align2::LEFT_CENTER,
        desc,
        FontId::proportional(9.5),
        if selected { mix(MUTED, accent, 0.45) } else { MUTED },
        text_w,
    );
    if selected {
        draw_icon(p, Icon::Check, Pos2::new(rect.right() - 15.0, rect.center().y), 5.5, accent);
    }
    resp
}

// ------------------------------------------------------------------ gauges --

#[allow(clippy::too_many_arguments)]
pub fn ring_gauge(
    ui: &mut Ui,
    size: f32,
    pct: f32,
    color: Color32,
    icon_: Icon,
    value: &str,
    title: &str,
    sub: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size + 38.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
    let radius = size * 0.5 - 9.0;
    let width = 8.0;
    let p = ui.painter();
    p.circle_filled(center, radius - width * 0.7, BG_2);
    p.circle_stroke(center, radius, Stroke::new(width, TRACK));
    let frac = (pct / 100.0).clamp(0.0, 1.0);
    let sweep = 360.0 * frac;
    if sweep > 0.5 {
        arc_glow(p, center, radius, width, -90.0, sweep, color);
        arc_gradient(p, center, radius, width, -90.0, sweep, color, lighten(color, 0.3));
    }
    draw_icon(p, icon_, Pos2::new(center.x, center.y - 13.0), size * 0.10, color);
    p.text(
        Pos2::new(center.x, center.y + 13.0),
        Align2::CENTER_CENTER,
        value,
        font_bold(size * 0.19),
        TEXT,
    );
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 18.0),
        Align2::CENTER_CENTER,
        title,
        font_semibold(12.5),
        TEXT,
    );
    if !sub.is_empty() {
        p.text(
            Pos2::new(rect.center().x, rect.bottom() - 4.0),
            Align2::CENTER_CENTER,
            sub,
            FontId::proportional(10.5),
            MUTED,
        );
    }
    resp
}

// ------------------------------------------------------------------- chart --

// -------------------------------------------------------------- segmented --

// ------------------------------------------------------------------ toggles --

pub fn toggle_row(ui: &mut Ui, label_text: &str, desc: &str, on: bool, enabled: bool, dangerous: bool) -> Option<bool> {
    let mut flip = None;
    ui.horizontal(|ui| {
        let icon_ = if dangerous { Icon::Warning } else { Icon::Check };
        let color = if dangerous { ORANGE } else { ACCENT };
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 11.0, alpha(color, 22));
        draw_icon(ui.painter(), icon_, rect.center(), 6.5, color);
        // Reserve room for the switch up front so a long description can never
        // push it out of the row on narrow windows.
        let text_w = (ui.available_width() - 58.0).max(80.0);
        ui.allocate_ui_with_layout(Vec2::new(text_w, 30.0), Layout::top_down(Align::LEFT), |ui| {
            ui.set_width(text_w);
            ui.spacing_mut().item_spacing.y = 1.0;
            label(ui, label_text, 13.0, if enabled { TEXT } else { MUTED });
            if !desc.is_empty() {
                label(ui, desc, 10.5, FAINT);
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if switch(ui, on, enabled).clicked() {
                flip = Some(!on);
            }
        });
    });
    flip
}

// ------------------------------------------------------------------- toast --

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub born: f64,
}

impl Toast {
    pub fn new(text: impl Into<String>, kind: ToastKind, now: f64) -> Self {
        Toast {
            text: text.into(),
            kind,
            born: now,
        }
    }

    pub fn color(&self) -> Color32 {
        match self.kind {
            ToastKind::Info => ACCENT_2,
            ToastKind::Success => GREEN,
            ToastKind::Error => RED,
        }
    }

    pub fn icon(&self) -> Icon {
        match self.kind {
            ToastKind::Info => Icon::Info,
            ToastKind::Success => Icon::Check,
            ToastKind::Error => Icon::Close,
        }
    }
}

pub fn draw_toast(ctx: &egui::Context, toast: &Toast, now: f64) {
    let age = now - toast.born;
    if age > 4.5 {
        return;
    }
    let alpha_f = if age < 0.18 {
        (age / 0.18) as f32
    } else if age > 3.9 {
        ((4.5 - age) / 0.6) as f32
    } else {
        1.0
    };
    let color = toast.color();
    egui::Area::new(egui::Id::new("toast"))
        .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-24.0, -24.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(alpha(CARD_2, (245.0 * alpha_f) as u8))
                .stroke(Stroke::new(1.0_f32, alpha(color, (180.0 * alpha_f) as u8)))
                .corner_radius(rad(12))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha((140.0 * alpha_f) as u8),
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 13.0, alpha(color, 30));
                        draw_icon(ui.painter(), toast.icon(), rect.center(), 7.0, color);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&toast.text)
                                    .size(12.5)
                                    .color(alpha(TEXT, (255.0 * alpha_f) as u8)),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    });
                });
        });
}

// ------------------------------------------------------------------ misc ----

pub fn kv_row(ui: &mut Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        label(ui, key, 12.0, MUTED);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            label(ui, value, 12.0, TEXT_SOFT);
        });
    });
}

pub fn percent(pct: f32) -> String {
    format!("{:.0}%", pct.clamp(0.0, 100.0))
}

pub fn celsius(c: f32) -> String {
    format!("{c:.0}\u{b0}C")
}

// -------------------------------------------------------------------- bars --

/// Slim rounded progress bar that fills the available width.
pub fn bar(ui: &mut Ui, height: f32, frac: f32, color: Color32) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let r = rad((height * 0.5).clamp(1.0, 127.0) as u8);
    let p = ui.painter();
    p.rect_filled(rect, r, TRACK);
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.001 {
        let fill = Rect::from_min_size(rect.min, Vec2::new((rect.width() * frac).max(height * 0.5), rect.height()));
        p.rect_filled(fill, r, color);
    }
    resp
}

/// Small pill-shaped preset button used by the lighting page.
pub fn preset_button(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let fill = if selected { ACCENT_DIM } else { CARD_2 };
    let color = if selected { TEXT } else { MUTED };
    ui.add(
        egui::Button::new(RichText::new(text).size(11.0).color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, if selected { ACCENT } else { BORDER }))
            .corner_radius(rad(7))
            .min_size(Vec2::new(48.0, 26.0)),
    )
}
