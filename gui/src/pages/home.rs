//! Dashboard: Legion Space-style home banner, quick access cards, live CPU /
//! RAM / GPU telemetry, the power-mode selector and lighting / GPU summaries.

use crate::app::{App, Page};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::stats::GpuState;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        self.hero(ui);
        ui.add_space(14.0);
        self.notice(ui);
        self.quick_access(ui);
        ui.add_space(18.0);
        self.telemetry_panel(ui);
        ui.add_space(16.0);
        ui.columns(2, |cols| {
            self.lighting_summary(&mut cols[0]);
            self.gpu_mode_card(&mut cols[1]);
        });
        ui.add_space(16.0);
        self.quick_controls(ui);
    }

    // ----------------------------------------------------------------- hero --

    fn hero(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 148.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        hero_stripes(&p, rect, ACCENT);
        // Large watermark emblem, like the Legion Space welcome banner.
        draw_legion_mark(
            &p,
            Pos2::new(rect.center().x + 4.0, rect.center().y),
            76.0,
            alpha(ACCENT_2, 30),
        );
        p.text(
            Pos2::new(rect.center().x, rect.center().y - 4.0),
            Align2::CENTER_CENTER,
            "Welcome To Legion Lite",
            font_bold((rect.width() * 0.036).clamp(24.0, 34.0)),
            Color32::WHITE,
        );
        p.text(
            Pos2::new(rect.center().x, rect.center().y + 28.0),
            Align2::CENTER_CENTER,
            "Native control center for your Lenovo Legion laptop",
            FontId::proportional(11.5),
            Color32::from_rgb(190, 205, 235),
        );
        p.rect_stroke(
            rect,
            rad(RADIUS),
            Stroke::new(1.0_f32, alpha(ACCENT, 85)),
            egui::StrokeKind::Inside,
        );
    }

    // ----------------------------------------------------------- quick access --

    fn quick_access(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick Access", None);
        ui.add_space(16.0);
        let gap = 12.0;
        let w = ((ui.available_width() - gap * 3.0) / 4.0).max(140.0);
        let avg = self.average_fan_rpm();
        let mode = self.mode_label();
        let zones = self.snap.leds.len();
        let (bat, bat_sub) = match &self.snap.battery {
            Some(b) => match b.capacity {
                Some(cap) => (
                    format!("{cap}%"),
                    if b.on_ac {
                        "Connected to AC".to_string()
                    } else {
                        "Running on battery".to_string()
                    },
                ),
                None => ("--".into(), "No battery data".to_string()),
            },
            None => ("--".into(), "No battery detected".to_string()),
        };
        let mut go: Option<Page> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if feature_card(ui, w, Icon::Gauge, "Performance", &format!("{mode} mode"), ACCENT).clicked() {
                go = Some(Page::Performance);
            }
            let fans_sub = if avg > 0.0 {
                format!("{avg:.0} RPM average")
            } else {
                "Curves and sensors".to_string()
            };
            if feature_card(ui, w, Icon::Fan, "Fans", &fans_sub, ACCENT_2).clicked() {
                go = Some(Page::Fans);
            }
            let zones_sub = match zones {
                0 => "No LED zones".to_string(),
                1 => "1 controllable zone".to_string(),
                n => format!("{n} controllable zones"),
            };
            if feature_card(ui, w, Icon::Light, "Lighting", &zones_sub, PURPLE).clicked() {
                go = Some(Page::Lighting);
            }
            if feature_card(
                ui,
                w,
                Icon::Battery,
                "Battery care",
                &format!("{bat} \u{b7} {bat_sub}"),
                GREEN,
            )
            .clicked()
            {
                go = Some(Page::Battery);
            }
        });
        if let Some(page) = go {
            self.page = page;
        }
    }

    // -------------------------------------------------------------- telemetry --

    fn telemetry_panel(&mut self, ui: &mut Ui) {
        let cpu_pct = self.live.cpu_pct.clamp(0.0, 100.0);
        let cpu_clock = self
            .live
            .cpu_freq
            .map(|f| format!("{f:.2} GHZ"))
            .unwrap_or_else(|| "\u{2014}".into());
        let cpu_t = self.cpu_temp();
        let gpu_t = self.gpu_temp();
        let avg_fan = self.average_fan_rpm();
        let fan = if avg_fan > 0.0 { Some(avg_fan) } else { None };
        let (gpu_pct, gpu_clock, gpu_value) = match &self.live.gpu {
            GpuState::Active(g) => (
                g.util.clamp(0.0, 100.0),
                g.clock_mhz
                    .map(|c| format!("{:.2} GHZ", c / 1000.0))
                    .unwrap_or_else(|| "\u{2014}".into()),
                percent(g.util),
            ),
            GpuState::Asleep => (0.0, "SUSPENDED".into(), "--".into()),
            GpuState::Unknown => (0.0, "NO DATA".into(), "--".into()),
        };
        let mem = self.live.mem;
        let mem_pct = mem.map(|m| m.percent()).unwrap_or(0.0);
        let mem_used = mem
            .map(|m| format!("{:.1} / {:.1} GB", m.used_gib, m.total_gib))
            .unwrap_or_else(|| "\u{2014}".into());
        let mem_avail = mem
            .map(|m| format!("{:.1} GB available", m.available_gib()))
            .unwrap_or_default();
        let choices = self.profile_choices();
        let current = self.snap.profile.clone();
        let mut pick: Option<String> = None;
        let mut open_fans = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Frequently Used", Some("updates every second"));
            ui.add_space(12.0);

            let avail = ui.available_width();
            let gauge = ((avail - 30.0) * 0.30).clamp(168.0, 222.0);
            let center_w = (avail - gauge * 2.0 - 20.0).max(180.0);
            let dial_h = gauge + 26.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.allocate_ui_with_layout(Vec2::new(gauge, dial_h), Layout::top_down(Align::Center), |ui| {
                    ui.set_width(gauge);
                    dial_gauge(
                        ui,
                        gauge,
                        &Dial {
                            pct: cpu_pct,
                            label: "CPU",
                            value: &percent(cpu_pct),
                            sub: &cpu_clock,
                            temp: cpu_t,
                            fan_rpm: fan,
                            color: ACCENT_2,
                        },
                    );
                });

                ui.allocate_ui_with_layout(Vec2::new(center_w, dial_h), Layout::top_down(Align::Center), |ui| {
                    ui.set_width(center_w);
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        let cw = (center_w - 24.0).min(360.0);
                        ui.allocate_ui_with_layout(Vec2::new(cw, 150.0), Layout::top_down(Align::Center), |ui| {
                            ui.set_width(cw);
                            ui.add(egui::Label::new(
                                RichText::new("MEMORY").font(font_semibold(10.5)).color(ACCENT_2),
                            ));
                            ui.add_space(2.0);
                            ui.add(egui::Label::new(
                                RichText::new(percent(mem_pct)).font(font_bold(28.0)).color(TEXT),
                            ));
                            label(ui, mem_used, 11.0, MUTED);
                            ui.add_space(12.0);
                            // RAM bar with small markers at both ends.
                            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(cw, 26.0), Sense::hover());
                            let p = ui.painter();
                            let track = Rect::from_center_size(bar_rect.center(), Vec2::new(cw, 10.0));
                            p.rect_filled(track, rad(2), BG_2);
                            p.rect_stroke(track, rad(2), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);
                            let frac = (mem_pct / 100.0).clamp(0.0, 1.0);
                            if frac > 0.0 {
                                let fill = Rect::from_min_size(
                                    track.min + Vec2::new(1.0, 1.0),
                                    Vec2::new(((track.width() - 2.0) * frac).max(3.0), track.height() - 2.0),
                                );
                                p.rect_filled(fill, rad(1), ACCENT_2);
                            }
                            for (x, up) in [
                                (track.left(), true),
                                (track.right(), true),
                                (track.left(), false),
                                (track.right(), false),
                            ] {
                                let y = if up { track.top() - 2.0 } else { track.bottom() + 2.0 };
                                let dy = if up { -5.0 } else { 5.0 };
                                p.add(egui::Shape::convex_polygon(
                                    vec![Pos2::new(x - 4.0, y), Pos2::new(x + 4.0, y), Pos2::new(x, y + dy)],
                                    MUTED,
                                    Stroke::NONE,
                                ));
                            }
                            ui.add_space(4.0);
                            label(ui, mem_avail.clone(), 10.5, FAINT);
                        });
                    });
                });

                ui.allocate_ui_with_layout(Vec2::new(gauge, dial_h), Layout::top_down(Align::Center), |ui| {
                    ui.set_width(gauge);
                    dial_gauge(
                        ui,
                        gauge,
                        &Dial {
                            pct: gpu_pct,
                            label: "GPU",
                            value: &gpu_value,
                            sub: &gpu_clock,
                            temp: gpu_t,
                            fan_rpm: fan,
                            color: ACCENT,
                        },
                    );
                });
            });

            ui.add_space(10.0);
            divider(ui);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(
                    RichText::new("Power mode").font(font_semibold(12.5)).color(TEXT_SOFT),
                ));
                ui.add_space(2.0);
                label(ui, "applies instantly", 10.0, FAINT);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, Icon::Sliders, 22.0, "Open fan settings").clicked() {
                        open_fans = true;
                    }
                    ui.add_space(2.0);
                    label(ui, "Fn + Q cycles", 10.0, FAINT);
                });
            });
            ui.add_space(8.0);
            let options: Vec<(String, String)> = choices.iter().map(|raw| (raw.clone(), pretty_mode(raw))).collect();
            if options.is_empty() {
                label(ui, "No platform profiles are exposed by this driver.", 11.5, MUTED);
            } else {
                pick = segmented_select(ui, ui.available_width(), &options, current.as_deref());
            }
        });

        if let Some(raw) = pick {
            self.ask_profile(raw);
        }
        if open_fans {
            self.page = Page::Fans;
        }
    }

    // ------------------------------------------------------ lighting summary --

    fn lighting_summary(&mut self, ui: &mut Ui) {
        let leds = self.snap.leds.clone();
        let mut open = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                draw_icon(ui.painter(), Icon::Light, rect.center(), 8.0, PURPLE);
                ui.add(egui::Label::new(
                    RichText::new("Lighting Profile").font(font_semibold(13.0)).color(TEXT),
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(
                        ui,
                        format!("{} {}", leds.len(), if leds.len() == 1 { "zone" } else { "zones" }),
                        10.5,
                        FAINT,
                    );
                });
            });
            ui.add_space(10.0);
            if leds.is_empty() {
                label_wrapped(
                    ui,
                    "The driver does not expose keyboard or chassis LEDs on this model.",
                    11.5,
                    MUTED,
                );
            } else {
                let color = mix(ACCENT, PURPLE, 0.45);
                for led in leds.iter().take(4) {
                    let max = led.max.max(1) as f32;
                    let frac = (led.brightness as f32 / max).clamp(0.0, 1.0);
                    ui.horizontal(|ui| {
                        label(ui, &led.label, 11.5, TEXT_SOFT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            label(
                                ui,
                                format!("{} / {}", led.brightness, led.max),
                                10.5,
                                if led.brightness == 0 { FAINT } else { color },
                            );
                        });
                    });
                    bar(ui, 6.0, frac, color);
                    ui.add_space(6.0);
                }
                if leds.len() > 4 {
                    label(ui, format!("+ {} more zones", leds.len() - 4), 10.5, FAINT);
                }
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, "Open lighting", Some(Icon::Light), true).clicked() {
                    open = true;
                }
            });
        });
        if open {
            self.page = Page::Lighting;
        }
    }

    // ---------------------------------------------------------- quick controls --

    fn quick_controls(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick controls", None);
        ui.add_space(10.0);
        let gap = 12.0;
        let w = ((ui.available_width() - gap * 2.0) / 3.0).max(150.0);
        let avg = self.average_fan_rpm();
        let zones = self.snap.leds.len();
        let battery = self
            .snap
            .battery
            .as_ref()
            .and_then(|b| b.capacity)
            .map(|c| format!("{c}%"))
            .unwrap_or_else(|| "\u{2014}".into());
        let on_ac = self.snap.battery.as_ref().map(|b| b.on_ac).unwrap_or(false);
        let mut go: Option<Page> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let lighting_sub = if zones == 1 {
                "1 controllable zone"
            } else {
                "Brightness zones"
            };
            if control_tile(
                ui,
                w,
                Icon::Light,
                "Lighting",
                lighting_sub,
                &format!("{zones} zones"),
                PURPLE,
            )
            .clicked()
            {
                go = Some(Page::Lighting);
            }
            if control_tile(
                ui,
                w,
                Icon::Fan,
                "Fans",
                "Curves & sensors",
                &format!("{avg:.0} RPM"),
                ACCENT_2,
            )
            .clicked()
            {
                go = Some(Page::Fans);
            }
            if control_tile(
                ui,
                w,
                Icon::Battery,
                "Battery care",
                if on_ac { "Connected to AC" } else { "Running on battery" },
                &battery,
                GREEN,
            )
            .clicked()
            {
                go = Some(Page::Battery);
            }
        });
        if let Some(page) = go {
            self.page = page;
        }
    }

    fn average_fan_rpm(&self) -> f32 {
        let fans = &self.live.sensors.fans;
        if fans.is_empty() {
            0.0
        } else {
            fans.iter().map(|f| f.value).sum::<f32>() / fans.len() as f32
        }
    }
}
