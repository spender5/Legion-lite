//! Home dashboard: LOQVerse-style instrument cluster (CPU/GPU dials flanking
//! the RAM core), the sliding power-mode bar, live usage graphs, quick
//! navigation cards and the lighting / GPU-mode summaries.

use crate::app::{App, Page};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Sense, Ui, Vec2};
use legion_core::stats::GpuState;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        self.home_status(ui);
        ui.add_space(12.0);
        self.home_cluster(ui);
        ui.add_space(12.0);
        // LOQVerse puts the GPU working-mode row directly above the thermal
        // mode bar; the card hides itself when the firmware exposes no mux.
        self.gpu_mode_card(ui, true);
        ui.add_space(10.0);
        self.home_mode_bar(ui);
        ui.add_space(16.0);
        self.home_graphs(ui);
        ui.add_space(16.0);
        self.notice(ui);
        self.quick_access(ui);
        ui.add_space(16.0);
        self.home_bottom(ui);
    }

    // ------------------------------------------------------------ status --

    fn home_status(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let model = self.snap.system.model.clone();
        let known = self.snap.profile.is_some();
        let mode = self.mode_label().to_uppercase();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(w * 0.58, 22.0), Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(model).font(FontId::monospace(14.5)).color(MUTED))
                        .wrap_mode(egui::TextWrapMode::Truncate),
                );
            });
            ui.allocate_ui_with_layout(Vec2::new(w * 0.42, 22.0), Layout::right_to_left(Align::Center), |ui| {
                let text = if known {
                    format!("LIVE   /   {mode}")
                } else {
                    "LIVE   /   MODE UNAVAILABLE".to_string()
                };
                ui.add(
                    egui::Label::new(egui::RichText::new(text).font(FontId::monospace(11.5)).color(if known {
                        ac()
                    } else {
                        MUTED
                    }))
                    .wrap_mode(egui::TextWrapMode::Truncate),
                );
            });
        });
    }

    // ----------------------------------------------------------- cluster --

    fn home_cluster(&mut self, ui: &mut Ui) {
        let accent = ac();
        let (spin, kick, prog) = mode_motion(ui.ctx(), self.snap.profile.as_deref());
        let engine = self.engine_frame();
        let eoff = engine.map(|(o, _, _)| o).unwrap_or(Vec2::ZERO);
        let cpu_target = self.live.cpu_pct.clamp(0.0, 100.0);
        let cpu_pct = follow(
            ui.ctx(),
            egui::Id::new("home-cpu-pct"),
            cpu_target / 100.0,
            self.settings.reduced_motion,
        ) * 100.0;
        let cpu_t = self.cpu_temp();
        let cpu_clock = self
            .live
            .cpu_freq
            .map(|f| format!("{f:.2} GHZ"))
            .unwrap_or_else(|| "\u{2014}".into());

        let (gpu_target, gpu_clock, gpu_value) = match &self.live.gpu {
            GpuState::Active(g) => (
                g.util.clamp(0.0, 100.0),
                g.clock_mhz
                    .map(|c| format!("{:.2} GHZ", c / 1000.0))
                    .unwrap_or_else(|| "\u{2014}".into()),
                format!("{:.0}%", g.util.clamp(0.0, 100.0)),
            ),
            GpuState::Asleep => (0.0, "SUSPENDED".into(), "SLEEP".into()),
            GpuState::Unknown => (0.0, "NO DATA".into(), "\u{2014}".into()),
        };
        let gpu_pct = follow(
            ui.ctx(),
            egui::Id::new("home-gpu-pct"),
            gpu_target / 100.0,
            self.settings.reduced_motion,
        ) * 100.0;
        let gpu_t = self.gpu_temp();

        let mem = self.live.mem;
        let mem_pct = mem.map(|m| m.percent()).unwrap_or(0.0);
        let mem_used = mem.map(|m| m.used_gib);
        let mem_total = mem.map(|m| m.total_gib);

        let fans: Vec<f32> = self.live.sensors.fans.iter().map(|f| f.value).collect();
        let fan1 = fans.first().copied();
        let fan2 = fans.get(1).copied().or(fan1);

        let w = ui.available_width();
        let h = (w * 0.335).clamp(286.0, 372.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);

        let cy = rect.top() + h * 0.50;
        let r = (h * 0.34).clamp(84.0, 132.0);
        // Engine-start vibration offsets only the two large dials (<=1.6px,
        // damped); the RAM core, labels layout and values stay put.
        let left_c = Pos2::new(rect.left() + w * 0.205 + kick, cy) + eoff;
        let right_c = Pos2::new(rect.left() + w * 0.795 + kick, cy) + eoff;
        let ram_c = Pos2::new(rect.center().x + kick, cy);
        let s = (r / 150.0).clamp(0.70, 1.05);

        // Connector hairlines between the dials and the RAM core.
        let pill_w = 216.0 * s;
        for (c, side) in [(left_c, 1.0_f32), (right_c, -1.0_f32)] {
            let x0 = c.x + side * r * 1.02;
            let x1 = ram_c.x - side * (pill_w * 0.5 + 8.0);
            p.line_segment(
                [Pos2::new(x0, cy), Pos2::new(x1, cy)],
                egui::Stroke::new(1.0_f32, Color32::from_white_alpha(16)),
            );
            p.circle_filled(Pos2::new(x0, cy), 2.6, Color32::from_gray(103));
        }

        // Engine-start glow pulse behind the two dials (Performance/Custom
        // user switches only); fades out completely when the pulse ends.
        if let Some((_, glow, _)) = engine {
            if glow > 0.01 {
                for c in [left_c, right_c] {
                    radial_glow(&p, c, r * 1.5, alpha(accent, (110.0 * glow) as u8), alpha(accent, 0));
                }
            }
        }

        // CPU / GPU dials.
        lv_dial(
            &p,
            left_c,
            r,
            cpu_pct,
            &format!("{cpu_pct:.0}%"),
            "CPU",
            cpu_t,
            &cpu_clock,
            accent,
        );
        lv_dial(&p, right_c, r, gpu_pct, &gpu_value, "GPU", gpu_t, &gpu_clock, accent);

        // Single light sweep around each outer ring.
        if let Some((_, _, Some((angle, sweep_alpha)))) = engine {
            if sweep_alpha > 0.01 {
                for c in [left_c, right_c] {
                    arc(&p, c, r * 1.10, 2.2, angle, 55.0, alpha(accent, (200.0 * sweep_alpha) as u8));
                }
            }
        }

        // Fan RPM captions under the dials.
        for (c, rpm) in [(left_c, fan1), (right_c, fan2)] {
            let text = rpm
                .filter(|v| *v > 0.0)
                .map(|v| format!("{v:.0} RPM"))
                .unwrap_or_else(|| "FAN \u{2014}".into());
            p.text(
                Pos2::new(c.x, cy + r + 21.0),
                Align2::CENTER_CENTER,
                text,
                FontId::monospace(12.0),
                MUTED,
            );
        }

        // RAM core: three rotating Legion arcs, label, pill bar, capacity.
        let arc_c = Pos2::new(ram_c.x, cy - 76.0 * s);
        for i in 0..3 {
            let start = i as f32 * std::f32::consts::TAU / 3.0 - 0.47 + spin;
            let steps = 24;
            let pts: Vec<Pos2> = (0..=steps)
                .map(|n| {
                    let a = start + 1.93 * n as f32 / steps as f32;
                    arc_c + Vec2::angled(a) * (18.0 * s)
                })
                .collect();
            p.add(egui::Shape::line(pts, egui::Stroke::new(6.5 * s, accent)));
        }
        // Expanding pulse emitted from the ring on every mode switch.
        let pp = (prog * 1.7).clamp(0.0, 1.0);
        if pp < 0.999 {
            let pa = ((1.0 - pp) * 160.0) as u8;
            p.circle_stroke(arc_c, 18.0 + pp * 72.0, egui::Stroke::new(2.2_f32, alpha(accent, pa)));
            p.circle_stroke(
                arc_c,
                12.0 + pp * 46.0,
                egui::Stroke::new(1.2_f32, alpha(accent, (pa as f32 * 0.55) as u8)),
            );
        }
        p.text(
            Pos2::new(ram_c.x, cy - 30.0 * s),
            Align2::CENTER_CENTER,
            format!("RAM {mem_pct:.0}%"),
            FontId::monospace((22.0 * s).clamp(14.0, 20.0)),
            TEXT,
        );
        let bar = egui::Rect::from_center_size(Pos2::new(ram_c.x, cy + 4.0 * s), Vec2::new(pill_w, 24.0 * s));
        p.rect(
            bar,
            egui::CornerRadius::same((12.0 * s) as u8),
            Color32::from_black_alpha(155),
            egui::Stroke::new(1.0_f32, MUTED),
            egui::StrokeKind::Inside,
        );
        if mem_pct > 0.0 {
            let mut fill = bar.shrink(4.0 * s);
            fill.max.x = fill.left() + fill.width() * (mem_pct / 100.0).clamp(0.0, 1.0);
            p.rect_filled(fill, egui::CornerRadius::same((9.0 * s) as u8), Color32::from_gray(193));
        }
        let gib = match (mem_used, mem_total) {
            (Some(u), Some(t)) => format!("{u:.1} / {t:.1} GiB"),
            _ => "\u{2014} GiB".to_string(),
        };
        p.text(
            Pos2::new(ram_c.x, cy + 30.0 * s),
            Align2::CENTER_CENTER,
            gib,
            FontId::monospace((13.0 * s).clamp(10.0, 13.0)),
            MUTED,
        );
    }

    // -------------------------------------------------------- mode bar --

    fn home_mode_bar(&mut self, ui: &mut Ui) {
        let options: Vec<(String, String)> = self
            .profile_choices()
            .into_iter()
            .map(|raw| (raw.clone(), pretty_mode(&raw)))
            .collect();
        let current = self.snap.profile.clone();
        if let Some(raw) = segmented_select(ui, ui.available_width(), &options, current.as_deref()) {
            self.ask_profile(raw);
        }
    }

    // ---------------------------------------------------------- graphs --

    fn home_graphs(&self, ui: &mut Ui) {
        let accent = ac();
        let cpu_now = format!("{:.0}%", self.live.cpu_pct.clamp(0.0, 100.0));
        let gpu_now = match &self.live.gpu {
            GpuState::Active(g) => format!("{:.0}%", g.util.clamp(0.0, 100.0)),
            GpuState::Asleep => "SLEEP".into(),
            GpuState::Unknown => "\u{2014}".into(),
        };
        ui.columns(2, |cols| {
            history_graph(&mut cols[0], &self.live.cpu_hist, accent, "CPU usage / 90 s", &cpu_now);
            history_graph(&mut cols[1], &self.live.gpu_hist, accent, "GPU usage / 90 s", &gpu_now);
        });
    }

    // ---------------------------------------------------- quick access --

    fn quick_access(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick Access", None);
        ui.add_space(12.0);
        let gap = 12.0;
        let w = ((ui.available_width() - gap * 3.0) / 4.0).max(150.0);
        let accent = ac();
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
                        "On battery".to_string()
                    },
                ),
                None => ("--".into(), "No battery data".to_string()),
            },
            None => ("--".into(), "No battery detected".to_string()),
        };
        let mut go: Option<Page> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if feature_card(ui, w, Icon::Gauge, "Performance", &format!("{mode} mode"), accent).clicked() {
                go = Some(Page::Performance);
            }
            let fans_sub = if avg > 0.0 {
                format!("{avg:.0} RPM average")
            } else {
                "Curves and sensors".to_string()
            };
            if feature_card(ui, w, Icon::Fan, "Fans", &fans_sub, accent).clicked() {
                go = Some(Page::Fans);
            }
            let zones_sub = match zones {
                0 => "No LED zones".to_string(),
                1 => "1 brightness zone".to_string(),
                n => format!("{n} brightness zones"),
            };
            if feature_card(ui, w, Icon::Light, "Keyboard", &zones_sub, accent).clicked() {
                go = Some(Page::Keyboard);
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

    // ---------------------------------------------------------- bottom --

    fn home_bottom(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        if lighting_theme_button(ui, w).clicked() {
            self.page = Page::Keyboard;
        }
        ui.add_space(10.0);
        // LOQVerse home footer: system power / adapter state, real readings.
        let mut footer = String::new();
        if let Some(watts) = self.live.cpu_watts {
            footer.push_str(&format!("CPU package {watts:.1} W"));
        }
        if let GpuState::Active(g) = &self.live.gpu {
            if let Some(p) = g.power_w {
                if !footer.is_empty() {
                    footer.push_str("   /   ");
                }
                footer.push_str(&format!("GPU {p:.1} W"));
            }
        }
        if footer.is_empty() {
            footer = match &self.snap.battery {
                Some(b) if b.on_ac => "AC connected".into(),
                Some(_) => "On battery".into(),
                None => "Power unavailable".into(),
            };
        } else {
            let ac = match &self.snap.battery {
                Some(b) if b.on_ac => "   /   AC connected",
                Some(_) => "   /   On battery",
                None => "",
            };
            footer.push_str(ac);
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(footer).font(FontId::monospace(11.5)).color(MUTED));
        });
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
