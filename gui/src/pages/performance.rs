//! Performance page: firmware power modes and fan-related switches.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

impl App {
    pub(crate) fn page_performance(&mut self, ui: &mut Ui) {
        self.mode_section(ui);
        ui.add_space(16.0);
        self.thermal_section(ui);
        ui.add_space(16.0);
        self.gpu_mode_section(ui);
        ui.add_space(16.0);
        self.advanced_section(ui);
    }

    // ------------------------------------------------------------ GPU mode --

    fn gpu_mode_section(&mut self, ui: &mut Ui) {
        if !self.lll.gpu_mode_supported() && self.snap.gpu_mode.is_none() {
            return;
        }
        let current = self.snap.gpu_mode.unwrap_or(0);
        let mut confirm: Option<u32> = None;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "GPU mode", Some("may require a reboot"));
            ui.add_space(8.0);
            let modes: [(u32, &str, &str, Icon, Color32); 3] = [
                (0, "Hybrid", "Balanced battery life and performance", Icon::Waves, GREEN),
                (
                    1,
                    "iGPU only",
                    "Maximum battery life, dGPU powered down",
                    Icon::Battery,
                    ACCENT_2,
                ),
                (2, "dGPU", "Maximum graphics performance", Icon::Bolt, ORANGE),
            ];
            let w = ((ui.available_width() - 20.0 - 3.0) / 3.0).max(120.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for (value, label_text, desc, icon, color) in modes {
                    let selected = current == value;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 96.0), Sense::click());
                    let hover = resp.hovered();
                    let p = ui.painter();
                    let fill = if selected {
                        mix(CARD, color, 0.14)
                    } else if hover {
                        CARD_HOVER
                    } else {
                        CARD
                    };
                    p.rect_filled(rect, rad(12), fill);
                    p.rect_stroke(
                        rect,
                        rad(12),
                        Stroke::new(
                            if selected { 1.6_f32 } else { 1.0_f32 },
                            if selected {
                                color
                            } else if hover {
                                mix(BORDER, color, 0.4)
                            } else {
                                BORDER_SOFT
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    let ic = Pos2::new(rect.left() + 26.0, rect.center().y);
                    p.circle_filled(ic, 16.0, alpha(color, if selected { 42 } else { 26 }));
                    draw_icon(p, icon, ic, 8.0, color);
                    paint_text_truncated(
                        p,
                        Pos2::new(rect.left() + 50.0, rect.top() + 34.0),
                        Align2::LEFT_CENTER,
                        label_text,
                        if selected {
                            font_semibold(13.5)
                        } else {
                            FontId::proportional(13.5)
                        },
                        if selected { TEXT } else { TEXT_SOFT },
                        (w - 62.0).max(40.0),
                    );
                    paint_text_truncated(
                        p,
                        Pos2::new(rect.left() + 50.0, rect.top() + 56.0),
                        Align2::LEFT_CENTER,
                        desc,
                        FontId::proportional(9.5),
                        MUTED,
                        (w - 62.0).max(40.0),
                    );
                    if resp.clicked() && !selected {
                        confirm = Some(value);
                    }
                }
            });
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "Switching the GPU mode reconfigures the display mux. Save your work: \
                 the change may need a logout or reboot, and the screen may flicker.",
                10.5,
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

    // ----------------------------------------------------------------- modes --

    fn mode_section(&mut self, ui: &mut Ui) {
        let mut choices = self.snap.choices.clone();
        if choices.is_empty() {
            if let Some(p) = &self.snap.profile {
                choices.push(p.clone());
            }
        }
        let current = self.snap.profile.clone();

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Power mode", Some("Firmware profile · Fn + Q cycles"));
            ui.add_space(12.0);
            if choices.is_empty() {
                label(ui, "This machine does not expose platform profiles.", 12.0, MUTED);
                return;
            }
            let n = choices.len() as f32;
            let width = ((ui.available_width() - (n - 1.0) * 10.0 - 3.0) / n).max(130.0);
            let mut pick = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for raw in &choices {
                    let (label, icon, color, desc) = mode_info(raw);
                    let selected = current.as_deref() == Some(raw.as_str());
                    if mode_card(ui, width, label, desc, icon, color, selected).clicked() {
                        pick = Some(raw.clone());
                    }
                }
            });
            if let Some(raw) = pick {
                self.ask_profile(raw);
            }
        });

        ui.add_space(10.0);
        let mode = self.mode_label();
        let color = mode_color(self.snap.profile.as_deref());
        Frame::new()
            .fill(alpha(color, 16))
            .stroke(Stroke::new(1.0_f32, alpha(color, 70)))
            .corner_radius(rad(12))
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 14.0, alpha(color, 28));
                    draw_icon(ui.painter(), Icon::Info, rect.center(), 7.5, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(
                            RichText::new(format!("{mode} is active"))
                                .font(font_semibold(13.0))
                                .color(TEXT),
                        ));
                        label_wrapped(ui, mode_explanation(self.snap.profile.as_deref()), 11.0, TEXT_SOFT);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.snap.profile.as_deref() == Some("custom")
                            && ghost_button(ui, "Edit fan curves", Some(Icon::Fan), true).clicked()
                        {
                            self.page = crate::app::Page::Fans;
                        }
                    });
                });
            });
    }

    // --------------------------------------------------------------- thermal --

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
                ui.add_space(10.0);
                let w = ((ui.available_width() - 20.0) / 3.0).max(90.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.allocate_ui(Vec2::new(w, 140.0), |ui| {
                        ring_gauge(
                            ui,
                            100.0,
                            cpu_t.unwrap_or(0.0),
                            cpu_t.map(temp_color).unwrap_or(MUTED),
                            Icon::Cpu,
                            &cpu_t.map(celsius).unwrap_or_else(|| "—".into()),
                            "CPU",
                            "package",
                        );
                    });
                    ui.allocate_ui(Vec2::new(w, 140.0), |ui| {
                        ring_gauge(
                            ui,
                            100.0,
                            gpu_t.unwrap_or(0.0),
                            gpu_t.map(temp_color).unwrap_or(MUTED),
                            Icon::Gpu,
                            &gpu_t.map(celsius).unwrap_or_else(|| "—".into()),
                            "GPU",
                            "core",
                        );
                    });
                    ui.allocate_ui(Vec2::new(w, 140.0), |ui| {
                        ring_gauge(
                            ui,
                            100.0,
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
                            label(ui, format!("{rpm:.0} RPM"), 12.0, if pct > 80.0 { RED } else { TEXT });
                        });
                    });
                    ui.add_space(2.0);
                    bar(ui, 8.0, pct / 100.0, if pct > 80.0 { RED } else { ACCENT });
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
                    ui.add_space(4.0);
                    divider(ui);
                    ui.add_space(4.0);
                }
            }
        });
        for (name, on) in flips {
            self.ask_toggle(&name, on);
        }

        ui.add_space(10.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(12))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 14.0, alpha(YELLOW, 24));
                    draw_icon(ui.painter(), Icon::Warning, rect.center(), 7.0, YELLOW);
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

fn mode_info(raw: &str) -> (&'static str, Icon, Color32, &'static str) {
    let color = mode_color(Some(raw));
    match raw {
        "low-power" | "quiet" => ("Quiet", Icon::Moon, color, "Lowest noise"),
        "balanced" => ("Balanced", Icon::Waves, color, "Everyday use"),
        "balanced-performance" => ("Balanced+", Icon::Waves, color, "A little more power"),
        "performance" => ("Performance", Icon::Rocket, color, "Higher clocks"),
        "max-power" => ("Max Power", Icon::Bolt, color, "Maximum cooling"),
        "custom" => ("Custom", Icon::Sliders, color, "Your own curves"),
        _ => ("Firmware", Icon::Sliders, MUTED, "Driver profile"),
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

fn mode_card(ui: &mut Ui, width: f32, title: &str, desc: &str, icon: Icon, color: Color32, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 128.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = resp.hovered();
    let p = ui.painter();
    let fill = if selected {
        mix(CARD, color, 0.12)
    } else if hover {
        CARD_HOVER
    } else {
        CARD
    };
    p.rect_filled(rect, rad(14), fill);
    p.rect_stroke(
        rect,
        rad(14),
        Stroke::new(
            if selected { 1.6 } else { 1.0_f32 },
            if selected {
                color
            } else if hover {
                mix(BORDER, color, 0.4)
            } else {
                BORDER_SOFT
            },
        ),
        StrokeKind::Inside,
    );
    if selected {
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.0)), rad(2), color);
    }
    let ic = Pos2::new(rect.center().x, rect.top() + 36.0);
    p.circle_filled(ic, 21.0, alpha(color, if selected { 42 } else { 26 }));
    draw_icon(p, icon, ic, 10.0, color);
    paint_text_truncated(
        p,
        Pos2::new(rect.center().x, rect.top() + 70.0),
        Align2::CENTER_CENTER,
        title,
        if selected {
            font_semibold(14.0)
        } else {
            FontId::proportional(14.0)
        },
        if selected { TEXT } else { TEXT_SOFT },
        (width - 18.0).max(40.0),
    );
    paint_text_truncated(
        p,
        Pos2::new(rect.center().x, rect.top() + 90.0),
        Align2::CENTER_CENTER,
        desc,
        FontId::proportional(10.5),
        MUTED,
        (width - 16.0).max(40.0),
    );
    if selected {
        draw_icon(p, Icon::Check, Pos2::new(rect.right() - 18.0, rect.top() + 16.0), 6.0, color);
    }
    resp
}
