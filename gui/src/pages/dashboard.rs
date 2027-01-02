//! Dashboard page (LOQVerse `panels.rs` Dashboard + `power.rs` table):
//! detailed per-component tiles, the graphics card, mode controls and a
//! session power-sensor table. Every value is live Linux data; unmetered
//! sensors show a dash.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, FontId, Layout, RichText, Ui, Vec2};
use legion_core::stats::GpuState;

fn dash_temp(t: Option<f32>) -> String {
    t.map(fmt_temp).unwrap_or_else(|| "\u{2014}".into())
}

fn dash_w(v: Option<f32>) -> String {
    v.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "\u{2014}".into())
}

impl App {
    pub(crate) fn page_dashboard(&mut self, ui: &mut Ui) {
        page_title(ui, "Dashboard", "Detailed live readings for every component");
        ui.add_space(10.0);
        self.dash_tiles(ui);
        ui.add_space(14.0);
        self.dash_graphics(ui);
        ui.add_space(14.0);
        self.gpu_mode_card(ui, false);
        ui.add_space(14.0);
        self.dash_power_table(ui);
    }

    fn dash_tiles(&mut self, ui: &mut Ui) {
        let cpu_pct = self.live.cpu_pct.clamp(0.0, 100.0);
        let cpu_clock = self
            .live
            .cpu_freq
            .map(|f| format!("{:.0} MHz", f * 1000.0))
            .unwrap_or_else(|| "\u{2014}".into());
        let fans: Vec<f32> = self.live.sensors.fans.iter().map(|f| f.value).collect();
        let fan_text = |i: usize| {
            fans.get(i).map(|v| format!("{v:.0} rpm")).unwrap_or_else(|| "\u{2014}".into())
        };
        let (gpu_pct, gpu_clock, gpu_state) = match &self.live.gpu {
            GpuState::Active(g) => (
                g.util.clamp(0.0, 100.0),
                g.clock_mhz.map(|c| format!("{c:.0} MHz")).unwrap_or_else(|| "\u{2014}".into()),
                g.pstate.clone().unwrap_or_else(|| "\u{2014}".into()),
            ),
            GpuState::Asleep => (0.0, "Sleeping".into(), "Suspended".into()),
            GpuState::Unknown => (0.0, "\u{2014}".into(), "\u{2014}".into()),
        };
        let gpu_temp_v = match &self.live.gpu {
            GpuState::Active(g) => g.temp_c.or_else(|| self.gpu_temp()),
            _ => self.gpu_temp(),
        };
        let gpu_power = match &self.live.gpu {
            GpuState::Active(g) => g.power_w,
            _ => None,
        };
        let vram = match &self.live.gpu {
            GpuState::Active(g) => match (g.mem_used_mib, g.mem_total_mib) {
                (Some(u), Some(t)) => {
                    let pct = if t > 0.0 { u / t * 100.0 } else { 0.0 };
                    format!("{pct:.1}%")
                }
                _ => "\u{2014}".into(),
            },
            _ => "\u{2014}".into(),
        };
        let bat = self.snap.battery.clone();
        let bat_pct = bat.as_ref().and_then(|b| b.capacity).unwrap_or(0);
        let bat_temp = bat.as_ref().and_then(|b| b.temp_c);
        let bat_flow = bat.as_ref().and_then(|b| b.flow_w());
        let bat_input = match &bat {
            Some(b) if b.on_ac => "AC connected".to_string(),
            Some(_) => "On battery".to_string(),
            None => "\u{2014}".into(),
        };
        let mem = self.live.mem;
        let mem_pct = mem.map(|m| m.percent()).unwrap_or(0.0);

        ui.columns(4, |cols| {
            // CPU
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "CPU", None);
                ui.add_space(8.0);
                big_pct(ui, cpu_pct, "Utilization");
                kv_row(ui, "Clock", &cpu_clock);
                kv_row(ui, "Fan 1", &fan_text(0));
                kv_row(ui, "Core", &dash_temp(self.cpu_temp()));
                kv_row(ui, "Power", &dash_w(self.live.cpu_watts));
            });
            // GPU
            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "GPU", None);
                ui.add_space(8.0);
                big_pct(ui, gpu_pct, "Utilization");
                kv_row(ui, "Clock", &gpu_clock);
                kv_row(ui, "Fan 2", &fan_text(1));
                kv_row(ui, "Core", &dash_temp(gpu_temp_v));
                kv_row(ui, "Power", &dash_w(gpu_power));
                kv_row(ui, "VRAM", &vram);
                kv_row(ui, "State", &gpu_state);
            });
            // BOARD (battery + board identity)
            card_frame().show(&mut cols[2], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Board", None);
                ui.add_space(8.0);
                big_pct(ui, bat_pct as f32, "Battery charge");
                kv_row(ui, "Battery", &bat.as_ref().map(|b| b.name.clone()).unwrap_or_else(|| "\u{2014}".into()));
                kv_row(ui, "Temperature", &dash_temp(bat_temp));
                kv_row(ui, "Flow", &bat_flow.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "\u{2014}".into()));
                kv_row(ui, "Input", &bat_input);
            });
            // RAM
            card_frame().show(&mut cols[3], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "RAM", None);
                ui.add_space(8.0);
                big_pct(ui, mem_pct, "Utilization");
                let (used, total, avail, swap) = match mem {
                    Some(m) => (
                        format!("{:.1} GiB", m.used_gib),
                        format!("{:.1} GiB", m.total_gib),
                        format!("{:.1} GiB", m.available_gib()),
                        match (m.swap_used_gib, m.swap_total_gib) {
                            (Some(u), Some(t)) => format!("{u:.1} / {t:.1} GiB"),
                            _ => "\u{2014}".into(),
                        },
                    ),
                    None => ("\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into()),
                };
                kv_row(ui, "Used", &used);
                kv_row(ui, "Total", &total);
                kv_row(ui, "Available", &avail);
                kv_row(ui, "Swap", &swap);
            });
        });
    }

    fn dash_graphics(&mut self, ui: &mut Ui) {
        let gpu_name = match &self.live.gpu {
            GpuState::Active(g) => g.name.clone(),
            _ => None,
        }
        .or_else(|| {
            self.snap.gpu_info.as_ref().and_then(|g| {
                g.device.as_ref().map(|d| format!("{} (PCI {})", g.vendor, d))
            })
        })
        .or_else(|| self.snap.gpu_info.as_ref().map(|g| g.vendor.clone()))
        .unwrap_or_else(|| "No discrete GPU detected".into());
        let (pstate, vram, temp, power, clock) = match &self.live.gpu {
            GpuState::Active(g) => (
                g.pstate.clone().unwrap_or_else(|| "\u{2014}".into()),
                match (g.mem_used_mib, g.mem_total_mib) {
                    (Some(u), Some(t)) => format!("{:.1} / {:.1} GiB", u / 1024.0, t / 1024.0),
                    _ => "\u{2014}".into(),
                },
                dash_temp(g.temp_c),
                dash_w(g.power_w),
                g.clock_mhz.map(|c| format!("{c:.0} MHz")).unwrap_or_else(|| "\u{2014}".into()),
            ),
            GpuState::Asleep => (
                "Suspended (runtime PM)".into(),
                "\u{2014}".into(),
                "\u{2014}".into(),
                "\u{2014}".into(),
                "Sleeping".into(),
            ),
            GpuState::Unknown => ("\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into()),
        };
        let mut monitor = self.settings.monitor_gpu;
        let mut monitor_changed = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Graphics", None);
            ui.add_space(8.0);
            ui.add(egui::Label::new(RichText::new(&gpu_name).font(font_semibold(15.0)).color(TEXT)));
            ui.add_space(6.0);
            kv_row(ui, "Performance state", &pstate);
            kv_row(ui, "Dedicated memory", &vram);
            kv_row(ui, "Core temperature", &temp);
            kv_row(ui, "Power draw", &power);
            kv_row(ui, "Graphics clock", &clock);
            ui.add_space(8.0);
            if let Some(v) = toggle_row(
                ui,
                "Monitor NVIDIA GPU",
                "Polls nvidia-smi for live readings. A sleeping GPU is never woken; turn this off to stop polling entirely.",
                monitor,
                true,
                false,
            ) {
                monitor = v;
                monitor_changed = true;
            }
            ui.add_space(6.0);
            label_wrapped(
                ui,
                if self.settings.monitor_gpu {
                    "GPU polling pauses while the window is minimized. Clock offsets are not exposed by the Linux driver, so overclocking sliders are not offered."
                } else {
                    "NVIDIA monitoring is off: the GPU gauge stays dark and nothing polls the discrete GPU."
                },
                10.5,
                FAINT,
            );
        });

        if monitor_changed {
            self.settings.monitor_gpu = monitor;
            self.save_settings();
            self.toast(
                if monitor { "NVIDIA GPU monitoring on" } else { "NVIDIA GPU monitoring off" },
                ToastKind::Info,
            );
        }
    }

    fn dash_power_table(&mut self, ui: &mut Ui) {
        let rows = self.live.power_stats.clone();
        let mut reset = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Power sensors", None);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                label_wrapped(
                    ui,
                    "Watts recorded this session. Sensors can overlap (integrated graphics may already be inside CPU package power); do not sum the rows.",
                    10.5,
                    FAINT,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "Reset statistics", None, true).clicked() {
                        reset = true;
                    }
                });
            });
            ui.add_space(8.0);
            if rows.is_empty() {
                label(ui, "Waiting for sensor readings\u{2026}", 11.5, MUTED);
                return;
            }
            // Header (Now / Min / Max / Avg).
            let fmt = |v: Option<f32>| v.map(|x| format!("{x:.1}")).unwrap_or_else(|| "\u{2014}".into());
            power_line(ui, "Sensor", "Now", "Min", "Max", "Avg", true);
            for r in &rows {
                power_line(
                    ui,
                    &r.label,
                    &fmt(r.current),
                    &fmt(Some(r.low)),
                    &fmt(Some(r.high)),
                    &fmt(r.avg()),
                    false,
                );
            }
            ui.add_space(6.0);
            label(
                ui,
                "Positive battery flow means charging, negative means discharging.",
                10.5,
                FAINT,
            );
        });
        if reset {
            self.live.power_stats.clear();
            self.live.bat_flow_min = None;
            self.live.bat_flow_max = None;
            self.toast("Power statistics reset", ToastKind::Info);
        }
    }
}

fn big_pct(ui: &mut Ui, pct: f32, caption: &str) {
    ui.add(
        egui::Label::new(RichText::new(format!("{pct:.1} %")).font(FontId::monospace(26.0)).color(TEXT))
            .wrap_mode(egui::TextWrapMode::Truncate),
    );
    label(ui, caption, 10.5, MUTED);
    ui.add_space(2.0);
    bar(ui, 3.0, (pct / 100.0).clamp(0.0, 1.0), ac());
    ui.add_space(8.0);
}

fn power_line(ui: &mut Ui, name: &str, now: &str, min: &str, max: &str, avg: &str, head: bool) {
    let color = |v: &str, first: bool| {
        if head || v == "\u{2014}" {
            MUTED
        } else if first {
            ac()
        } else {
            TEXT
        }
    };
    let w = ui.available_width();
    let col = (w * 0.13).clamp(64.0, 120.0);
    let left = (w - col * 4.0).max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), egui::Sense::hover());
    let p = ui.painter();
    paint_text_truncated(p, egui::Pos2::new(rect.left(), rect.center().y), egui::Align2::LEFT_CENTER, name, FontId::proportional(12.0), if head { MUTED } else { TEXT_SOFT }, left - 8.0);
    for (i, (v, first)) in [now, min, max, avg].into_iter().zip([true, false, false, false]).enumerate() {
        p.text(
            egui::Pos2::new(rect.left() + left + col * (i as f32 + 1.0) - 4.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            v,
            FontId::monospace(12.0),
            color(v, first),
        );
    }
    p.hline(rect.x_range(), rect.bottom(), egui::Stroke::new(1.0_f32, BORDER_SOFT));
}
