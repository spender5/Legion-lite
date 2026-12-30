//! Dashboard: Legion Space-style home banner, quick access cards, live CPU /
//! RAM / GPU telemetry, the power-mode selector and lighting / GPU summaries.

use crate::app::{App, Page};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{Align, Align2, Color32, Layout, Sense, Ui, Vec2};
use legion_core::stats::GpuState;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        self.hero(ui);
        ui.add_space(14.0);
        self.notice(ui);
        self.quick_access(ui);
        ui.add_space(16.0);
        self.frequently_used(ui);
    }

    // ----------------------------------------------------------------- hero --

    fn hero(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 160.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        hero_stripes(&p, rect);
        hex_badge(&p, rect.center(), 68.0, alpha(ACCENT, 22), alpha(ACCENT_2, 70));
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Welcome To Legion Lite",
            font_bold((rect.width() * 0.034).clamp(24.0, 34.0)),
            Color32::WHITE,
        );
    }

    // ----------------------------------------------------------- quick access --

    fn quick_access(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick Access", None);
        ui.add_space(24.0);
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
            if feature_card(ui, w, Icon::Light, "Lighting", &zones_sub, ACCENT).clicked() {
                go = Some(Page::Lighting);
            }
            if feature_card(
                ui,
                w,
                Icon::Battery,
                "Battery care",
                &format!("{bat} \u{b7} {bat_sub}"),
                ACCENT,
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

    // -------------------------------------------------------- frequently used --

    fn frequently_used(&mut self, ui: &mut Ui) {
        let cpu_pct = self.live.cpu_pct.clamp(0.0, 100.0);
        let cpu_clock = self
            .live
            .cpu_freq
            .map(|f| format!("{f:.2} GHZ"))
            .unwrap_or_else(|| "\u{2014}".into());
        let cpu_t = self.cpu_temp();
        let gpu_t = self.gpu_temp();
        let avg_fan = self.average_fan_rpm();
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
        let mem_avail = mem.map(|m| format!("{:.1} GB free", m.available_gib())).unwrap_or_default();
        let temp_fan = |t: Option<f32>| {
            let t = t.map(|t| format!("{t:.0}\u{b0}C")).unwrap_or_else(|| "--".into());
            if avg_fan > 0.0 {
                format!("{t}  \u{b7}  {avg_fan:.0} RPM")
            } else {
                t
            }
        };
        let cpu_line = temp_fan(cpu_t);
        let gpu_line = temp_fan(gpu_t);
        let _ = gpu_value;
        let choices = self.profile_choices();
        let current = self.snap.profile.clone();
        let options: Vec<(String, String)> = choices
            .iter()
            .map(|raw| {
                let name = if raw == "balanced" {
                    "Balance".into()
                } else {
                    pretty_mode(raw)
                };
                (raw.clone(), name)
            })
            .collect();
        let mut pick: Option<String> = None;
        let mut open_lighting = false;

        section_header(ui, "Frequently Used", None);
        ui.add_space(8.0);
        let side = 240.0;
        let left = (ui.available_width() - side - 14.0).max(480.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            ui.allocate_ui_with_layout(Vec2::new(left, 170.0), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(left);
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let w = (ui.available_width() - 16.0) / 3.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for dial in [
                            MiniDial {
                                pct: cpu_pct,
                                label: "CPU",
                                line1: &cpu_clock,
                                line2: &cpu_line,
                            },
                            MiniDial {
                                pct: mem_pct,
                                label: "RAM",
                                line1: &mem_used,
                                line2: &mem_avail,
                            },
                            MiniDial {
                                pct: gpu_pct,
                                label: "GPU",
                                line1: &gpu_clock,
                                line2: &gpu_line,
                            },
                        ] {
                            mini_hex(ui, w, &dial);
                        }
                    });
                    ui.add_space(10.0);
                    pick = segmented_select(ui, ui.available_width(), &options, current.as_deref());
                });
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                open_lighting = lighting_theme_button(ui, ui.available_width()).clicked();
                ui.add_space(8.0);
                self.gpu_mode_card(ui, true);
            });
        });

        if let Some(raw) = pick {
            self.ask_profile(raw);
        }
        if open_lighting {
            self.page = Page::Lighting;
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
