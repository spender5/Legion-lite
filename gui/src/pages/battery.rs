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
                ac()
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                // LOQVerse-style header: battery glyph, big percentage and
                // connection state, with time-remaining on the right.
                ui.allocate_ui_with_layout(Vec2::new(150.0, 84.0), Layout::top_down(Align::Center), |ui| {
                    ui.set_width(150.0);
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(150.0, 84.0), Sense::hover());
                    let p = ui.painter();
                    let bw = 118.0;
                    let bh = 52.0;
                    let body = egui::Rect::from_center_size(
                        egui::Pos2::new(rect.center().x - 6.0, rect.center().y),
                        Vec2::new(bw, bh),
                    );
                    p.rect_stroke(body, rad(10), Stroke::new(2.5_f32, TEXT), egui::StrokeKind::Inside);
                    p.rect_filled(
                        egui::Rect::from_center_size(
                            egui::Pos2::new(body.right() + 5.0, body.center().y),
                            Vec2::new(6.0, 20.0),
                        ),
                        rad(3),
                        TEXT,
                    );
                    if cap > 0 {
                        let mut fill = body.shrink(6.0);
                        fill.max.x = fill.left() + fill.width() * (cap as f32 / 100.0);
                        if fill.width() > 8.0 {
                            p.rect_filled(fill, rad(6), color);
                        }
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.add(
                        egui::Label::new(RichText::new(format!("{cap}%")).font(FontId::monospace(34.0)).color(TEXT))
                            .wrap_mode(egui::TextWrapMode::Truncate),
                    );
                    label(
                        ui,
                        if b.on_ac {
                            if b.charging() {
                                "Connected \u{b7} charging"
                            } else if b.discharging() {
                                "Connected \u{b7} discharging"
                            } else {
                                "Connected \u{b7} not charging"
                            }
                        } else {
                            "On battery"
                        },
                        11.5,
                        MUTED,
                    );
                    ui.add_space(4.0);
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

        let flow = b.flow_w().map(|w| format!("{w:.1} W")).unwrap_or_else(|| "—".into());
        let flow_min = self.live.bat_flow_min.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "—".into());
        let flow_max = self.live.bat_flow_max.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "—".into());
        let volt = b.voltage_v.map(|v| format!("{v:.2} V")).unwrap_or_else(|| "—".into());
        let energy_now = b.energy_now_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let full = b.energy_full_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let design = b.energy_design_wh.map(|v| format!("{v:.1} Wh")).unwrap_or_else(|| "—".into());
        let health_v = b.health_percent();
        let health = health_v.map(|h| format!("{h:.0}%")).unwrap_or_else(|| "—".into());
        let wear = health_v.map(|h| format!("{:.0}%", 100.0 - h)).unwrap_or_else(|| "—".into());
        let cycles = b.cycles.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
        let temp = b.temp_c.map(fmt_temp).unwrap_or_else(|| "—".into());
        let current = b.current_a.map(|a| format!("{a:.1} A")).unwrap_or_else(|| "—".into());
        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Live readings", None);
                ui.add_space(8.0);
                kv_row(ui, "Temperature", &temp);
                ui.add_space(5.0);
                kv_row(ui, "Battery flow", &flow);
                ui.add_space(5.0);
                kv_row(ui, "Minimum flow", &flow_min);
                ui.add_space(5.0);
                kv_row(ui, "Maximum flow", &flow_max);
                ui.add_space(5.0);
                kv_row(ui, "Voltage", &volt);
                ui.add_space(5.0);
                kv_row(ui, "Current", &current);
                ui.add_space(5.0);
                kv_row(ui, "Remaining", &energy_now);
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
                kv_row(ui, "Wear", &wear);
                ui.add_space(5.0);
                kv_row(ui, "Cycle count", &cycles);
            });
        });
        ui.add_space(6.0);
        label(
            ui,
            "Positive watts mean charging, negative mean discharging. Extremes cover this session. Health is the full-charge capacity relative to the original design capacity.",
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
