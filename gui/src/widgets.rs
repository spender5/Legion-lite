//! Custom-painted widgets used by every page.

use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Mesh, Painter, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2,
};
use legion_core::FanCurve;
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, TAU};

// ------------------------------------------------------------------- fonts --

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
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
    Thermometer,
    Waves,
    ArrowUp,
    ArrowDown,
    Sparkle,
    Dashboard,
    Fullscreen,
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
        Icon::Dashboard => {
            // Three ascending bars, like LOQVerse's Dashboard nav glyph.
            line(p, c, s, &[(-0.62, 0.0), (-0.62, 0.72)], Stroke::new(st.width * 1.6, color));
            line(p, c, s, &[(0.0, 0.0), (0.0, -0.35)], Stroke::new(st.width * 1.6, color));
            line(p, c, s, &[(0.62, 0.0), (0.62, -0.72)], Stroke::new(st.width * 1.6, color));
            line(p, c, s, &[(-0.85, 0.82), (0.85, 0.82)], Stroke::new(st.width * 0.8, color));
        }
        Icon::Fullscreen => {
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                line(
                    p,
                    c,
                    s,
                    &[
                        (sx * 0.85, sy * 0.35),
                        (sx * 0.85, sy * 0.85),
                        (sx * 0.35, sy * 0.85),
                    ],
                    st,
                );
            }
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
    let accent = ac();
    let track = mix(
        if enabled { TRACK } else { BORDER_SOFT },
        if enabled { accent } else { TRACK },
        t,
    );
    if on && enabled {
        p.rect_filled(rect.expand(3.0), rad(5), alpha(accent, 22));
    }
    p.rect_filled(rect, rad(5), track);
    p.rect_stroke(
        rect,
        rad(5),
        Stroke::new(1.0_f32, if on && enabled { accent } else { BORDER }),
        StrokeKind::Inside,
    );
    let x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
    // On a light accent track (e.g. Balanced white) use a dark knob.
    let knob = if !enabled {
        MUTED
    } else if on {
        contrast_text(accent)
    } else {
        Color32::WHITE
    };
    p.circle_filled(Pos2::new(x, rect.center().y), 8.0, knob);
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

/// LOQVerse section heading: uppercase Space Grotesk title, a hairline that
/// runs to the right edge with a short accent segment at its start, and an
/// optional small right-aligned annotation.
pub fn section_header(ui: &mut Ui, title: &str, right: Option<&str>) {
    let title = title.to_uppercase();
    let title_font = FontId::monospace(14.0);
    let right_font = FontId::proportional(10.5);
    let title_w = ui.painter().layout_no_wrap(title.clone(), title_font.clone(), TEXT).size().x;
    let right_w = right
        .map(|r| ui.painter().layout_no_wrap(r.to_string(), right_font.clone(), FAINT).size().x + 12.0)
        .unwrap_or(0.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    p.text(Pos2::new(rect.left(), y), Align2::LEFT_CENTER, title, title_font, TEXT);
    let line_left = rect.left() + title_w + 12.0;
    let line_right = rect.right() - right_w;
    if line_right > line_left + 6.0 {
        p.hline(line_left..=line_right, y, Stroke::new(1.0_f32, Color32::from_white_alpha(26)));
        p.hline(line_left..=(line_left + 26.0).min(line_right), y, Stroke::new(2.0_f32, ac()));
    }
    if let Some(r) = right {
        p.text(Pos2::new(rect.right(), y), Align2::RIGHT_CENTER, r, right_font, FAINT);
    }
}

pub fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .line_segment([rect.left_center(), rect.right_center()], Stroke::new(1.0_f32, BORDER_SOFT));
}

// ------------------------------------------------------------------ button --

/// Primary action button: solid mode-accent fill with auto-contrast text.
pub fn accent_button(ui: &mut Ui, text: &str, icon: Option<Icon>, enabled: bool) -> Response {
    let _ = icon; // text-only buttons, matching LOQVerse
    let font = font_semibold(12.5);
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((text_w + 30.0).max(92.0), 32.0), Sense::click());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let p = ui.painter();
    let hover = resp.hovered() && enabled;
    if enabled {
        let fill = if hover { lighten(ac(), 0.10) } else { ac() };
        p.rect_filled(rect, rad(4), fill);
        p.text(rect.center(), Align2::CENTER_CENTER, text, font, contrast_text(fill));
    } else {
        p.rect_filled(rect, rad(4), CARD_2);
        p.rect_stroke(rect, rad(4), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        p.text(rect.center(), Align2::CENTER_CENTER, text, font, FAINT);
    }
    resp
}

/// Secondary action button: flat grey fill with a hairline border.
pub fn ghost_button(ui: &mut Ui, text: &str, icon: Option<Icon>, enabled: bool) -> Response {
    let _ = icon;
    let font = FontId::proportional(12.5);
    let text_w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), TEXT).size().x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((text_w + 26.0).max(72.0), 32.0), Sense::click());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let hover = resp.hovered() && enabled;
    let p = ui.painter();
    let fill = if !enabled {
        CARD
    } else if hover {
        CARD_HOVER
    } else {
        CARD_2
    };
    p.rect_filled(rect, rad(4), fill);
    p.rect_stroke(
        rect,
        rad(4),
        Stroke::new(1.0_f32, if hover { BORDER_STRONG } else { BORDER }),
        StrokeKind::Inside,
    );
    let color = if !enabled {
        FAINT
    } else if hover {
        TEXT
    } else {
        TEXT_SOFT
    };
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    resp
}

pub fn icon_button(ui: &mut Ui, i: Icon, size: f32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    if hover {
        ui.painter().rect_filled(rect, rad(4), Color32::from_white_alpha(12));
    }
    draw_icon(ui.painter(), i, rect.center(), size * 0.34, if hover { TEXT } else { MUTED });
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
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size + 30.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
    let radius = size * 0.5 - 10.0;
    let width = 8.0;
    let p = ui.painter();
    let start = 135.0_f32;
    let sweep = 270.0_f32;
    // Machined dark disc and track.
    p.circle_filled(center, radius - width * 0.6, BG_2);
    arc(p, center, radius, width, start, sweep, Color32::from_gray(22));
    let frac = (pct / 100.0).clamp(0.0, 1.0);
    let filled = sweep * frac;
    if filled > 0.5 {
        arc(p, center, radius, width, start, filled, color);
        let a = (start + filled).to_radians();
        let marker = Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin());
        p.circle_filled(marker, width * 0.55, Color32::WHITE);
    }
    draw_icon(p, icon_, Pos2::new(center.x, center.y - radius * 0.30), size * 0.07, color);
    p.text(
        Pos2::new(center.x, center.y + size * 0.05),
        Align2::CENTER_CENTER,
        value,
        FontId::monospace((size * 0.19).clamp(20.0, 28.0)),
        TEXT,
    );
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 15.0),
        Align2::CENTER_CENTER,
        title,
        font_semibold(11.5),
        TEXT_SOFT,
    );
    if !sub.is_empty() {
        p.text(
            Pos2::new(rect.center().x, rect.bottom() - 2.0),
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

/// Small preset button used by the lighting page.
pub fn preset_button(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let accent = ac();
    let fill = if selected { mix(CARD, accent, 0.22) } else { CARD_2 };
    let color = if selected { TEXT } else { TEXT_SOFT };
    ui.add(
        egui::Button::new(RichText::new(text).size(11.0).color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, if selected { accent } else { BORDER }))
            .corner_radius(rad(4))
            .min_size(Vec2::new(48.0, 26.0)),
    )
}

// ------------------------------------------------------- Legion Space UI --

/// LOQVerse page heading: large Space Grotesk title with a quiet subtitle.
pub fn page_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(RichText::new(title).font(FontId::monospace(27.0)).color(TEXT)).wrap_mode(egui::TextWrapMode::Truncate),
    );
    if !subtitle.is_empty() {
        ui.add_space(1.0);
        label(ui, subtitle, 11.5, MUTED);
    }
    ui.add_space(12.0);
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

/// LOQVerse instrument dial: concentric machined rings, a metallic segmented
/// usage arc, a white needle and large Space Grotesk readouts. Geometry
/// scales from `r`, the main disc radius.
#[allow(clippy::too_many_arguments)]
pub fn lv_dial(p: &Painter, c: Pos2, r: f32, pct: f32, value: &str, name: &str, temp: Option<f32>, sub: &str, accent: Color32) {
    let k = r / 180.0;
    // Outer hairline, dark disc and machined rings.
    p.circle_stroke(c, r * 1.10, Stroke::new(1.0_f32, Color32::from_white_alpha(22)));
    p.circle_filled(c, r, BG_2);
    p.circle_stroke(c, r, Stroke::new(1.5_f32 * k, Color32::from_gray(81)));
    p.circle_stroke(c, r * 0.95, Stroke::new(9.0_f32 * k, Color32::from_gray(20)));
    for i in 0..10 {
        p.circle_stroke(
            c,
            r * (0.59 + i as f32 * 0.033),
            Stroke::new(0.85_f32 * k, Color32::from_gray(if i == 0 { 84 } else { 49 })),
        );
    }

    let f = pct.clamp(0.0, 100.0) / 100.0;
    // Below ~5% the thick segmented arc collapses into a blocky tick, so
    // idle dials stay clean and let the centre percentage carry the value.
    if f > 0.05 {
        // Metallic segmented arc: four radial bands per angular sample.
        let mut mesh = Mesh::default();
        let steps = (180.0 * f).ceil() as u32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let v = Vec2::angled(FRAC_PI_2 + TAU * t * f);
            let light = (t * 2.6).cos().abs();
            for (radius, gray) in [(0.59_f32, 205_u8), (0.61, 143), (0.851, 185), (0.874, 226)] {
                mesh.colored_vertex(
                    c + v * (radius * r),
                    Color32::from_gray((gray as f32 + 24.0 * light).min(255.0) as u8),
                );
            }
            if i > 0 {
                for j in 0..3 {
                    let n = i * 4 + j;
                    mesh.add_triangle(n - 4, n - 3, n);
                    mesh.add_triangle(n, n - 3, n + 1);
                }
            }
        }
        p.add(Shape::mesh(mesh));
        // White needle.
        let v = Vec2::angled(FRAC_PI_2 + TAU * f);
        p.line_segment([c + v * r * 0.60, c + v * r * 0.91], Stroke::new(3.6_f32 * k, TEXT));
    }

    // Readouts.
    let value_size = (59.0 * k).clamp(20.0, 40.0);
    p.text(
        c - Vec2::new(0.0, 34.0 * k),
        Align2::CENTER_CENTER,
        value,
        FontId::monospace(value_size),
        TEXT,
    );
    p.text(
        c + Vec2::new(0.0, 19.0 * k),
        Align2::CENTER_CENTER,
        name,
        FontId::proportional((26.0 * k).clamp(11.0, 17.0)),
        Color32::from_gray(202),
    );
    if let Some(t) = temp {
        p.text(
            c + Vec2::new(0.0, 55.0 * k),
            Align2::CENTER_CENTER,
            fmt_temp(t),
            FontId::monospace((20.0 * k).clamp(10.0, 14.0)),
            accent,
        );
    }
    if !sub.is_empty() {
        paint_text_truncated(
            p,
            c + Vec2::new(0.0, 74.0 * k),
            Align2::CENTER_CENTER,
            sub,
            FontId::proportional((15.0 * k).clamp(8.5, 11.0)),
            MUTED,
            r * 1.5,
        );
    }
}

/// Dial widget wrapper used by the Performance page; adds the fan caption.
pub fn dial_gauge(ui: &mut Ui, size: f32, d: &Dial) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size + 26.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
    let r = size * 0.5 - 18.0;
    let p = ui.painter();
    lv_dial(p, center, r, d.pct, d.value, d.label, d.temp, d.sub, d.color);

    // Fan caption under the dial.
    let py = rect.bottom() - 9.0;
    let fan_text = d
        .fan_rpm
        .map(|rpm| format!("{rpm:.0} RPM"))
        .unwrap_or_else(|| "fan --".into());
    let tw = p.layout_no_wrap(fan_text.clone(), FontId::monospace(10.5), MUTED).size().x;
    let total = 18.0 + 4.0 + tw;
    let x = center.x - total * 0.5;
    p.circle_stroke(Pos2::new(x + 8.0, py), 8.0, Stroke::new(1.0_f32, BORDER));
    draw_icon(p, Icon::Fan, Pos2::new(x + 8.0, py), 3.8, MUTED);
    paint_text_truncated(
        p,
        Pos2::new(x + 22.0, py),
        Align2::LEFT_CENTER,
        &fan_text,
        FontId::monospace(10.5),
        MUTED,
        90.0,
    );
    resp
}

/// Wide navigation tile that opens the lighting page.
pub fn lighting_theme_button(ui: &mut Ui, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    let accent = ac();
    p.rect_filled(rect, rad(RADIUS), if hover { CARD_HOVER } else { CARD });
    p.rect_stroke(
        rect,
        rad(RADIUS),
        Stroke::new(1.0_f32, if hover { alpha(accent, 150) } else { BORDER }),
        StrokeKind::Inside,
    );
    let badge = Rect::from_center_size(Pos2::new(rect.left() + 30.0, rect.center().y), Vec2::splat(34.0));
    p.rect_filled(badge, rad(4), alpha(accent, 22));
    p.rect_stroke(badge, rad(4), Stroke::new(1.0_f32, alpha(accent, 90)), StrokeKind::Inside);
    draw_icon(p, Icon::Keyboard, badge.center(), 8.5, accent);
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 56.0, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        "Keyboard & lighting",
        font_semibold(13.5),
        TEXT,
        rect.width() - 110.0,
    );
    paint_text_truncated(
        p,
        Pos2::new(rect.left() + 56.0, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        "Brightness zones and live device preview",
        FontId::proportional(10.5),
        MUTED,
        rect.width() - 110.0,
    );
    draw_icon(
        p,
        Icon::Chevron,
        Pos2::new(rect.right() - 20.0, rect.center().y),
        7.0,
        if hover { TEXT } else { MUTED },
    );
    resp
}

// --------------------------------------------------------- mode motion --

#[derive(Clone)]
struct ModeMotionState {
    key: String,
    start: f64,
    dur: f32,
    turns: f32,
    amp: f32,
}

impl Default for ModeMotionState {
    fn default() -> Self {
        Self {
            key: String::new(),
            start: -100.0,
            dur: 1.15,
            turns: 2.0,
            amp: 1.0,
        }
    }
}

std::thread_local! {
    static MOTION_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a mode-switch spin/kick is currently playing (drives fast repaints).
pub fn mode_motion_active() -> bool {
    MOTION_ACTIVE.with(|c| c.get())
}

fn mode_index(key: &str) -> usize {
    let m = key.to_ascii_lowercase();
    if m.contains("quiet") || m.contains("low-power") || m.contains("power-saver") || m.contains("silent") {
        0
    } else if m.contains("max") || m.contains("extreme") {
        3
    } else if m.contains("performance") || m.contains("perf") {
        2
    } else if m.contains("custom") {
        4
    } else {
        1 // balanced / intelligent
    }
}

/// LOQVerse "Motion" transition. When the active power profile changes the
/// Legion ring spins several turns and the cluster receives a short decaying
/// kick. Returns `(spin radians, horizontal kick px)`.
pub fn mode_motion(ctx: &egui::Context, profile: Option<&str>) -> (f32, f32, f32) {
    if reduced_motion() {
        MOTION_ACTIVE.with(|c| c.set(false));
        return (0.0, 0.0, 1.0);
    }
    let id = egui::Id::new("legion-mode-motion");
    let now = ctx.input(|i| i.time);
    let key = profile.unwrap_or("balanced").to_string();
    let mut active = false;
    let (spin, kick, prog) = ctx.data_mut(|d| {
        let mut st = d.get_temp::<ModeMotionState>(id).unwrap_or_default();
        if st.key != key {
            let idx = mode_index(&key);
            st.key = key;
            st.start = now;
            // Three-fold ring: integer turn counts land back on the same
            // orientation while the in-between frames show the spin.
            st.turns = [2.0_f32, 2.0, 3.0, 4.0, 3.0][idx];
            st.dur = [1.15_f32, 1.15, 1.7, 2.0, 1.7][idx];
            st.amp = [1.7_f32, 1.7, 3.2, 4.2, 2.8][idx];
            d.insert_temp(id, st.clone());
        }
        let t = (now - st.start) as f32;
        let p = (t / st.dur).clamp(0.0, 1.0);
        let e = p * p * (3.0 - 2.0 * p);
        if p < 1.0 {
            active = true;
        }
        let spin = e * st.turns * TAU;
        let kick = if t < 0.55 {
            let env = 1.0 - t / 0.55;
            (t * 58.0).sin() * 3.6 * env * st.amp
        } else {
            0.0
        };
        (spin, kick, p)
    });
    MOTION_ACTIVE.with(|c| c.set(active));
    if active {
        ctx.request_repaint_after(std::time::Duration::from_millis(8));
    }
    (spin, kick, prog)
}

/// Record `profile` as the last profile the mode motion has already
/// played for, so the generic spin/kick does not replay when the profile
/// change was user-initiated (the engine-start pulse replaces it there).
/// External changes (Fn+Q) still animate, as before.
pub fn mark_mode_motion_seen(ctx: &egui::Context, profile: &str) {
    let id = egui::Id::new("legion-mode-motion");
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| {
        d.insert_temp(
            id,
            ModeMotionState {
                key: profile.to_string(),
                start: now - 10.0,
                dur: 1.0,
                turns: 0.0,
                amp: 0.0,
            },
        );
    });
}

/// Critically-damped value follower (LOQVerse `home::follow`): keeps
/// velocity when a new target interrupts a sweep, so dials glide after
/// a reading without the fixed lag of a timed tween. Snaps instantly
/// under Reduced Motion / Reduce-rendering, and stops requesting
/// repaints once settled.
pub fn follow(ctx: &egui::Context, id: egui::Id, target: f32, reduced: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let (x, v, last) = ctx
        .data_mut(|d| d.get_temp::<(f32, f32, f64)>(id))
        .unwrap_or((target, 0.0, now));
    let dt = (now - last).clamp(0.0, 0.04) as f32;
    let decay = (-18.0 * dt).exp();
    let error = x - target;
    let slope = v + 18.0 * error;
    let mut next = target + (error + slope * dt) * decay;
    let mut velocity = (v - 18.0 * slope * dt) * decay;
    if reduced || reduce_rendering() || ((next - target).abs() < 0.0006 && velocity.abs() < 0.01) {
        next = target;
        velocity = 0.0;
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(8));
    }
    ctx.data_mut(|d| d.insert_temp(id, (next, velocity, now)));
    next
}

/// LOQVerse-style minute history line graph with 0/50/100 grid labels.
pub fn history_graph(ui: &mut Ui, hist: &VecDeque<f32>, accent: Color32, title: &str, current: &str) {
    ui.horizontal(|ui| {
        ui.add(
            egui::Label::new(RichText::new(title.to_uppercase()).font(FontId::monospace(11.0)).color(MUTED))
                .wrap_mode(egui::TextWrapMode::Truncate),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(current).font(FontId::monospace(13.0)).color(TEXT));
        });
    });
    let h = 92.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let p = ui.painter();
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 30.0, rect.top() + 6.0),
        Pos2::new(rect.right() - 6.0, rect.bottom() - 8.0),
    );
    // Gridlines and y labels.
    for (frac, label) in [(1.0_f32, "100"), (0.5, "50"), (0.0, "0")] {
        let y = plot.bottom() - plot.height() * frac;
        p.hline(plot.x_range(), y, Stroke::new(1.0_f32, Color32::from_white_alpha(16)));
        p.text(
            Pos2::new(plot.left() - 7.0, y),
            Align2::RIGHT_CENTER,
            label,
            FontId::monospace(9.0),
            FAINT,
        );
    }
    // Last 60 samples, oldest -> newest.
    let samples: Vec<f32> = hist.iter().rev().take(60).rev().copied().collect();
    if samples.len() < 2 {
        p.text(
            plot.center(),
            Align2::CENTER_CENTER,
            "collecting readings…",
            FontId::proportional(10.5),
            FAINT,
        );
        return;
    }
    let n = samples.len();
    let x_of = |i: usize| plot.left() + plot.width() * i as f32 / (n - 1) as f32;
    let y_of = |v: f32| plot.bottom() - plot.height() * v.clamp(0.0, 100.0) / 100.0;
    let pts: Vec<Pos2> = samples
        .iter()
        .enumerate()
        .map(|(i, v)| Pos2::new(x_of(i), y_of(*v)))
        .collect();
    // LOQVerse graphs are thin traces only; a very faint area wash keeps the
    // line grounded without turning a steady reading into a solid block.
    let mut mesh = Mesh::default();
    let base = mesh.vertices.len() as u32;
    if !reduce_rendering() {
    for q in &pts {
        mesh.colored_vertex(*q, alpha(accent, 16));
    }
    for q in &pts {
        mesh.colored_vertex(Pos2::new(q.x, plot.bottom()), alpha(accent, 0));
    }
    for i in 0..pts.len() - 1 {
        let i = i as u32;
        mesh.add_triangle(base + i, base + i + 1, base + n as u32 + i);
        mesh.add_triangle(base + i + 1, base + n as u32 + i + 1, base + n as u32 + i);
    }
    p.add(Shape::mesh(mesh));
    }
    let last = pts.last().copied();
    p.add(Shape::line(pts, Stroke::new(1.4_f32, accent)));
    // Leading dot.
    if let Some(last) = last {
        p.circle_filled(last, 2.6, accent);
    }
}

/// LOQVerse power-mode bar: a full-width strip bounded by hairlines, equal
/// columns separated by thin vertical rules, a subtle hover wash and a
/// sliding accent underline under the active mode.
pub fn segmented_select(ui: &mut Ui, width: f32, options: &[(String, String)], selected: Option<&str>) -> Option<String> {
    if options.is_empty() {
        return None;
    }
    let n = options.len();
    let bar_h = 58.0;
    let (bar, _) = ui.allocate_exact_size(Vec2::new(width, bar_h), Sense::hover());
    let p = ui.painter().with_clip_rect(bar);
    let accent = ac();
    let col_w = bar.width() / n as f32;

    // Top and bottom hairlines, like the LOQVerse mode strip.
    for y in [bar.top(), bar.bottom()] {
        p.line_segment(
            [Pos2::new(bar.left(), y), Pos2::new(bar.right(), y)],
            Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
        );
    }

    let mut picked = None;
    let mut active_center: Option<f32> = None;
    let bar_id = ui.id().with("mode-bar");

    for (i, (raw, label_text)) in options.iter().enumerate() {
        let col = Rect::from_min_max(
            Pos2::new(bar.left() + i as f32 * col_w, bar.top()),
            Pos2::new(bar.left() + (i + 1) as f32 * col_w, bar.bottom()),
        );
        let id = bar_id.with(i);
        let resp = ui
            .interact(col, id, Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let active = selected == Some(raw.as_str());
        let hover = resp.hovered();
        if active {
            active_center = Some(col.center().x);
        }
        if hover && !active {
            p.rect_filled(col, 0.0, Color32::from_white_alpha(10));
        }
        if active {
            p.rect_filled(col, 0.0, accent.gamma_multiply(0.05));
        }
        // Vertical separators (not after the last column).
        if i > 0 {
            let x = col.left();
            p.line_segment(
                [Pos2::new(x, bar.top() + 16.0), Pos2::new(x, bar.bottom() - 16.0)],
                Stroke::new(1.0_f32, Color32::from_white_alpha(14)),
            );
        }
        let label_color = if active || hover { TEXT } else { MUTED };
        paint_text_truncated(
            &p,
            Pos2::new(col.center().x, col.center().y - 1.0),
            Align2::CENTER_CENTER,
            label_text,
            if active {
                font_semibold(15.0)
            } else {
                FontId::proportional(15.0)
            },
            label_color,
            col_w - 24.0,
        );
        if resp.clicked() && !active {
            picked = Some(raw.clone());
        }
    }

    // Sliding underline. The animated value lives on the ui id so it glides
    // between columns when the firmware mode changes (Fn+Q included).
    if let Some(target_x) = active_center {
        let x = ui.ctx().animate_value_with_time(bar_id.with("underline-x"), target_x, 0.28);
        let line = Rect::from_center_size(Pos2::new(x, bar.bottom() - 1.5), Vec2::new((col_w - 2.0).max(40.0), 3.0));
        p.rect_filled(line, rad(2), accent);
    }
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
    p.rect_filled(rect, rad(4), CARD);
    p.rect_stroke(rect, rad(4), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let mid = rect.center().x;
    let left_rect = Rect::from_min_max(rect.min, Pos2::new(mid, rect.bottom())).shrink(3.0);
    let right_rect = Rect::from_min_max(Pos2::new(mid, rect.top()), rect.max).shrink(3.0);
    let hover_pos = resp.hover_pos();
    let hover_left = hover_pos.map(|pos| pos.x < mid).unwrap_or(false);
    let hover_right = hover_pos.map(|pos| pos.x >= mid).unwrap_or(false);
    for (is_right, half, active, hovered, text) in [
        (false, left_rect, !right_active, hover_left, left),
        (true, right_rect, right_active, hover_right, right),
    ] {
        if active {
            p.rect_filled(half, rad(3), accent.gamma_multiply(0.14));
            p.rect_stroke(half, rad(3), Stroke::new(1.0_f32, alpha(accent, 120)), StrokeKind::Inside);
            let uw = (half.width() * 0.32).clamp(32.0, 96.0);
            let under = Rect::from_min_size(Pos2::new(half.center().x - uw * 0.5, half.bottom() - 2.0), Vec2::new(uw, 2.5));
            p.rect_filled(under, rad(1), accent);
        } else if hovered && enabled {
            p.rect_filled(half, rad(3), Color32::from_white_alpha(8));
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

/// Compact clickable navigation tile: line icon + title + subtitle.
pub fn feature_card(ui: &mut Ui, width: f32, icon_: Icon, title: &str, sub: &str, accent: Color32) -> Response {
    let height = 76.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, rad(RADIUS), if hover { CARD_HOVER } else { CARD });
    p.rect_stroke(
        rect,
        rad(RADIUS),
        Stroke::new(1.0_f32, if hover { alpha(accent, 170) } else { BORDER }),
        StrokeKind::Inside,
    );
    // Accent edge on hover.
    if hover {
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + 12.0),
                Vec2::new(2.5, rect.height() - 24.0),
            ),
            rad(2),
            accent,
        );
    }
    let badge = Rect::from_center_size(Pos2::new(rect.left() + 34.0, rect.center().y), Vec2::splat(38.0));
    p.rect_filled(badge, rad(4), alpha(accent, if hover { 30 } else { 18 }));
    p.rect_stroke(badge, rad(4), Stroke::new(1.0_f32, alpha(accent, 80)), StrokeKind::Inside);
    draw_icon(
        p,
        icon_,
        badge.center(),
        9.0,
        if hover { lighten(accent, 0.18) } else { accent },
    );
    let tx = rect.left() + 62.0;
    let tw = (rect.right() - tx - 12.0).max(30.0);
    paint_text_truncated(
        p,
        Pos2::new(tx, rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        title,
        font_semibold(13.5),
        TEXT,
        tw,
    );
    paint_text_truncated(
        p,
        Pos2::new(tx, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(10.3),
        MUTED,
        tw,
    );
    resp
}

// ---------------------------------------------------------- keyboard board --

/// Full keyboard preview adapted from LOQVerse's `keyboard/board.rs` deck
/// geometry (GPL-3.0; see README credits). Linux `legion_laptop` exposes a
/// single white-backlight brightness rather than per-zone RGB, so every key
/// is lit with `ink` scaled by the real brightness fraction `frac` — no
/// colours are invented. The numpad section is skipped when the deck is
/// narrow; `frac == 0` draws an unlit board.
pub fn paint_keyboard_board(p: &Painter, rect: Rect, frac: f32, ink: Color32) {
    let frac = frac.clamp(0.0, 1.0);
    let k = (rect.width() / 1014.0).min(rect.height() / 335.0);
    if k <= 0.0 {
        return;
    }
    let base = rect.center() - Vec2::new(507.0, 167.5) * k;
    let at = |x: f32, y: f32| base + Vec2::new(x, y) * k;
    let frame = Rect::from_min_size(base, Vec2::new(1014.0, 335.0) * k);
    let lit = ink.gamma_multiply(0.25 + 0.75 * frac);
    if frac > 0.0 {
        p.rect_filled(frame.expand(10.0 * k), rad(16), ink.gamma_multiply(0.05 * frac));
        p.rect_filled(frame.expand(20.0 * k), rad(20), ink.gamma_multiply(0.02 * frac));
    }
    p.rect_filled(frame, rad(13), Color32::from_gray(14));
    p.rect_stroke(frame, rad(13), Stroke::new(k.max(0.8), Color32::from_gray(53)), StrokeKind::Inside);

    let key = |p: &Painter, x: f32, y: f32, w: f32, h: f32, label: &str| {
        let r = Rect::from_min_size(at(x + 2.4, y + 2.4), Vec2::new(w - 4.8, h - 4.8) * k);
        if frac > 0.0 {
            p.rect_filled(r.expand(2.0 * k), rad(6), lit.gamma_multiply(0.22));
        }
        p.rect_filled(r.translate(Vec2::new(0.0, 1.6 * k)), rad(5), Color32::from_gray(16));
        p.rect_stroke(
            r,
            rad(5),
            Stroke::new(1.1 * k, if frac > 0.0 { lit.gamma_multiply(0.55) } else { Color32::from_gray(48) }),
            StrokeKind::Inside,
        );
        if label == "Space" {
            if frac > 0.0 {
                p.rect_filled(
                    Rect::from_center_size(r.center(), Vec2::new(75.0, 1.6) * k),
                    1.0,
                    lit,
                );
            }
        } else {
            let size = if h < 37.0 || label.len() > 3 { 11.5 } else if label.len() > 1 { 13.0 } else { 16.0 };
            let ink_col = if frac <= 0.0 {
                Color32::from_gray(92)
            } else {
                lighten(lit, 0.1 + 0.35 * frac)
            };
            p.text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional((size * k).max(5.0)), ink_col);
        }
    };

    for (i, label) in [
        "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Ins",
        "PrtSc", "Del", "Home", "End", "PgUp", "PgDn",
    ]
    .iter()
    .enumerate()
    {
        key(p, 12.0 + 49.5 * i as f32, 9.0, 49.5, 33.0, label);
    }
    let unit = 49.5;
    let rows = [
        "` 1 2 3 4 5 6 7 8 9 0 - = Backspace:2.5",
        r"Tab:1.5 Q W E R T Y U I O P [ ] \:2",
        "Caps:1.8 A S D F G H J K L ; ' Enter:2.7",
        "Shift:2.3 Z X C V B N M , . / Shift:3.2",
        "Ctrl:1.2 Fn Win Alt:1.2 Space:4.45 Alt Ctrl Menu",
    ];
    for (row, line) in rows.iter().enumerate() {
        let mut x = 12.0;
        for item in line.split_whitespace() {
            let (label, width) = item
                .split_once(':')
                .map_or((item, 1.0), |(s, w)| (s, w.parse::<f32>().unwrap_or(1.0)));
            key(p, x, 45.0 + row as f32 * 50.0, width * unit, 50.0, label);
            x += width * unit;
        }
    }
    for (i, label) in ["\u{2190}", "\u{2193}", "\u{2192}"].iter().enumerate() {
        key(p, 600.0 + i as f32 * unit, 284.0, unit, 44.0, label);
    }
    key(p, 600.0 + unit, 243.0, unit, 41.0, "\u{2191}");
    for (row, labels) in [
        ["Num", "/", "*", "\u{2212}"],
        ["7", "8", "9", "+"],
        ["4", "5", "6", ""],
        ["1", "2", "3", "Enter"],
        ["0", "", ".", ""],
    ]
    .iter()
    .enumerate()
    {
        for (col, &s) in labels.iter().enumerate() {
            if !s.is_empty() {
                key(
                    p,
                    784.0 + col as f32 * 54.5,
                    45.0 + row as f32 * 50.0,
                    if s == "0" { 109.0 } else { 54.5 },
                    if matches!(s, "+" | "Enter") { 100.0 } else { 50.0 },
                    s,
                );
            }
        }
    }
}
