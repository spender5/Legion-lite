//! Fan page: live fan speeds, a draggable firmware fan-curve editor and the
//! fan-related firmware switches.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Mesh, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2,
};
use legion_core::FanCurve;

const T_MIN: f32 = 30.0;
const T_MAX: f32 = 100.0;

impl App {
    pub(crate) fn page_fans(&mut self, ui: &mut Ui) {
        self.control_bar(ui);
        ui.add_space(12.0);
        self.notice(ui);
        if self.snap.curves.is_empty() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
                .corner_radius(rad(14))
                .inner_margin(Margin::same(22))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 19.0, alpha(ACCENT, 22));
                        draw_icon(ui.painter(), Icon::Info, rect.center(), 9.0, ACCENT);
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(
                                RichText::new("No editable fan curves").font(font_semibold(14.0)).color(TEXT),
                            ));
                            label_wrapped(
                                ui,
                                "This model or driver version does not expose pwmN_auto_point* attributes.",
                                11.5,
                                MUTED,
                            );
                        });
                    });
                });
            return;
        }

        if self.snap.profile.as_deref() != Some("custom") {
            let mut switch = false;
            Frame::new()
                .fill(alpha(YELLOW, 16))
                .stroke(Stroke::new(1.0_f32, alpha(YELLOW, 70)))
                .corner_radius(rad(12))
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 12.0, alpha(YELLOW, 26));
                        draw_icon(ui.painter(), Icon::Warning, rect.center(), 6.5, YELLOW);
                        ui.add(egui::Label::new(
                            RichText::new("Custom curves only take effect in Custom power mode.")
                                .size(12.0)
                                .color(YELLOW),
                        ));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, "Switch to Custom", Some(Icon::Gauge), true).clicked() {
                                switch = true;
                            }
                        });
                    });
                });
            if switch {
                self.ask_profile("custom".into());
            }
            ui.add_space(12.0);
        }

        self.fan_cards(ui);
        ui.add_space(14.0);
        self.curve_card(ui);
        ui.add_space(14.0);
        self.help_card(ui);
    }

    // ------------------------------------------------------------ control bar --

    fn control_bar(&mut self, ui: &mut Ui) {
        let dirty = self.curves_dirty();
        let can_write = self.writer.can_write();
        let defaults = self.snap.fan_defaults;
        let unit = self.unit_label();
        let mode = self.mode_label();
        let points = self.snap.curves.first().map(|c| c.points.len()).unwrap_or(0);

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    chip(ui, unit, ACCENT_2, Some(Icon::Fan));
                    chip(ui, mode, mode_color(self.snap.profile.as_deref()), Some(Icon::Gauge));
                    if points > 0 {
                        chip(ui, format!("{points} points"), MUTED, Some(Icon::Sliders));
                    }
                    if dirty {
                        chip(ui, "Unsaved changes", ORANGE, Some(Icon::Warning));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if accent_button(ui, "Apply", Some(Icon::Check), dirty && can_write).clicked() {
                            self.apply_curves();
                        }
                        if ghost_button(ui, "Discard", Some(Icon::Close), dirty).clicked() {
                            self.discard_curves();
                        }
                        if ghost_button(ui, "Restore defaults", Some(Icon::Refresh), defaults).clicked() {
                            self.restore_defaults();
                        }
                    });
                });
            });
    }

    // ------------------------------------------------------------ fan cards --

    fn fan_cards(&mut self, ui: &mut Ui) {
        let fans: Vec<(String, f32)> = self.live.sensors.fans.iter().map(|f| (f.label.clone(), f.value)).collect();
        if fans.is_empty() {
            return;
        }
        let maxes: Vec<Option<u32>> = (1..=fans.len() as u32).map(|f| self.fan_scale(f)).collect();
        let n = fans.len();
        let profile = self.mode_label();

        // `ui.columns()` gives each card a bounded width. A manual
        // `ui.horizontal()` with fixed-size gauges used to overflow and hide
        // the first card on narrower windows.
        ui.columns(n, |cols| {
            for (i, (((name, rpm), max), col)) in fans.iter().zip(maxes.iter()).zip(cols.iter_mut()).enumerate() {
                let max = max.unwrap_or(0);
                let pct = if max > 0 {
                    (rpm / max as f32 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
                    .corner_radius(rad(RADIUS))
                    .inner_margin(Margin::same(14))
                    .show(col, |ui| {
                        ui.set_width(ui.available_width());
                        section_header(ui, name, Some(if i == 0 { "CPU fan" } else { "GPU fan" }));
                        ui.add_space(8.0);
                        let max_text = if max > 0 { format!("max {max}") } else { "speed".to_string() };
                        let color = if pct > 85.0 { RED } else { ACCENT };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 18.0;
                            ui.allocate_ui_with_layout(Vec2::new(146.0, 164.0), Layout::top_down(Align::Center), |ui| {
                                ui.set_width(146.0);
                                ring_gauge(ui, 118.0, pct, color, Icon::Fan, &format!("{rpm:.0}"), "RPM", "");
                            });
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 5.0;
                                label(ui, "DUTY CYCLE", 8.0, FAINT);
                                ui.add(egui::Label::new(
                                    RichText::new(percent(pct)).font(font_bold(26.0)).color(color),
                                ));
                                bar(ui, 6.0, pct / 100.0, color);
                                ui.add_space(8.0);
                                kv_row(
                                    ui,
                                    "Source",
                                    if profile == "Custom" {
                                        "Custom curve"
                                    } else {
                                        "Firmware curve"
                                    },
                                );
                                kv_row(ui, "Maximum", &max_text);
                            });
                        });
                    });
            }
        });
    }

    // ---------------------------------------------------------- curve editor --

    fn curve_card(&mut self, ui: &mut Ui) {
        let n = self.snap.curves.first().map(|c| c.points.len()).unwrap_or(0);
        let unit = self.unit_label();
        let dirty = self.curves_dirty();

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Fan curve", Some(&format!("{n} points · drag to edit · {unit}")));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    curve_legend(ui, ACCENT, "Fan 1");
                    curve_legend(ui, ACCENT_2, "Fan 2");
                    if let Some(t) = self.cpu_temp() {
                        curve_legend(ui, ORANGE, &format!("CPU {t:.0}\u{b0}C"));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if dirty {
                            label(ui, "Not applied yet", 10.5, ORANGE);
                        }
                    });
                });
                ui.add_space(6.0);
                self.curve_graph(ui);
                ui.add_space(10.0);
                self.point_editor(ui);
            });
    }

    fn curve_graph(&mut self, ui: &mut Ui) -> bool {
        let width = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 286.0), Sense::click_and_drag());
        let resp = resp.on_hover_cursor(egui::CursorIcon::Crosshair);
        let plot = Rect::from_min_max(
            Pos2::new(rect.left() + 42.0, rect.top() + 16.0),
            Pos2::new(rect.right() - 16.0, rect.bottom() - 26.0),
        );
        let p = ui.painter();
        p.rect_filled(rect, rad(12), BG_2);
        p.rect_stroke(rect, rad(12), Stroke::new(1.0_f32, BORDER_SOFT), StrokeKind::Inside);

        // Grid and axis labels.
        for k in 0..=4 {
            let pwm = 255.0 * k as f32 / 4.0;
            let y = pwm_y(plot, pwm);
            p.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(1.0_f32, alpha(BORDER, 130)),
            );
            p.text(
                Pos2::new(plot.left() - 8.0, y),
                Align2::RIGHT_CENTER,
                format!("{:.0}%", pwm / 255.0 * 100.0),
                FontId::proportional(9.5),
                FAINT,
            );
        }
        for t in (30..=100).step_by(10) {
            let x = temp_x(plot, t as f32);
            p.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(1.0_f32, alpha(BORDER, 90)),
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
            "temperature",
            FontId::proportional(9.5),
            FAINT,
        );

        if let Some(t) = self.cpu_temp() {
            if (T_MIN..=T_MAX).contains(&t) {
                let x = temp_x(plot, t);
                p.line_segment(
                    [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                    Stroke::new(1.2_f32, alpha(ORANGE, 150)),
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

        // Curves. Fan 2 first so fan 1's handles stay on top.
        let sel = self.sel_point;
        let drag = self.drag_point;
        for fi in (0..self.snap.curves.len()).rev() {
            let curve = &self.snap.curves[fi];
            let color = if fi == 0 { ACCENT } else { ACCENT_2 };
            let mut pts: Vec<(f32, f32)> = curve
                .points
                .iter()
                .filter_map(|pt| Some((pt.temp? as f32, pt.pwm? as f32)))
                .collect();
            pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            if pts.len() < 2 {
                continue;
            }
            let screen: Vec<Pos2> = pts
                .iter()
                .map(|(t, pwm)| Pos2::new(temp_x(plot, *t), pwm_y(plot, *pwm)))
                .collect();
            // Soft area under the curve, built as a proper triangle strip so
            // overlapping translucent fans cannot produce moiré banding.
            let mut mesh = Mesh::default();
            let top_col = mix(BG_2, color, 0.22);
            let bot_col = mix(BG_2, color, 0.02);
            let base = mesh.vertices.len() as u32;
            for pt in &screen {
                mesh.colored_vertex(*pt, top_col);
            }
            let base_b = mesh.vertices.len() as u32;
            for pt in &screen {
                mesh.colored_vertex(Pos2::new(pt.x, plot.bottom()), bot_col);
            }
            for i in 0..screen.len() - 1 {
                let i = i as u32;
                mesh.add_triangle(base + i, base + i + 1, base_b + i);
                mesh.add_triangle(base + i + 1, base_b + i + 1, base_b + i);
            }
            p.add(Shape::mesh(mesh));
            p.add(Shape::line(screen.clone(), Stroke::new(2.0_f32, color)));

            for (pi, sp) in screen.iter().enumerate() {
                let is_sel = sel == Some((fi, pi));
                let is_drag = drag == Some((fi, pi));
                if is_sel {
                    p.circle_filled(*sp, 8.0, alpha(color, 40));
                    p.circle_stroke(*sp, 7.0, Stroke::new(1.5_f32, color));
                }
                p.circle_filled(*sp, if is_drag { 6.0 } else { 4.5 }, BG_2);
                p.circle_filled(*sp, if is_drag { 4.5 } else { 3.2 }, color);
            }
        }

        // Interaction: pick the closest handle, then drag it in temperature /
        // duty space while keeping the curve monotonic.
        let mut changed = false;
        if resp.drag_started() {
            // Pick the handle where the drag started, not where the pointer is
            // now: a fast drag can already have moved past the handle hitbox.
            let start = ui.input(|i| i.pointer.press_origin()).or_else(|| resp.interact_pointer_pos());
            if let Some(pos) = start {
                if let Some(hit) = nearest_point(&self.snap.curves, plot, pos) {
                    self.sel_point = Some(hit);
                    self.drag_point = Some(hit);
                }
            }
        } else if resp.clicked() {
            self.sel_point = resp
                .interact_pointer_pos()
                .and_then(|pos| nearest_point(&self.snap.curves, plot, pos));
        }
        if resp.dragged() {
            if let (Some((fi, pi)), Some(pos)) = (self.drag_point, resp.interact_pointer_pos()) {
                if let Some(curve) = self.snap.curves.get_mut(fi) {
                    if pi < curve.points.len() {
                        let n = curve.points.len();
                        let lo_t = if pi > 0 { curve.points[pi - 1].temp.unwrap_or(0) } else { 0 };
                        let hi_t = if pi + 1 < n {
                            curve.points[pi + 1].temp.unwrap_or(127)
                        } else {
                            127
                        };
                        let lo_p = if pi > 0 { curve.points[pi - 1].pwm.unwrap_or(0) } else { 0 };
                        let hi_p = if pi + 1 < n {
                            curve.points[pi + 1].pwm.unwrap_or(255)
                        } else {
                            255
                        };
                        // Guard against non-monotonic data from a driver so the
                        // clamp ranges can never be inverted.
                        let t = pos_to_temp(plot, pos.x).round().clamp(lo_t as f32, hi_t.max(lo_t) as f32);
                        let pwm = pos_to_pwm(plot, pos.y).round().clamp(lo_p as f32, hi_p.max(lo_p) as f32);
                        let point = &mut curve.points[pi];
                        if point.temp != Some(t as i32) || point.pwm != Some(pwm as u32) {
                            point.temp = Some(t as i32);
                            point.pwm = Some(pwm as u32);
                            if let Some(h) = point.temp_hyst {
                                if h > t as i32 {
                                    point.temp_hyst = Some(t as i32);
                                }
                            }
                            changed = true;
                        }
                    }
                }
            }
        }
        if resp.drag_stopped() {
            self.drag_point = None;
        }
        if resp.hovered() {
            if let Some(pos) = resp.hover_pos() {
                if nearest_point(&self.snap.curves, plot, pos).is_some() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
            }
        }
        changed
    }

    fn point_editor(&mut self, ui: &mut Ui) {
        let Some((fi, pi)) = self.sel_point else {
            label(ui, "Select a point on the graph to edit it precisely.", 11.0, FAINT);
            return;
        };
        if fi >= self.snap.curves.len() || pi >= self.snap.curves[fi].points.len() {
            self.sel_point = None;
            return;
        }
        let fan = self.snap.curves[fi].fan;
        let max_rpm = self.fan_scale(fan).unwrap_or(0);
        let n = self.snap.curves[fi].points.len();
        let lo_t = if pi > 0 {
            self.snap.curves[fi].points[pi - 1].temp.unwrap_or(0)
        } else {
            0
        };
        let hi_t = if pi + 1 < n {
            self.snap.curves[fi].points[pi + 1].temp.unwrap_or(127)
        } else {
            127
        };
        let lo_p = if pi > 0 {
            self.snap.curves[fi].points[pi - 1].pwm.unwrap_or(0)
        } else {
            0
        };
        let hi_p = if pi + 1 < n {
            self.snap.curves[fi].points[pi + 1].pwm.unwrap_or(255)
        } else {
            255
        };
        let mut temp = self.snap.curves[fi].points[pi].temp.unwrap_or(40);
        let mut pwm = self.snap.curves[fi].points[pi].pwm.unwrap_or(0) as i32;
        let before = (temp, pwm);

        Frame::new()
            .fill(BG_2)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(10))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    chip(
                        ui,
                        format!("Fan {fan} · point {}", pi + 1),
                        if fi == 0 { ACCENT } else { ACCENT_2 },
                        Some(Icon::Fan),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::Slider::new(&mut temp, lo_t..=hi_t.max(lo_t))
                            .text("\u{b0}C")
                            .clamping(egui::SliderClamping::Always),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Slider::new(&mut pwm, lo_p as i32..=(hi_p.max(lo_p) as i32))
                            .text("PWM")
                            .clamping(egui::SliderClamping::Always),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let rpm = if max_rpm > 0 {
                            format!("≈ {:.0} RPM", pwm as f32 / 255.0 * max_rpm as f32)
                        } else {
                            format!("{:.0}% duty", pwm as f32 / 255.0 * 100.0)
                        };
                        label(ui, &rpm, 11.5, TEXT_SOFT);
                    });
                });
            });

        if (temp, pwm) != before {
            let point = &mut self.snap.curves[fi].points[pi];
            point.temp = Some(temp);
            point.pwm = Some(pwm.clamp(0, 255) as u32);
            if let Some(h) = point.temp_hyst {
                if h > temp {
                    point.temp_hyst = Some(temp);
                }
            }
        }
    }

    // ------------------------------------------------------------ help card --

    fn help_card(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(12))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "How the curve works", None);
                ui.add_space(8.0);
                for (icon, text) in [
                    (
                        Icon::Temp,
                        "Each point is a temperature threshold paired with a fan duty. Points must not go down as temperature rises.",
                    ),
                    (
                        Icon::Sliders,
                        "The driver accepts 0–255 PWM. The firmware may round values to its own fan levels, so a written value can read back slightly differently.",
                    ),
                    (
                        Icon::Warning,
                        "Applying writes to the embedded controller immediately. Keep an eye on temperatures for the first minute.",
                    ),
                ] {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 11.0, alpha(ACCENT, 20));
                        draw_icon(ui.painter(), icon, rect.center(), 6.0, ACCENT);
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).size(11.5).color(TEXT_SOFT),
                            )
                            .wrap_mode(egui::TextWrapMode::Wrap),
                        );
                    });
                    ui.add_space(4.0);
                }
            });
    }
}

// ---------------------------------------------------------------- geometry --

fn temp_x(plot: Rect, temp: f32) -> f32 {
    plot.left() + ((temp - T_MIN) / (T_MAX - T_MIN)).clamp(0.0, 1.0) * plot.width()
}

fn pos_to_temp(plot: Rect, x: f32) -> f32 {
    T_MIN + ((x - plot.left()) / plot.width()).clamp(0.0, 1.0) * (T_MAX - T_MIN)
}

fn pwm_y(plot: Rect, pwm: f32) -> f32 {
    plot.bottom() - (pwm / 255.0).clamp(0.0, 1.0) * plot.height()
}

fn pos_to_pwm(plot: Rect, y: f32) -> f32 {
    ((plot.bottom() - y) / plot.height()).clamp(0.0, 1.0) * 255.0
}

fn nearest_point(curves: &[FanCurve], plot: Rect, pos: Pos2) -> Option<(usize, usize)> {
    let mut best = None;
    let mut best_dist = 22.0;
    for (fi, curve) in curves.iter().enumerate() {
        for (pi, point) in curve.points.iter().enumerate() {
            let (Some(temp), Some(pwm)) = (point.temp, point.pwm) else {
                continue;
            };
            let sp = Pos2::new(temp_x(plot, temp as f32), pwm_y(plot, pwm as f32));
            let dist = sp.distance(pos);
            if dist < best_dist {
                best_dist = dist;
                best = Some((fi, pi));
            }
        }
    }
    best
}

fn curve_legend(ui: &mut Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        label(ui, text, 11.0, MUTED);
    });
}
