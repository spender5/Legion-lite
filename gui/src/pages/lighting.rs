//! Lighting page: keyboard backlight and chassis LED brightness.

use crate::app::App;
use crate::backend::Job;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::Led;

impl App {
    pub(crate) fn page_lighting(&mut self, ui: &mut Ui) {
        let leds = self.snap.leds.clone();

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Chassis lighting", Some(&format!("{} controllable zones", leds.len())));
                ui.add_space(6.0);
                label_wrapped(
                    ui,
                    "Brightness is written through the privileged helper. Each change may ask for \
                     authentication the first time.",
                    11.0,
                    MUTED,
                );
            });

        ui.add_space(14.0);
        if leds.is_empty() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
                .corner_radius(rad(14))
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 21.0, alpha(PURPLE, 22));
                        draw_icon(ui.painter(), Icon::Light, rect.center(), 10.0, PURPLE);
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(
                                RichText::new("No controllable LEDs").font(font_semibold(15.0)).color(TEXT),
                            ));
                            label(
                                ui,
                                "The driver does not expose keyboard or chassis LEDs on this model.",
                                11.5,
                                MUTED,
                            );
                        });
                    });
                });
            return;
        }

        ui.columns(2, |cols| {
            for (i, led) in leds.iter().enumerate() {
                self.led_card(&mut cols[i % 2], led);
            }
        });

        ui.add_space(14.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(12))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "About lighting support", None);
                ui.add_space(6.0);
                label_wrapped(
                    ui,
                    "The legion_laptop driver exposes brightness for the keyboard backlight, lid \
                     logo and rear I/O light where the firmware provides them. Per-key RGB effects \
                     and colour control are not part of this sysfs interface.",
                    11.5,
                    TEXT_SOFT,
                );
            });
    }

    fn led_card(&mut self, ui: &mut Ui, led: &Led) {
        let id = led.id.clone();
        let max = led.max.max(1) as u32;
        // When no write is in flight, follow the hardware value. This picks up
        // external changes and reverts the slider after a failed write.
        if !self.writer.busy() {
            self.led_draft.insert(id.clone(), led.brightness);
        }
        let mut draft = *self.led_draft.get(&id).unwrap_or(&led.brightness) as u32;
        let mut send: Option<u8> = None;

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 18.0, alpha(PURPLE, 24));
                    draw_icon(ui.painter(), Icon::Light, rect.center(), 8.5, PURPLE);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(
                            RichText::new(&led.label).font(font_semibold(13.5)).color(TEXT),
                        ));
                        label(ui, &led.id, 9.5, FAINT);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        chip(
                            ui,
                            format!("{draft} / {max}"),
                            if draft == 0 { MUTED } else { PURPLE },
                            Some(Icon::Light),
                        );
                    });
                });
                ui.add_space(10.0);
                let resp = ui.add(
                    egui::Slider::new(&mut draft, 0..=max)
                        .show_value(false)
                        .clamping(egui::SliderClamping::Always),
                );
                if resp.changed() && !resp.dragged() {
                    send = Some(draft as u8);
                }
                if resp.drag_stopped() {
                    send = Some(draft as u8);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (name, frac) in [("Off", 0.0), ("Low", 0.25), ("Mid", 0.5), ("High", 1.0)] {
                        let value = (max as f32 * frac).round() as u32;
                        if preset_button(ui, name, draft == value).clicked() {
                            draft = value;
                            send = Some(value as u8);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        label(
                            ui,
                            if draft == 0 {
                                "Off"
                            } else if draft == max {
                                "Maximum"
                            } else {
                                "Custom"
                            },
                            10.5,
                            MUTED,
                        );
                    });
                });
            });

        self.led_draft.insert(id.clone(), draft as u8);
        if let Some(value) = send {
            self.send(Job::Led { id, value });
        }
    }
}
