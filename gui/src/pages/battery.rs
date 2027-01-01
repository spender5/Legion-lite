//! Battery page: charge level, health, time remaining and battery-care switches.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::stats::format_minutes;

impl App {
    pub(crate) fn page_battery(&mut self, ui: &mut Ui) {
        page_title(ui, "Battery", "Charge, health and conservation");
        ui.add_space(8.0);
        let Some(b) = self.snap.battery.clone() else {
            self.no_battery(ui);
            return;
        };
        ui.set_width(ui.available_width());

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(
                ui,
                "Battery",
                Some(&format!("{} \u{b7} {}", b.name, if b.on_ac { "AC" } else { "DC" })),
            );
            ui.add_space(10.0);
            let cap = b.capacity.unwrap_or(0);
            let color = if cap <= 20 {
                RED
            } else if cap <= 40 {
                ORANGE
            } else {
                GREEN
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                ui.allocate_ui_with_layout(Vec2::new(164.0, 170.0), Layout::top_down(Align::Center), |ui| {
                    ui.set_width(164.0);
                    ring_gauge(
                        ui,
                        128.0,
                        cap as f32,
                        color,
                        Icon::Battery,
                        &format!("{cap}%"),
                        "Charge",
                        if b.charging() {
                            "charging"
                        } else if b.discharging() {
                            "discharging"
                        } else {
                            "idle"
                        },
                    );
                });
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 5.0;
                    match b.time_remaining_min() {
                        Some(m) => {
                            let (big, small) = if b.charging() {
                                (format_minutes(m), "until full")
                            } else {
                                (format_minutes(m), "remaining")
                            };
                            ui.add(
                                egui::Label::new(RichText::new(big).font(FontId::monospace(30.0)).color(TEXT))
                                    .wrap_mode(egui::TextWrapMode::Truncate),
                            );
                            label(ui, small, 11.0, MUTED);
                        }
                        None => {
                            let headline = if b.on_ac { "Plugged in" } else { "On battery" };
                            ui.add(
                                egui::Label::new(RichText::new(headline).font(FontId::monospace(25.0)).color(TEXT))
                                    .wrap_mode(egui::TextWrapMode::Truncate),
                            );
                            label(ui, "time estimate unavailable", 11.0, MUTED);
                        }
                    }
                    ui.add_space(2.0);
                    chip(
                        ui,
                        b.status.clone(),
                        if b.charging() {
                            GREEN
                        } else if b.discharging() {
                            ORANGE
                        } else {
                            MUTED
                        },
                        Some(if b.charging() {
                            Icon::Bolt
                        } else if b.on_ac {
                            Icon::Plug
                        } else {
                            Icon::Battery
                        }),
                    );
                    ui.add_space(4.0);
                    label(
                        ui,
                        if b.on_ac {
                            "Connected to AC power"
                        } else {
                            "Running on battery"
                        },
                        11.5,
                        TEXT_SOFT,
                    );
                });
            });
            ui.add_space(10.0);
            bar(ui, 8.0, cap as f32 / 100.0, color);
        });

        ui.add_space(14.0);

        let draw = b.power_now_w.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "—".into());
        let volt = b.voltage_v.map(|v| format!("{v:.2} V")).unwrap_or_else(|| "—".into());
        let energy_now = b.energy_now_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let full = b.energy_full_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let design = b.energy_design_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let health = b.health_percent().map(|h| format!("{h:.0}%")).unwrap_or_else(|| "—".into());
        let cycles = b.cycles.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Live readings", None);
                ui.add_space(8.0);
                kv_row(ui, "Power draw", &draw);
                ui.add_space(5.0);
                kv_row(ui, "Voltage", &volt);
                ui.add_space(5.0);
                kv_row(ui, "Energy now", &energy_now);
            });
            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Capacity & lifespan", None);
                ui.add_space(8.0);
                kv_row(ui, "Full charge", &full);
                ui.add_space(5.0);
                kv_row(ui, "Design capacity", &design);
                ui.add_space(5.0);
                kv_row(ui, "Health", &health);
                ui.add_space(5.0);
                kv_row(ui, "Cycle count", &cycles);
            });
        });
        ui.add_space(6.0);
        label(
            ui,
            "Health is the full-charge capacity relative to the original design capacity.",
            10.2,
            FAINT,
        );

        ui.add_space(16.0);

        let toggles: Vec<(String, String, String, bool, bool)> = self
            .snap
            .toggles
            .iter()
            .filter(|t| matches!(t.name, "battery_conservation" | "rapidcharge"))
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
            section_header(ui, "Battery care", Some("firmware controlled"));
            ui.add_space(10.0);
            if toggles.is_empty() {
                label(ui, "No battery-care switches on this model.", 12.0, MUTED);
            }
            for (i, (name, label_text, desc, on, danger)) in toggles.iter().enumerate() {
                if let Some(flip) = toggle_row(ui, label_text, desc, *on, true, *danger) {
                    flips.push((name.clone(), flip));
                }
                if i + 1 < toggles.len() {
                    ui.add_space(6.0);
                    divider(ui);
                    ui.add_space(6.0);
                }
            }
            ui.add_space(14.0);
            let conservation = self.toggle_on("battery_conservation");
            let tone = if conservation { GREEN } else { MUTED };
            Frame::new()
                .fill(BG_2)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(rad(RADIUS))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 14.0, alpha(tone, 24));
                        draw_icon(ui.painter(), Icon::Shield, rect.center(), 7.0, tone);
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(
                                egui::Label::new(
                                    RichText::new(if conservation {
                                        "Conservation is active"
                                    } else {
                                        "Full charge enabled"
                                    })
                                    .font(font_semibold(12.5))
                                    .color(TEXT),
                                )
                                .wrap_mode(egui::TextWrapMode::Truncate),
                            );
                            label_wrapped(
                                ui,
                                if conservation {
                                    "Charging stops early to reduce wear. The battery may report less than 100% while plugged in."
                                } else {
                                    "The battery charges to 100%. Enable conservation if the laptop mostly stays on AC power."
                                },
                                10.8,
                                MUTED,
                            );
                        });
                    });
                });
        });

        for (name, on) in flips {
            self.ask_toggle(&name, on);
        }
    }

    fn no_battery(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 21.0, alpha(ORANGE, 22));
                draw_icon(ui.painter(), Icon::Battery, rect.center(), 10.0, ORANGE);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(
                        RichText::new("No battery detected").font(font_semibold(15.0)).color(TEXT),
                    ));
                    label_wrapped(
                        ui,
                        "This machine does not expose a battery through power_supply, or it \
                         is a desktop model.",
                        11.5,
                        MUTED,
                    );
                });
            });
        });
    }
}
