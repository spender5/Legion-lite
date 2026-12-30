//! Custom-painted widgets used by every page.

use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2,
};
use legion_core::FanCurve;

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
        p.rect_filled(rect.expand(3.0), rad(4), alpha(ACCENT, 22));
    }
    p.rect_filled(rect, rad(4), track);
    p.rect_stroke(
        rect,
        rad(4),
        Stroke::new(1.0_f32, if on && enabled { ACCENT } else { BORDER }),
        StrokeKind::Inside,
    );
    let x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
    p.circle_filled(
        Pos2::new(x, rect.center().y),
        8.0,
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
        ui.add(egui::Label::new(semibold(title, 14.5).color(TEXT)));
        if let Some(r) = right {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                label(ui, r, 10.5, FAINT);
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
    let fill = if enabled { mix(CARD_2, ACCENT, 0.32) } else { CARD_2 };
    let color = if enabled { Color32::WHITE } else { MUTED };
    let _ = icon;
    let button = egui::Button::new(RichText::new(text).font(font_semibold(13.0)).color(color))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, if enabled { ACCENT } else { BORDER }))
        .corner_radius(rad(6))
        .min_size(Vec2::new(104.0, 34.0));
    ui.add_enabled(enabled, button)
}

pub fn ghost_button(ui: &mut Ui, text: &str, icon: Option<Icon>, enabled: bool) -> Response {
    let color = if enabled { TEXT_SOFT } else { FAINT };
    let button = egui::Button::new(RichText::new(text).size(12.5).color(color))
        .fill(CARD_2)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(rad(6))
        .min_size(Vec2::new(88.0, 34.0));
    let _ = icon;
    ui.add_enabled(enabled, button)
}

pub fn icon_button(ui: &mut Ui, i: Icon, size: f32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    if hover {
        ui.painter().rect_filled(rect, rad(6), CARD_2);
        ui.painter()
            .rect_stroke(rect, rad(6), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    }
    draw_icon(ui.painter(), i, rect.center(), size * 0.36, if hover { TEXT } else { MUTED });
    resp.on_hover_text(tooltip)
}

// ------------------------------------------------------------------- cards --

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
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size + 34.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
    let radius = size * 0.5 - 12.0;
    let width = 7.0;
    let p = ui.painter();
    let start = 135.0_f32;
    let sweep = 270.0_f32;
    p.circle_filled(center, radius - width, BG_2);
    p.circle_stroke(center, radius, Stroke::new(1.0_f32, BORDER_SOFT));
    arc(p, center, radius, width * 0.55, start, sweep, TRACK);
    // Subtle radial tick ring around the outside.
    for i in 0..=36 {
        let a = (start + sweep * i as f32 / 36.0).to_radians();
        let r0 = radius + width * 0.7;
        let r1 = radius + width * (if i % 6 == 0 { 1.35 } else { 1.0 });
        p.line_segment(
            [
                Pos2::new(center.x + r0 * a.cos(), center.y + r0 * a.sin()),
                Pos2::new(center.x + r1 * a.cos(), center.y + r1 * a.sin()),
            ],
            Stroke::new(1.0_f32, alpha(BORDER_STRONG, 150)),
        );
    }
    let frac = (pct / 100.0).clamp(0.0, 1.0);
    let filled = sweep * frac;
    if filled > 0.5 {
        arc_glow(p, center, radius, width, start, filled, alpha(color, 40));
        arc_gradient(p, center, radius, width, start, filled, ACCENT_2, color);
        let a = (start + filled).to_radians();
        let marker = Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin());
        p.circle_filled(marker, width * 0.42, Color32::WHITE);
    }
    draw_icon(p, icon_, Pos2::new(center.x, center.y - radius * 0.32), size * 0.075, color);
    p.text(
        Pos2::new(center.x, center.y + size * 0.03),
        Align2::CENTER_CENTER,
        value,
        font_bold(size * 0.20),
        TEXT,
    );
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 17.0),
        Align2::CENTER_CENTER,
        title,
        font_semibold(11.5),
        TEXT_SOFT,
    );
    if !sub.is_empty() {
        p.text(
            Pos2::new(rect.center().x, rect.bottom() - 3.0),
            Align2::CENTER_CENTER,
            sub,
            FontId::proportional(10.0),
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
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 12.0, alpha(color, 20));
        ui.painter()
            .circle_stroke(rect.center(), 12.0, Stroke::new(1.0_f32, alpha(color, 70)));
        draw_icon(ui.painter(), icon_, rect.center(), 6.2, color);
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
                .corner_radius(rad(RADIUS))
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
    let fill = if selected { mix(CARD_2, ACCENT, 0.28) } else { CARD_2 };
    let color = if selected { ACCENT_BRIGHT } else { TEXT_SOFT };
    ui.add(
        egui::Button::new(RichText::new(text).size(11.0).color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, if selected { ACCENT } else { BORDER }))
            .corner_radius(rad(4))
            .min_size(Vec2::new(48.0, 26.0)),
    )
}

// ------------------------------------------------------- Legion Space UI --

/// Centered page heading with the small teal caret from Legion Space.
pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.add(egui::Label::new(RichText::new(title).font(font_bold(20.0)).color(TEXT)).wrap_mode(egui::TextWrapMode::Truncate));
    if !subtitle.is_empty() {
        label(ui, subtitle, 11.0, MUTED);
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 8.0), Sense::hover());
    let line = egui::Rect::from_min_size(rect.left_top() + Vec2::new(0.0, 4.0), Vec2::new(44.0, 3.0));
    ui.painter().rect_filled(line, rad(1), ACCENT);
}

/// Small circled question mark with a hover tooltip.
pub fn help_dot(ui: &mut Ui, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let p = ui.painter();
    p.circle_stroke(rect.center(), 6.5, Stroke::new(1.0_f32, FAINT));
    p.text(rect.center(), Align2::CENTER_CENTER, "?", font_semibold(8.5), MUTED);
    resp.on_hover_text(tooltip)
}

/// Outline points of a pointy-top hexagon, not repeating the first vertex.
pub fn hex_marker_points(center: Pos2, r: f32) -> Vec<Pos2> {
    let mut pts: Vec<Pos2> = legion_core::geom::hex_path(center.x, center.y, r, 1.0)
        .into_iter()
        .map(|(x, y)| Pos2::new(x, y))
        .collect();
    if pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 0.01 {
        pts.pop();
    }
    pts
}

/// Slider with a hexagon handle, used for LED brightness controls.
pub fn hex_slider(ui: &mut Ui, value: &mut u32, max: u32, color: Color32) -> (Response, bool) {
    let width = ui.available_width().max(80.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click_and_drag());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let max = max.max(1);
    let pad = 11.0_f32;
    let x0 = rect.left() + pad;
    let x1 = (rect.right() - pad).max(x0 + 1.0);
    let before = *value;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            *value = (frac * max as f32).round() as u32;
        }
    }
    *value = (*value).min(max);
    let frac = (*value as f32 / max as f32).clamp(0.0, 1.0);
    let cy = rect.center().y;
    let p = ui.painter();
    let track = Rect::from_min_max(Pos2::new(x0, cy - 2.0), Pos2::new(x1, cy + 2.0));
    p.rect_filled(track, rad(2), TRACK);
    if frac > 0.0 {
        let fill = Rect::from_min_max(track.min, Pos2::new(x0 + (x1 - x0) * frac, track.bottom()));
        p.rect_filled(fill, rad(2), color);
    }
    for i in 0..=10 {
        let x = x0 + (x1 - x0) * i as f32 / 10.0;
        p.line_segment(
            [Pos2::new(x, cy + 7.0), Pos2::new(x, cy + 10.0)],
            Stroke::new(1.0_f32, BORDER),
        );
    }
    let hx = x0 + (x1 - x0) * frac;
    let hc = Pos2::new(hx, cy);
    let active = resp.dragged() || resp.hovered();
    p.add(Shape::convex_polygon(
        hex_marker_points(hc, 8.5),
        if active { color } else { CARD },
        Stroke::new(1.5_f32, lighten(color, 0.25)),
    ));
    (resp, *value != before)
}

/// Data for the large circular CPU / GPU dashboard gauges.
pub struct Dial<'a> {
    pub pct: f32,
    pub label: &'a str,
    pub value: &'a str,
    pub sub: &'a str,
    pub temp: Option<f32>,
    pub fan_rpm: Option<f32>,
    pub color: Color32,
}

/// Large Legion Space-style dial: tick ring, 270 degree progress arc, centre
/// readout and a small fan RPM caption underneath.
pub fn dial_gauge(ui: &mut Ui, size: f32, d: &Dial) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size + 26.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
    let r = size * 0.5 - 22.0;
    // Starts at the bottom and runs clockwise around the whole ring.
    let start = 90.0_f32;
    let sweep = 360.0_f32;
    let p = ui.painter();

    // Thin outer accent sweep on the upper-left, as on the Legion dashboard.
    arc(p, center, r + 17.0, 2.5, 180.0, 52.0, alpha(d.color, 190));

    // Track and progress arc.
    p.circle_filled(center, r - 8.0, mix(BG_2, CARD, 0.35));
    arc(p, center, r, 16.0, start, 360.0, TRACK);
    let frac = (d.pct / 100.0).clamp(0.0, 1.0);
    let filled = sweep * frac;
    if filled > 0.5 {
        arc_glow(p, center, r, 16.0, start, filled, alpha(d.color, 46));
        arc_gradient(p, center, r, 16.0, start, filled, ACCENT_2, d.color);
        let a = (start + filled).to_radians();
        let marker = Pos2::new(center.x + r * a.cos(), center.y + r * a.sin());
        p.line_segment(
            [
                Pos2::new(center.x + (r - 10.0) * a.cos(), center.y + (r - 10.0) * a.sin()),
                Pos2::new(center.x + (r + 14.0) * a.cos(), center.y + (r + 14.0) * a.sin()),
            ],
            Stroke::new(2.0_f32, Color32::WHITE),
        );
        p.circle_filled(marker, 2.0, Color32::WHITE);
    }

    // Inner ring and micro ticks.
    let inner = r * 0.76;
    p.circle_filled(center, inner, BG_2);
    p.circle_stroke(center, inner, Stroke::new(1.0_f32, alpha(d.color, 90)));
    for i in 0..36 {
        let a = (i as f32 * 10.0).to_radians();
        let col = alpha(d.color, 70);
        p.line_segment(
            [
                Pos2::new(center.x + (inner - 3.0) * a.cos(), center.y + (inner - 3.0) * a.sin()),
                Pos2::new(center.x + inner * a.cos(), center.y + inner * a.sin()),
            ],
            Stroke::new(1.0_f32, col),
        );
    }

    // Temperature readout near the upper left of the ring.
    if let Some(t) = d.temp {
        paint_text_truncated(
            p,
            Pos2::new(center.x - r - 18.0, center.y - r * 0.82),
            Align2::CENTER_CENTER,
            &format!("{t:.0}\u{b0}C"),
            font_semibold(10.5),
            ACCENT_2,
            size * 0.3,
        );
    }

    p.text(
        Pos2::new(center.x, center.y - size * 0.105),
        Align2::CENTER_CENTER,
        d.label,
        font_semibold((size * 0.088).clamp(10.0, 13.0)),
        d.color,
    );
    paint_text_truncated(
        p,
        Pos2::new(center.x, center.y + size * 0.005),
        Align2::CENTER_CENTER,
        d.value,
        font_bold((size * 0.20).clamp(20.0, 32.0)),
        TEXT,
        inner * 1.6,
    );
    if !d.sub.is_empty() {
        paint_text_truncated(
            p,
            Pos2::new(center.x, center.y + size * 0.115),
            Align2::CENTER_CENTER,
            d.sub,
            FontId::proportional((size * 0.072).clamp(9.0, 11.5)),
            MUTED,
            inner * 1.5,
        );
    }

    // Fan caption under the dial.
    let py = rect.bottom() - 9.0;
    let fan_text = d
        .fan_rpm
        .map(|rpm| format!("{rpm:.0} RPM"))
        .unwrap_or_else(|| "fan --".into());
    let tw = p.layout_no_wrap(fan_text.clone(), FontId::proportional(10.0), MUTED).size().x;
    let total = 18.0 + 4.0 + tw;
    let x = center.x - total * 0.5;
    p.circle_stroke(Pos2::new(x + 8.0, py), 8.0, Stroke::new(1.0_f32, BORDER));
    draw_icon(p, Icon::Fan, Pos2::new(x + 8.0, py), 3.8, MUTED);
    paint_text_truncated(
        p,
        Pos2::new(x + 22.0, py),
        Align2::LEFT_CENTER,
        &fan_text,
        FontId::proportional(10.0),
        MUTED,
        90.0,
    );
    resp
}

/// Data for the small hexagon gauges on the home page.
pub struct MiniDial<'a> {
    pub pct: f32,
    pub label: &'a str,
    pub line1: &'a str,
    pub line2: &'a str,
}

fn hex_points(center: Pos2, r: f32, frac: f32) -> Vec<Pos2> {
    legion_core::geom::hex_path(center.x, center.y, r, frac)
        .into_iter()
        .map(|(x, y)| Pos2::new(x, y))
        .collect()
}

/// Small hexagon gauge with its readings to the right, as in the "Frequently
/// Used" row of the Legion Space home page.
pub fn mini_hex(ui: &mut Ui, width: f32, d: &MiniDial) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 84.0), Sense::hover());
    let p = ui.painter();
    let r = 34.0_f32;
    let center = Pos2::new(rect.left() + r + 6.0, rect.center().y);
    p.add(Shape::line(hex_points(center, r, 1.0), Stroke::new(6.0_f32, TRACK)));
    let frac = (d.pct / 100.0).clamp(0.0, 1.0);
    if frac > 0.004 {
        let pts = hex_points(center, r, frac);
        p.add(Shape::line(pts.clone(), Stroke::new(11.0_f32, alpha(ACCENT, 40))));
        p.add(Shape::line(pts, Stroke::new(6.0_f32, ACCENT)));
    }
    p.text(center, Align2::CENTER_CENTER, percent(d.pct), font_bold(15.0), TEXT);

    let x = center.x + r + 14.0;
    let w = (rect.right() - x).max(20.0);
    for (dy, text, font, color) in [
        (-18.0_f32, d.label, font_semibold(14.0), TEXT),
        (2.0, d.line1, FontId::proportional(11.0), MUTED),
        (19.0, d.line2, FontId::proportional(11.0), MUTED),
    ] {
        paint_text_truncated(p, Pos2::new(x, center.y + dy), Align2::LEFT_CENTER, text, font, color, w);
    }
}

/// Colour wheel button that opens the lighting page.
pub fn lighting_theme_button(ui: &mut Ui, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 52.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let fill = if resp.hovered() { CARD_HOVER } else { CARD_2 };
    p.rect_filled(rect, rad(RADIUS), fill);
    p.rect_stroke(rect, rad(RADIUS), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let c = Pos2::new(rect.left() + 28.0, rect.center().y);
    for i in 0..36 {
        let hue = egui::ecolor::Hsva::new(i as f32 / 36.0, 0.9, 1.0, 1.0);
        arc(p, c, 12.0, 7.0, i as f32 * 10.0, 11.0, Color32::from(hue));
    }
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 52.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Lighting Theme Options",
        font_semibold(12.5),
        TEXT,
        rect.width() - 58.0,
    );
    resp
}

/// Chamfered four-way power mode selector (Quiet / Balance / Performance /
/// Custom), like the selector on the Legion dashboard.
pub fn segmented_select(ui: &mut Ui, width: f32, options: &[(String, String)], selected: Option<&str>) -> Option<String> {
    if options.is_empty() {
        return None;
    }
    let n = options.len();
    let gap = 4.0;
    let seg_w = ((width - gap * (n as f32 - 1.0)).max(120.0)) / n as f32;
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, (raw, label_text)) in options.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(seg_w, 44.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let active = selected == Some(raw.as_str());
            let hover = resp.hovered();
            let cut = if n > 1 { 14.0_f32 } else { 0.0 };
            let cy = rect.center().y;
            let pts = if n == 1 {
                vec![
                    Pos2::new(rect.left(), cy),
                    Pos2::new(rect.left() + cut, rect.top()),
                    Pos2::new(rect.right() - cut, rect.top()),
                    Pos2::new(rect.right(), cy),
                    Pos2::new(rect.right() - cut, rect.bottom()),
                    Pos2::new(rect.left() + cut, rect.bottom()),
                ]
            } else if i == 0 {
                vec![
                    Pos2::new(rect.left(), cy),
                    Pos2::new(rect.left() + cut, rect.top()),
                    Pos2::new(rect.right(), rect.top()),
                    Pos2::new(rect.right(), rect.bottom()),
                    Pos2::new(rect.left() + cut, rect.bottom()),
                ]
            } else if i + 1 == n {
                vec![
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.right() - cut, rect.top()),
                    Pos2::new(rect.right(), cy),
                    Pos2::new(rect.right() - cut, rect.bottom()),
                    Pos2::new(rect.left(), rect.bottom()),
                ]
            } else {
                vec![
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.right(), rect.top()),
                    Pos2::new(rect.right(), rect.bottom()),
                    Pos2::new(rect.left(), rect.bottom()),
                ]
            };
            let pts_outline = if i + 1 == n { Some(rect.right() - 30.0) } else { None };
            let fill = if active {
                mix(CARD, ACCENT, 0.24)
            } else if hover {
                CARD_2
            } else {
                CARD
            };
            let stroke = if active {
                Stroke::new(1.2_f32, ACCENT)
            } else if hover {
                Stroke::new(1.0_f32, mix(BORDER, ACCENT, 0.45))
            } else {
                Stroke::new(1.0_f32, BORDER_SOFT)
            };
            let p = ui.painter();
            p.add(Shape::convex_polygon(pts, fill, stroke));
            if active {
                let inner = rect.shrink2(Vec2::new(10.0, 3.0));
                let line = Rect::from_min_max(
                    Pos2::new(inner.left() + 6.0, inner.bottom() - 1.0),
                    Pos2::new(inner.right() - 6.0, inner.bottom()),
                );
                p.rect_filled(line, rad(1), alpha(ACCENT, 110));
            }
            paint_text_truncated(
                p,
                rect.center(),
                Align2::CENTER_CENTER,
                label_text,
                if active {
                    font_semibold(13.5)
                } else {
                    FontId::proportional(13.5)
                },
                if active {
                    ACCENT_BRIGHT
                } else if hover {
                    TEXT
                } else {
                    TEXT_SOFT
                },
                seg_w - 22.0,
            );
            if let Some(x) = pts_outline.filter(|_| raw == "custom" && seg_w >= 130.0) {
                draw_icon(
                    p,
                    Icon::Sliders,
                    Pos2::new(x, rect.center().y),
                    6.5,
                    if active { ACCENT_BRIGHT } else { TEXT_SOFT },
                );
            }
            if resp.clicked() && !active {
                picked = Some(raw.clone());
            }
        }
    });
    picked
}

/// Two-part selector such as Smart / Full speed. Returns `Some(true)` for the
/// right half and `Some(false)` for the left half when clicked.
pub fn two_segment(
    ui: &mut Ui,
    width: f32,
    left: &str,
    right: &str,
    right_active: bool,
    accent: Color32,
    enabled: bool,
) -> Option<bool> {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let p = ui.painter();
    p.rect_filled(rect, rad(6), BG_2);
    p.rect_stroke(rect, rad(6), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let mid = rect.center().x;
    let left_rect = Rect::from_min_max(rect.min, Pos2::new(mid, rect.bottom())).shrink(2.0);
    let right_rect = Rect::from_min_max(Pos2::new(mid, rect.top()), rect.max).shrink(2.0);
    let hover_pos = resp.hover_pos();
    let hover_left = hover_pos.map(|pos| pos.x < mid).unwrap_or(false);
    let hover_right = hover_pos.map(|pos| pos.x >= mid).unwrap_or(false);
    for (is_right, half, active, hovered, text) in [
        (false, left_rect, !right_active, hover_left, left),
        (true, right_rect, right_active, hover_right, right),
    ] {
        if active {
            p.rect_filled(half, rad(4), mix(CARD_2, TEXT, 0.08));
            p.rect_stroke(half, rad(4), Stroke::new(1.0_f32, BORDER_SOFT), StrokeKind::Inside);
            let uw = (half.width() * 0.32).clamp(32.0, 96.0);
            let under = Rect::from_min_size(Pos2::new(half.center().x - uw * 0.5, half.bottom() - 3.0), Vec2::new(uw, 3.0));
            p.rect_filled(under, rad(1), accent);
        } else if hovered && enabled {
            p.rect_filled(half, rad(4), alpha(TEXT, 6));
        }
        let color = if active {
            TEXT
        } else if !enabled {
            FAINT
        } else if hovered {
            TEXT
        } else {
            TEXT_SOFT
        };
        paint_text_truncated(
            p,
            if is_right {
                Pos2::new(half.center().x, half.center().y + 1.0)
            } else {
                half.center()
            },
            Align2::CENTER_CENTER,
            text,
            if active {
                font_semibold(13.0)
            } else {
                FontId::proportional(13.0)
            },
            color,
            half.width() - 16.0,
        );
    }
    p.line_segment(
        [Pos2::new(mid, rect.top() + 6.0), Pos2::new(mid, rect.bottom() - 6.0)],
        Stroke::new(1.0_f32, BORDER_SOFT),
    );
    if resp.clicked() && enabled {
        if let Some(pos) = resp.interact_pointer_pos() {
            return Some(pos.x >= mid);
        }
    }
    None
}

/// Read-only preview of the real firmware fan curves, styled like the graph
/// in Legion Space. Clicking is left to the caller's "Edit" button.
pub fn curve_preview(ui: &mut Ui, curves: &[FanCurve], cpu_temp: Option<f32>, height: f32) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, rad(RADIUS), BG_2);
    p.rect_stroke(rect, rad(RADIUS), Stroke::new(1.0_f32, BORDER_SOFT), StrokeKind::Inside);
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 44.0, rect.top() + 12.0),
        Pos2::new(rect.right() - 14.0, rect.bottom() - 24.0),
    );
    let x_of = |temp: f32| plot.left() + ((temp - 30.0) / 70.0).clamp(0.0, 1.0) * plot.width();
    let y_of = |pwm: f32| plot.bottom() - (pwm / 255.0).clamp(0.0, 1.0) * plot.height();
    for k in 0..=4 {
        let y = plot.bottom() - plot.height() * k as f32 / 4.0;
        p.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0_f32, alpha(BORDER, 120)),
        );
        p.text(
            Pos2::new(plot.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            format!("{}%", k * 25),
            FontId::proportional(9.5),
            FAINT,
        );
    }
    for t in (30..=100).step_by(10) {
        let x = x_of(t as f32);
        p.line_segment(
            [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
            Stroke::new(1.0_f32, alpha(BORDER, 80)),
        );
        p.text(
            Pos2::new(x, plot.bottom() + 6.0),
            Align2::CENTER_TOP,
            format!("{t}\u{b0}"),
            FontId::proportional(9.5),
            FAINT,
        );
    }
    p.text(
        Pos2::new(plot.right(), plot.bottom() + 17.0),
        Align2::RIGHT_TOP,
        "\u{b0}C",
        FontId::proportional(9.5),
        FAINT,
    );
    if let Some(t) = cpu_temp {
        if (30.0..=100.0).contains(&t) {
            let x = x_of(t);
            p.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(1.2_f32, alpha(ORANGE, 170)),
            );
            p.text(
                Pos2::new(x + 4.0, plot.top() + 1.0),
                Align2::LEFT_TOP,
                format!("CPU {t:.0}\u{b0}C"),
                FontId::proportional(9.5),
                ORANGE,
            );
        }
    }
    for (fi, curve) in curves.iter().enumerate() {
        let color = match fi {
            0 => ACCENT,
            1 => ACCENT_2,
            _ => ACCENT,
        };
        let mut pts: Vec<(f32, f32)> = curve
            .points
            .iter()
            .filter_map(|pt| Some((pt.temp? as f32, pt.pwm? as f32)))
            .collect();
        pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if pts.len() < 2 {
            continue;
        }
        let screen: Vec<Pos2> = pts.iter().map(|(t, pwm)| Pos2::new(x_of(*t), y_of(*pwm))).collect();
        let mut mesh = egui::Mesh::default();
        let top = mix(BG_2, color, 0.16);
        let bot = mix(BG_2, color, 0.01);
        let base = mesh.vertices.len() as u32;
        for pt in &screen {
            mesh.colored_vertex(*pt, top);
        }
        let base_b = mesh.vertices.len() as u32;
        for pt in &screen {
            mesh.colored_vertex(Pos2::new(pt.x, plot.bottom()), bot);
        }
        for i in 0..screen.len() - 1 {
            let i = i as u32;
            mesh.add_triangle(base + i, base + i + 1, base_b + i);
            mesh.add_triangle(base + i + 1, base_b + i + 1, base_b + i);
        }
        p.add(Shape::mesh(mesh));
        p.add(Shape::line(screen.clone(), Stroke::new(2.0_f32, color)));
        for sp in &screen {
            p.add(Shape::convex_polygon(
                hex_marker_points(*sp, 6.5),
                mix(BG_2, color, 0.45),
                Stroke::new(1.2_f32, color),
            ));
        }
    }
    resp
}

/// Large clickable card with a hex icon badge, like the Quick Access row in
/// Legion Space.
pub fn feature_card(ui: &mut Ui, width: f32, icon_: Icon, title: &str, sub: &str, accent: Color32) -> Response {
    let height = 110.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    let base = if hover { CARD_HOVER } else { CARD };
    p.rect_filled(rect, rad(RADIUS), mix(base, accent, if hover { 0.11 } else { 0.06 }));
    p.rect_stroke(
        rect,
        rad(RADIUS),
        Stroke::new(
            if hover { 1.2_f32 } else { 1.0_f32 },
            if hover {
                mix(BORDER, accent, 0.65)
            } else {
                mix(BORDER, accent, 0.18)
            },
        ),
        StrokeKind::Inside,
    );
    // Soft glow under the hex badge.
    radial_glow(
        p,
        Pos2::new(rect.center().x, rect.top()),
        46.0,
        alpha(accent, if hover { 22 } else { 12 }),
        alpha(accent, 0),
    );
    // Hex badge straddling the top edge.
    let c = Pos2::new(rect.center().x, rect.top());
    p.add(Shape::convex_polygon(
        hex_marker_points(c, 20.0),
        BG,
        Stroke::new(1.2_f32, mix(BORDER_STRONG, accent, if hover { 0.7 } else { 0.35 })),
    ));
    draw_icon(p, icon_, c, 8.5, if hover { lighten(accent, 0.2) } else { accent });
    paint_text_truncated(
        p,
        Pos2::new(rect.center().x, rect.top() + 54.0),
        Align2::CENTER_CENTER,
        title,
        font_semibold(14.5),
        TEXT,
        rect.width() - 20.0,
    );
    paint_text_truncated(
        p,
        Pos2::new(rect.center().x, rect.top() + 76.0),
        Align2::CENTER_CENTER,
        sub,
        FontId::proportional(10.8),
        MUTED,
        rect.width() - 22.0,
    );
    resp
}
