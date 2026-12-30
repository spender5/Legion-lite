//! Performance page: thermal modes, fan mode switch, fan-curve preview, GPU
//! working mode and firmware switches.

use crate::app::App;
use crate::backend::Job;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use legion_core::stats::GpuState;

impl App {
    pub(crate) fn page_performance(&mut self, ui: &mut Ui) {
        self.dial_section(ui);
        ui.add_space(14.0);
        self.mode_tabs(ui);
        ui.add_space(14.0);
        self.lighting_profile_card(ui);
        ui.add_space(16.0);
        self.thermal_panel(ui);
        ui.add_space(16.0);
        self.gpu_mode_card(ui, false);
        ui.add_space(16.0);
        self.advanced_section(ui);
    }

    // ------------------------------------------------------------- dials --

    fn dial_section(&mut self, ui: &mut Ui) {
        let cpu_t = self.cpu_temp();
        let gpu_t = self.gpu_temp();
        let fans: Vec<f32> = self.live.sensors.fans.iter().map(|f| f.value).collect();
        let cpu_fan = fans.first().copied();
        let gpu_fan = fans.get(1).copied().or(cpu_fan);
        let cpu_pct = self.live.cpu_pct.clamp(0.0, 100.0);
        let cpu_clock = self.live.cpu_freq.map(|f| format!("{f:.2} GHZ")).unwrap_or_default();
        let (gpu_pct, gpu_clock, gpu_value) = match &self.live.gpu {
            GpuState::Active(g) => (
                g.util.clamp(0.0, 100.0),
                g.clock_mhz.map(|c| format!("{:.2} GHZ", c / 1000.0)).unwrap_or_default(),
                percent(g.util),
            ),
            GpuState::Asleep => (0.0, "SUSPENDED".into(), "--".into()),
            GpuState::Unknown => (0.0, "NO DATA".into(), "--".into()),
        };
        let mem = self.live.mem;
        let mem_pct = mem.map(|m| m.percent()).unwrap_or(0.0);
        let mem_text = mem
            .map(|m| format!("RAM  {}  {:.1}GB", percent(mem_pct), m.used_gib))
            .unwrap_or_else(|| "RAM  --".into());

        let gauge = ((ui.available_width() - 220.0) * 0.5).clamp(200.0, 260.0);
        let middle = (ui.available_width() - gauge * 2.0 - 20.0).max(160.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            dial_gauge(
                ui,
                gauge,
                &Dial {
                    pct: cpu_pct,
                    label: "CPU",
                    value: &percent(cpu_pct),
                    sub: &cpu_clock,
                    temp: cpu_t,
                    fan_rpm: cpu_fan,
                    color: ACCENT,
                },
            );
            // RAM bar between the two dials.
            let (rect, _) = ui.allocate_exact_size(Vec2::new(middle, gauge), Sense::hover());
            let p = ui.painter();
            let track = Rect::from_center_size(rect.center(), Vec2::new(middle - 24.0, 12.0));
            p.rect_stroke(
                track.expand(6.0),
                rad(3),
                Stroke::new(1.0_f32, BORDER_STRONG),
                StrokeKind::Inside,
            );
            p.rect_filled(track, rad(6), TRACK);
            let frac = (mem_pct / 100.0).clamp(0.0, 1.0);
            let fill = Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height()));
            p.rect_filled(fill, rad(6), ACCENT);
            let x = fill.right();
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(x - 4.0, track.top() - 14.0),
                    Pos2::new(x + 4.0, track.top() - 14.0),
                    Pos2::new(x, track.top() - 8.0),
                ],
                TEXT,
                Stroke::NONE,
            ));
            p.text(
                Pos2::new(rect.center().x, track.bottom() + 28.0),
                Align2::CENTER_CENTER,
                mem_text,
                font_semibold(14.0),
                TEXT_SOFT,
            );
            dial_gauge(
                ui,
                gauge,
                &Dial {
                    pct: gpu_pct,
                    label: "GPU",
                    value: &gpu_value,
                    sub: &gpu_clock,
                    temp: gpu_t,
                    fan_rpm: gpu_fan,
                    color: ACCENT,
                },
            );
        });
    }

    fn mode_tabs(&mut self, ui: &mut Ui) {
        let options: Vec<(String, String)> = self
            .profile_choices()
            .into_iter()
            .map(|raw| {
                let name = tab_label(&raw);
                (raw, name)
            })
            .collect();
        if let Some(raw) = segmented_select(ui, ui.available_width(), &options, self.snap.profile.as_deref()) {
            self.ask_profile(raw);
        }
    }

    fn lighting_profile_card(&mut self, ui: &mut Ui) {
        let led = self
            .snap
            .leds
            .iter()
            .find(|l| l.id.contains("kbd"))
            .or_else(|| self.snap.leds.first())
            .cloned();
        let Some(led) = led else { return };
        if !self.writer.busy() {
            self.led_draft.insert(led.id.clone(), led.brightness);
        }
        let max = led.max.max(1) as u32;
        let mut draft = *self.led_draft.get(&led.id).unwrap_or(&led.brightness) as u32;
        let mut send = false;
        let mut open = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let left = (ui.available_width() - 250.0).max(240.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(left, 96.0), Layout::top_down(Align::LEFT), |ui| {
                    ui.set_width(left);
                    ui.add(egui::Label::new(
                        RichText::new("Lighting Profile").font(font_semibold(14.0)).color(TEXT),
                    ));
                    divider(ui);
                    ui.horizontal(|ui| {
                        label(ui, format!("{} brightness", led.label), 12.0, TEXT_SOFT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            label(ui, format!("{}%", draft * 100 / max), 12.0, TEXT);
                        });
                    });
                    let (resp, changed) = hex_slider(ui, &mut draft, max, ACCENT);
                    send = (changed && !resp.dragged()) || resp.drag_stopped();
                });
                ui.add_space(16.0);
                open = lighting_theme_button(ui, ui.available_width()).clicked();
            });
        });

        self.led_draft.insert(led.id.clone(), draft as u8);
        if send {
            self.send(Job::Led {
                id: led.id,
                value: draft as u8,
            });
        }
        if open {
            self.page = crate::app::Page::Lighting;
        }
    }

    // ------------------------------------------------------- thermal panel --

    fn thermal_panel(&mut self, ui: &mut Ui) {
        let current = self.snap.profile.clone();
        let curves = self.snap.curves.clone();
        let cpu_t = self.cpu_temp();
        let fan_toggle = self.toggle("fan_fullspeed").map(|t| t.on);
        let mut fan_flip: Option<bool> = None;
        let mut open_fans = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Fan mode: Smart / Full speed (real fan_fullspeed toggle).
            if let Some(full_speed) = fan_toggle {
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
                if let Some(on) = two_segment(ui, full_w, "Smart", "Full speed", full_speed, mode_color(current.as_deref()), true) {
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

        if let Some(on) = fan_flip {
            self.ask_toggle("fan_fullspeed", on);
        }
        if open_fans {
            self.page = crate::app::Page::Fans;
        }
    }

    // ------------------------------------------------------------ GPU mode --

    /// GPU working mode list, shared by the Performance and Home pages.
    pub(crate) fn gpu_mode_card(&mut self, ui: &mut Ui, compact: bool) {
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
                    if compact {
                        return;
                    }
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
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, if compact { 30.0 } else { 46.0 }), Sense::click());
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
                    Pos2::new(tx, if compact { rect.center().y } else { rect.top() + 16.0 }),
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
                if !compact {
                paint_text_truncated(
                    p,
                    Pos2::new(tx, rect.top() + 32.0),
                    Align2::LEFT_CENTER,
                    desc,
                    FontId::proportional(9.8),
                    if selected { MIXED_MUTED } else { FAINT },
                    tw,
                );
                }
                if resp.clicked() && !selected {
                    confirm = Some(value);
                }
                ui.add_space(if compact { 2.0 } else { 6.0 });
            }
            if !compact {
            ui.add_space(2.0);
            label_wrapped(
                ui,
                "Switching reconfigures the display mux. Save your work: the change may need a logout or reboot, and the screen may flicker.",
                10.0,
                FAINT,
            );
            }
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

fn tab_label(raw: &str) -> String {
    match raw {
        "balanced" => "Balance".into(),
        other => pretty_mode(other),
    }
}
