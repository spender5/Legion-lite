//! Performance page: thermal modes, fan mode switch, fan-curve preview, GPU
//! working mode and firmware switches.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

impl App {
    pub(crate) fn page_performance(&mut self, ui: &mut Ui) {
        page_title(ui, "Performance", "Thermal modes, fan control and GPU switching");
        ui.add_space(10.0);
        self.thermal_panel(ui);
        ui.add_space(12.0);
        self.mode_status_strip(ui);
        ui.add_space(16.0);
        self.thermal_section(ui);
        ui.add_space(16.0);
        self.gpu_mode_card(ui);
        ui.add_space(16.0);
        self.advanced_section(ui);
    }

    // ------------------------------------------------------- thermal panel --

    fn thermal_panel(&mut self, ui: &mut Ui) {
        let choices = self.profile_choices();
        let current = self.snap.profile.clone();
        let curves = self.snap.curves.clone();
        let cpu_t = self.cpu_temp();
        let fan_toggle = self.toggle("fan_fullspeed").map(|t| t.on);
        let mut pick: Option<String> = None;
        let mut fan_flip: Option<bool> = None;
        let mut open_fans = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Thermal mode cards.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add(egui::Label::new(
                    RichText::new("Thermal Mode").font(font_semibold(13.0)).color(TEXT_SOFT),
                ));
                help_dot(
                    ui,
                    "Selects the firmware platform profile. Changes apply immediately and Fn + Q cycles modes.",
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(ui, "Firmware profile", 10.5, FAINT);
                });
            });
            ui.add_space(10.0);
            if choices.is_empty() {
                label(ui, "This machine does not expose platform profiles.", 12.0, MUTED);
            } else {
                let n = choices.len() as f32;
                let gap = 12.0;
                let w = ((ui.available_width() - gap * (n - 1.0)) / n).max(112.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for raw in &choices {
                        let (title, icon, desc) = mode_info(raw);
                        let selected = current.as_deref() == Some(raw.as_str());
                        if mode_card(ui, w, title, desc, icon, TEAL, selected).clicked() && !selected {
                            pick = Some(raw.clone());
                        }
                    }
                });
            }

            // Fan mode: Smart / Full speed (real fan_fullspeed toggle).
            if let Some(full_speed) = fan_toggle {
                ui.add_space(16.0);
                divider(ui);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add(egui::Label::new(
                        RichText::new("Fan").font(font_semibold(13.0)).color(TEXT_SOFT),
                    ));
                    help_dot(
                        ui,
                        "Smart lets the firmware manage fan speed. Full speed runs both fans at maximum and may require Custom mode.",
                    );
                });
                ui.add_space(8.0);
                let full_w = ui.available_width();
                if let Some(on) = two_segment(ui, full_w, "Smart", "Full speed", full_speed, TEAL, true) {
                    if on != full_speed {
                        fan_flip = Some(on);
                    }
                }
            }

            // Real fan curve preview.
            if !curves.is_empty() {
                ui.add_space(16.0);
                divider(ui);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add(egui::Label::new(
                        RichText::new("Fan curve").font(font_semibold(13.0)).color(TEXT_SOFT),
                    ));
                    help_dot(
                        ui,
                        "The firmware fan curve for the current power mode. Edit points on the Fans page.",
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_button(ui, "Edit fan curve", Some(Icon::Sliders), true).clicked() {
                            open_fans = true;
                        }
                    });
                });
                ui.add_space(8.0);
                curve_preview(ui, &curves, cpu_t, 200.0);
            }
        });

        if let Some(raw) = pick {
            self.ask_profile(raw);
        }
        if let Some(on) = fan_flip {
            self.ask_toggle("fan_fullspeed", on);
        }
        if open_fans {
            self.page = crate::app::Page::Fans;
        }
    }

    // ------------------------------------------------------- mode strip --

    fn mode_status_strip(&mut self, ui: &mut Ui) {
        let mode = self.mode_label();
        let color = mode_color(self.snap.profile.as_deref());
        let custom = self.snap.profile.as_deref() == Some("custom");
        let mut open_fans = false;
        Frame::new()
            .fill(alpha(color, 14))
            .stroke(Stroke::new(1.0_f32, alpha(color, 60)))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 13.0, alpha(color, 26));
                    draw_icon(ui.painter(), Icon::Info, rect.center(), 7.0, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(
                            RichText::new(format!("{mode} is active"))
                                .font(font_semibold(12.8))
                                .color(TEXT),
                        ));
                        label_wrapped(ui, mode_explanation(self.snap.profile.as_deref()), 10.8, TEXT_SOFT);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if custom && ghost_button(ui, "Edit fan curves", Some(Icon::Fan), true).clicked() {
                            open_fans = true;
                        }
                    });
                });
            });
        if open_fans {
            self.page = crate::app::Page::Fans;
        }
    }

    // ----------------------------------------------------------- live thermals --

    fn thermal_section(&mut self, ui: &mut Ui) {
        let cpu_t = self.cpu_temp();
        let gpu_t = self.gpu_temp();
        let fans: Vec<(String, f32)> = self.live.sensors.fans.iter().map(|f| (f.label.clone(), f.value)).collect();
        let max_rpm = self.fan_scale(1).unwrap_or(0) as f32;
        let fan_pct = if max_rpm > 0.0 && !fans.is_empty() {
            (fans.iter().map(|f| f.1).sum::<f32>() / fans.len() as f32 / max_rpm * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Live thermals", Some("1 s refresh"));
                ui.add_space(8.0);
                let w = ((ui.available_width() - 16.0) / 3.0).max(90.0);
                let gauge = (w - 4.0).clamp(84.0, 108.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.allocate_ui(Vec2::new(w, 146.0), |ui| {
                        ring_gauge(
                            ui,
                            gauge,
                            cpu_t.unwrap_or(0.0),
                            cpu_t.map(temp_color).unwrap_or(MUTED),
                            Icon::Cpu,
                            &cpu_t.map(celsius).unwrap_or_else(|| "—".into()),
                            "CPU",
                            "package",
                        );
                    });
                    ui.allocate_ui(Vec2::new(w, 146.0), |ui| {
                        ring_gauge(
                            ui,
                            gauge,
                            gpu_t.unwrap_or(0.0),
                            gpu_t.map(temp_color).unwrap_or(MUTED),
                            Icon::Gpu,
                            &gpu_t.map(celsius).unwrap_or_else(|| "—".into()),
                            "GPU",
                            "core",
                        );
                    });
                    ui.allocate_ui(Vec2::new(w, 146.0), |ui| {
                        ring_gauge(
                            ui,
                            gauge,
                            fan_pct,
                            if fan_pct > 80.0 { RED } else { ACCENT },
                            Icon::Fan,
                            &percent(fan_pct),
                            "Cooling",
                            "average",
                        );
                    });
                });
            });

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Fans", Some(&format!("{} sensors", fans.len())));
                ui.add_space(10.0);
                if fans.is_empty() {
                    label(ui, "No fan sensors reported.", 12.0, MUTED);
                }
                for (i, (name, rpm)) in fans.iter().enumerate() {
                    let pct = if max_rpm > 0.0 {
                        (rpm / max_rpm * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                    ui.horizontal(|ui| {
                        label(ui, name, 12.0, TEXT_SOFT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            label(ui, format!("{rpm:.0} RPM"), 12.5, if pct > 80.0 { RED } else { TEXT });
                        });
                    });
                    ui.add_space(3.0);
                    bar(ui, 7.0, pct / 100.0, if pct > 80.0 { RED } else { ACCENT });
                    if i + 1 < fans.len() {
                        ui.add_space(10.0);
                    }
                }
                ui.add_space(10.0);
                let max_text = if max_rpm > 0.0 {
                    format!("Rated maximum: {max_rpm:.0} RPM per fan")
                } else {
                    "Fan maximum is not reported by this driver".to_string()
                };
                label(ui, &max_text, 10.5, FAINT);
            });
        });
    }

    // ------------------------------------------------------------ GPU mode --

    /// GPU working mode list, shared by the Performance and Home pages.
    pub(crate) fn gpu_mode_card(&mut self, ui: &mut Ui) {
        if !self.lll.gpu_mode_supported() && self.snap.gpu_mode.is_none() {
            return;
        }
        let current = self.snap.gpu_mode.unwrap_or(0);
        let mut confirm: Option<u32> = None;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                draw_icon(ui.painter(), Icon::Display, rect.center(), 7.0, ACCENT);
                ui.add(egui::Label::new(
                    RichText::new("GPU Working Mode").font(font_semibold(13.0)).color(TEXT),
                ));
                help_dot(
                    ui,
                    "Changes how the display is wired to the integrated and discrete GPUs. A logout or reboot may be required.",
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(
                        ui,
                        crate::backend::gpu_mode_label(current),
                        10.5,
                        ACCENT_BRIGHT,
                    );
                });
            });
            ui.add_space(8.0);
            let modes: [(u32, &str, &str, Icon); 3] = [
                (0, "Hybrid", "Balanced battery life and performance", Icon::Waves),
                (1, "iGPU only", "Maximum battery life, dGPU powered down", Icon::Battery),
                (2, "dGPU", "Maximum graphics performance", Icon::Bolt),
            ];
            let w = ui.available_width();
            for (value, name, desc, icon) in modes {
                let selected = current == value;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::click());
                let resp = if selected {
                    resp
                } else {
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                };
                let hover = resp.hovered();
                let p = ui.painter();
                let fill = if selected {
                    mix(CARD, ACCENT, 0.16)
                } else if hover {
                    CARD_HOVER
                } else {
                    CARD_2
                };
                p.rect_filled(rect, rad(RADIUS), fill);
                p.rect_stroke(
                    rect,
                    rad(RADIUS),
                    Stroke::new(
                        if selected { 1.2_f32 } else { 1.0_f32 },
                        if selected {
                            alpha(ACCENT, 170)
                        } else if hover {
                            mix(BORDER, ACCENT, 0.4)
                        } else {
                            BORDER_SOFT
                        },
                    ),
                    StrokeKind::Inside,
                );
                let ix = rect.left() + 18.0;
                if selected {
                    // Small play-style marker, as on Legion Space's active row.
                    p.add(Shape::convex_polygon(
                        vec![
                            Pos2::new(ix - 3.5, rect.center().y - 5.0),
                            Pos2::new(ix + 5.0, rect.center().y),
                            Pos2::new(ix - 3.5, rect.center().y + 5.0),
                        ],
                        Color32::WHITE,
                        Stroke::NONE,
                    ));
                } else {
                    p.circle_stroke(Pos2::new(ix, rect.center().y), 4.0, Stroke::new(1.0_f32, FAINT));
                }
                draw_icon(p, icon, Pos2::new(rect.right() - 22.0, rect.center().y), 7.5, if selected { ACCENT_BRIGHT } else { FAINT });
                let tx = rect.left() + 38.0;
                let tw = (rect.width() - 38.0 - 46.0).max(60.0);
                paint_text_truncated(
                    p,
                    Pos2::new(tx, rect.top() + 16.0),
                    Align2::LEFT_CENTER,
                    name,
                    if selected {
                        font_semibold(13.0)
                    } else {
                        FontId::proportional(13.0)
                    },
                    if selected { TEXT } else { TEXT_SOFT },
                    tw,
                );
                paint_text_truncated(
                    p,
                    Pos2::new(tx, rect.top() + 32.0),
                    Align2::LEFT_CENTER,
                    desc,
                    FontId::proportional(9.8),
                    if selected { MIXED_MUTED } else { FAINT },
                    tw,
                );
                if resp.clicked() && !selected {
                    confirm = Some(value);
                }
                ui.add_space(6.0);
            }
            ui.add_space(2.0);
            label_wrapped(
                ui,
                "Switching reconfigures the display mux. Save your work: the change may need a logout or reboot, and the screen may flicker.",
                10.0,
                FAINT,
            );
        });

        if let Some(mode) = confirm {
            self.confirm = Some(crate::app::Confirm {
                title: format!("Switch to {} mode?", crate::backend::gpu_mode_label(mode)),
                body: "This changes how the display is wired to the GPUs. The change takes \
                       effect after a reboot or logout. Save your work first."
                    .into(),
                action: crate::app::ConfirmAction::GpuMode(mode),
                danger: true,
            });
        }
    }

    // -------------------------------------------------------------- advanced --

    fn advanced_section(&mut self, ui: &mut Ui) {
        let wanted = ["fan_fullspeed", "fan_unlock", "gsync", "winkey"];
        let toggles: Vec<(String, String, String, bool, bool)> = self
            .snap
            .toggles
            .iter()
            .filter(|t| wanted.contains(&t.name))
            .map(|t| {
                (
                    t.name.to_string(),
                    t.label.to_string(),
                    t.description.to_string(),
                    t.on,
                    t.dangerous,
                )
            })
            .collect();
        let mut flips: Vec<(String, bool)> = Vec::new();

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Firmware switches", Some("changes are applied immediately"));
            ui.add_space(8.0);
            if toggles.is_empty() {
                label(ui, "No additional switches on this model.", 12.0, MUTED);
            }
            for (i, (name, label_text, desc, on, danger)) in toggles.iter().enumerate() {
                if let Some(flip) = toggle_row(ui, label_text, desc, *on, true, *danger) {
                    flips.push((name.clone(), flip));
                }
                if i + 1 < toggles.len() {
                    ui.add_space(5.0);
                    divider(ui);
                    ui.add_space(5.0);
                }
            }
        });
        for (name, on) in flips {
            self.ask_toggle(&name, on);
        }

        ui.add_space(12.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 13.0, alpha(YELLOW, 22));
                draw_icon(ui.painter(), Icon::Warning, rect.center(), 6.5, YELLOW);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(
                        RichText::new("About firmware switches").font(font_semibold(12.5)).color(TEXT),
                    ));
                    label_wrapped(
                        ui,
                        "Maximum fan speed and fan unlock change how the embedded controller \
                         drives the fans. They are safe on supported models, but expect more \
                         noise. Some models only allow maximum fan speed in Custom mode.",
                        10.8,
                        MUTED,
                    );
                });
            });
        });
    }
}

// ---------------------------------------------------------------- helpers --

const MIXED_MUTED: Color32 = Color32::from_rgb(156, 177, 198);

fn mode_info(raw: &str) -> (&'static str, Icon, &'static str) {
    match raw {
        "low-power" | "quiet" => ("Quiet", Icon::Moon, "Lowest noise"),
        "balanced" => ("Balanced", Icon::Waves, "Everyday use"),
        "balanced-performance" => ("Balanced+", Icon::Waves, "More headroom"),
        "performance" => ("Performance", Icon::Rocket, "Higher clocks"),
        "max-power" => ("Max Power", Icon::Bolt, "Maximum output"),
        "custom" => ("Custom", Icon::Sliders, "Your own curves"),
        _ => ("Firmware", Icon::Sliders, "Driver profile"),
    }
}

fn mode_explanation(mode: Option<&str>) -> &'static str {
    match mode {
        Some("low-power") | Some("quiet") => "The firmware lowers CPU and GPU power limits and keeps the fans quiet.",
        Some("balanced") => "The default profile: it balances performance, temperature and fan noise.",
        Some("balanced-performance") => "A slightly more aggressive profile with higher sustained power limits.",
        Some("performance") => "Raises the power limits for games and heavy workloads, with more fan noise.",
        Some("max-power") => "The most aggressive profile. Fans are allowed to run at full speed.",
        Some("custom") => "Uses your own fan curves. Edit them on the Fans page; other limits stay firmware-controlled.",
        _ => "The platform profile is controlled by the firmware and can be changed with Fn + Q.",
    }
}

/// Selectable thermal mode card styled after Legion Space: neutral border and
/// glyph when idle, teal translucent fill and glyph when active.
#[allow(clippy::too_many_arguments)]
fn mode_card(ui: &mut Ui, width: f32, title: &str, desc: &str, icon: Icon, accent: Color32, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 84.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    let fill = if selected {
        mix(CARD, accent, 0.16)
    } else if hover {
        CARD_HOVER
    } else {
        CARD_2
    };
    p.rect_filled(rect, rad(RADIUS), fill);
    if selected {
        // Soft inner glow around the active card.
        p.rect_stroke(
            rect.expand(1.0),
            rad(RADIUS),
            Stroke::new(3.0_f32, alpha(accent, 26)),
            StrokeKind::Inside,
        );
    }
    p.rect_stroke(
        rect,
        rad(RADIUS),
        Stroke::new(
            if selected { 1.4_f32 } else { 1.0_f32 },
            if selected {
                accent
            } else if hover {
                mix(BORDER, accent, 0.35)
            } else {
                BORDER_SOFT
            },
        ),
        StrokeKind::Inside,
    );
    let ic = Pos2::new(rect.left() + 34.0, rect.center().y);
    let icon_color = if selected {
        accent
    } else if hover {
        TEXT_SOFT
    } else {
        MUTED
    };
    p.circle_filled(ic, 19.0, if selected { alpha(accent, 30) } else { alpha(CARD, 150) });
    p.circle_stroke(
        ic,
        19.0,
        Stroke::new(
            1.4_f32,
            if selected {
                alpha(accent, 220)
            } else {
                alpha(BORDER_STRONG, 200)
            },
        ),
    );
    // Tiny gauge ticks around the mode glyph.
    for k in 0..4 {
        let a = (45.0 + 90.0 * k as f32).to_radians();
        let col = if selected { alpha(accent, 170) } else { FAINT };
        p.line_segment(
            [
                Pos2::new(ic.x + 13.5 * a.cos(), ic.y + 13.5 * a.sin()),
                Pos2::new(ic.x + 17.0 * a.cos(), ic.y + 17.0 * a.sin()),
            ],
            Stroke::new(1.2_f32, col),
        );
    }
    draw_icon(p, icon, ic, 7.4, icon_color);
    let tx = rect.left() + 60.0;
    let tw = (rect.width() - 60.0 - 8.0).max(24.0);
    paint_text_truncated(
        p,
        Pos2::new(tx, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        title,
        if selected {
            font_semibold(13.5)
        } else {
            FontId::proportional(13.5)
        },
        if selected {
            accent
        } else if hover {
            TEXT
        } else {
            TEXT_SOFT
        },
        tw,
    );
    paint_text_truncated(
        p,
        Pos2::new(tx, rect.center().y + 12.0),
        Align2::LEFT_CENTER,
        desc,
        FontId::proportional(9.8),
        if selected { mix(MUTED, accent, 0.35) } else { FAINT },
        tw,
    );
    resp
}
