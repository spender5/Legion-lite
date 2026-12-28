//! Dashboard: hero banner, quick access, live telemetry and quick controls.

use crate::app::{App, Page};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use legion_core::geom::hex_path;
use legion_core::stats::GpuState;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        self.hero(ui);
        ui.add_space(14.0);
        self.notice(ui);
        self.quick_access(ui);
        ui.add_space(16.0);
        self.metrics(ui);
        ui.add_space(16.0);
        self.profile_bar(ui);
        ui.add_space(16.0);
        self.quick_controls(ui);
    }

    // ----------------------------------------------------------------- hero --

    fn hero(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 132.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        let accent = mode_color(self.snap.profile.as_deref());

        // Dark, slightly tinted base. The stripes are only a texture on top of
        // this, so the headline stays high-contrast at every window size.
        p.rect_filled(rect, rad(RADIUS), mix(CARD, accent, 0.04));
        hero_stripes(&p, rect, accent);
        radial_glow(
            &p,
            Pos2::new(rect.right() - 88.0, rect.center().y),
            132.0,
            mix(CARD, accent, 0.17),
            mix(CARD, accent, 0.04),
        );
        p.rect_stroke(rect, rad(RADIUS), Stroke::new(1.0_f32, alpha(accent, 45)), StrokeKind::Inside);
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)),
            rad(2),
            alpha(accent, 110),
        );

        // Watermark emblem.
        let wm = Pos2::new(rect.center().x, rect.center().y);
        for (r, a) in [(68.0_f32, 11_u8), (54.0, 10), (40.0, 9)] {
            p.add(egui::Shape::line(
                hex_path(wm.x, wm.y, r, 1.0)
                    .into_iter()
                    .map(|(x, y)| Pos2::new(x, y))
                    .collect(),
                Stroke::new(1.2_f32, alpha(accent, a)),
            ));
        }

        let text_limit = (rect.width() - 250.0).max(180.0);
        paint_text_truncated(
            &p,
            Pos2::new(rect.left() + 30.0, rect.top() + 36.0),
            Align2::LEFT_CENTER,
            "Legion Lite",
            font_bold(26.0),
            TEXT,
            text_limit,
        );
        let driver = if self.snap.module_loaded {
            "driver active"
        } else {
            "driver not loaded"
        };
        paint_text_truncated(
            &p,
            Pos2::new(rect.left() + 30.0, rect.top() + 62.0),
            Align2::LEFT_CENTER,
            &format!("{} · {}", self.snap.system.model, driver),
            FontId::proportional(12.5),
            TEXT_SOFT,
            text_limit,
        );

        // Live chips along the bottom, stopping before the temperature ring.
        let mut chip_x = rect.left() + 30.0;
        let y = rect.bottom() - 24.0;
        let chip_limit = rect.right() - 185.0;
        let mode_accent = mode_color(self.snap.profile.as_deref());
        chip_x += hero_chip(&p, chip_x, y, &self.mode_label(), mode_accent, Some(Icon::Gauge));
        if let Some(t) = self.cpu_temp() {
            if chip_x < chip_limit {
                chip_x += hero_chip(&p, chip_x, y, &format!("CPU {t:.0}\u{b0}C"), temp_color(t), Some(Icon::Temp));
            }
        }
        let avg_fan = self.average_fan_rpm();
        if avg_fan > 0.0 && chip_x < chip_limit {
            chip_x += hero_chip(&p, chip_x, y, &format!("Fans {avg_fan:.0} RPM"), ACCENT_2, Some(Icon::Fan));
        }
        if chip_x < chip_limit {
            if let Some(b) = &self.snap.battery {
                if let Some(cap) = b.capacity {
                    hero_chip(
                        &p,
                        chip_x,
                        y,
                        &format!("{cap}%{}", if b.on_ac { " · AC" } else { "" }),
                        if cap <= 20 { RED } else { GREEN },
                        Some(Icon::Battery),
                    );
                }
            }
        }

        // Temperature ring on the right.
        let c = Pos2::new(rect.right() - 88.0, rect.center().y);
        let radius = 44.0;
        p.circle_filled(c, radius - 7.0, alpha(Color32::BLACK, 60));
        p.circle_stroke(c, radius, Stroke::new(7.0_f32, alpha(Color32::WHITE, 22)));
        let temp = self.cpu_temp().unwrap_or(0.0);
        let color = if temp > 0.0 { temp_color(temp) } else { MUTED };
        let sweep = (temp / 100.0).clamp(0.0, 1.0) * 360.0;
        if sweep > 0.5 {
            arc_glow(&p, c, radius, 7.0, -90.0, sweep, color);
            arc_gradient(&p, c, radius, 7.0, -90.0, sweep, color, lighten(color, 0.35));
        }
        p.text(
            Pos2::new(c.x, c.y - 6.0),
            Align2::CENTER_CENTER,
            if temp > 0.0 { format!("{temp:.0}\u{b0}") } else { "--".into() },
            font_bold(22.0),
            TEXT,
        );
        p.text(
            Pos2::new(c.x, c.y + 16.0),
            Align2::CENTER_CENTER,
            "CPU TEMP",
            font_semibold(8.0),
            MUTED,
        );
    }

    // ----------------------------------------------------------- quick access --

    fn quick_access(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick Access", None);
        ui.add_space(12.0);
        let w = ((ui.available_width() - 36.0) / 4.0).max(150.0);
        let avg = self.average_fan_rpm();
        let temp = self
            .cpu_temp()
            .map(|t| format!("{t:.0}\u{b0}"))
            .unwrap_or_else(|| "--".into());
        let mode = self.mode_label();
        let zones = self.snap.leds.len();
        let (bat_metric, bat_label) = match &self.snap.battery {
            Some(b) => match b.capacity {
                Some(cap) => (
                    format!("{cap}%"),
                    if b.on_ac {
                        "ON AC".to_string()
                    } else {
                        "ON BATTERY".to_string()
                    },
                ),
                None => ("--".into(), "NO BATTERY".into()),
            },
            None => ("--".into(), "NO BATTERY".into()),
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            self.quick_access_card(
                ui,
                w,
                Icon::Gauge,
                "Performance",
                &format!("{mode} mode"),
                &temp,
                "CPU TEMP",
                ACCENT,
                Some(Page::Performance),
            );
            self.quick_access_card(
                ui,
                w,
                Icon::Fan,
                "Fans",
                "Curves and sensors",
                &if avg >= 1000.0 {
                    format!("{:.1}k", avg / 1000.0)
                } else {
                    format!("{avg:.0}")
                },
                "RPM",
                ACCENT_2,
                Some(Page::Fans),
            );
            self.quick_access_card(
                ui,
                w,
                Icon::Light,
                "Lighting",
                "Keyboard and chassis",
                &format!("{zones}"),
                "LED ZONES",
                PURPLE,
                Some(Page::Lighting),
            );
            self.quick_access_card(
                ui,
                w,
                Icon::Battery,
                "Battery care",
                "Charge and health",
                &bat_metric,
                &bat_label,
                GREEN,
                Some(Page::Battery),
            );
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn quick_access_card(
        &mut self,
        ui: &mut Ui,
        w: f32,
        icon_: Icon,
        title: &str,
        sub: &str,
        metric: &str,
        metric_label: &str,
        accent: Color32,
        page: Option<Page>,
    ) -> Response {
        let r = quick_card(ui, w, icon_, title, sub, metric, metric_label, true, accent);
        if let Some(p) = page {
            if r.clicked() {
                self.page = p;
            }
        }
        r
    }

    // ----------------------------------------------------------------- metrics --

    fn metrics(&mut self, ui: &mut Ui) {
        section_header(ui, "Live telemetry", Some("updates every second"));
        ui.add_space(12.0);
        let w = ((ui.available_width() - 20.0) / 3.0).max(180.0);
        let avg_fan = self.average_fan_rpm();
        let fan_text = if avg_fan > 0.0 {
            format!("{avg_fan:.0} RPM")
        } else {
            "unavailable".into()
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;

            let cpu = self.live.cpu_pct.clamp(0.0, 100.0);
            let freq = self
                .live
                .cpu_freq
                .map(|f| format!("{f:.2} GHz"))
                .unwrap_or_else(|| "\u{2014}".into());
            let temp = self
                .cpu_temp()
                .map(|t| format!("{t:.0}\u{b0}C"))
                .unwrap_or_else(|| "\u{2014}".into());
            telemetry_card(
                ui,
                w,
                "CPU",
                cpu,
                load_color(cpu),
                Icon::Cpu,
                &self.live.cpu_hist,
                [("CLOCK", freq), ("TEMP", temp), ("FAN", fan_text.clone())],
            );

            let mem = self.live.mem;
            let mem_pct = mem.map(|m| m.percent()).unwrap_or(0.0);
            let (used, total, free) = match mem {
                Some(m) => (
                    format!("{:.1} GB", m.used_gib),
                    format!("{:.1} GB", m.total_gib),
                    format!("{:.1} GB", m.available_gib()),
                ),
                None => ("\u{2014}".into(), "\u{2014}".into(), "\u{2014}".into()),
            };
            telemetry_card(
                ui,
                w,
                "Memory",
                mem_pct,
                ACCENT_2,
                Icon::Memory,
                &self.live.mem_hist,
                [("USED", used), ("AVAILABLE", free), ("TOTAL", total)],
            );

            let (gpu, gpu_clock, gpu_temp) = match &self.live.gpu {
                GpuState::Active(g) => (
                    g.util,
                    g.clock_mhz
                        .map(|c| format!("{c:.0} MHz"))
                        .unwrap_or_else(|| "\u{2014}".into()),
                    self.gpu_temp()
                        .map(|t| format!("{t:.0}\u{b0}C"))
                        .unwrap_or_else(|| "\u{2014}".into()),
                ),
                GpuState::Asleep => (0.0, "Suspended".into(), "\u{2014}".into()),
                GpuState::Unknown => (0.0, "\u{2014}".into(), "\u{2014}".into()),
            };
            telemetry_card(
                ui,
                w,
                "GPU",
                gpu,
                load_color(gpu),
                Icon::Gpu,
                &self.live.gpu_hist,
                [("CLOCK", gpu_clock), ("TEMP", gpu_temp), ("FAN", fan_text)],
            );
        });
    }

    // -------------------------------------------------------------- profile --

    fn profile_bar(&mut self, ui: &mut Ui) {
        let mut choices = self.snap.choices.clone();
        if choices.is_empty() {
            if let Some(p) = &self.snap.profile {
                choices.push(p.clone());
            }
        }
        let current = self.snap.profile.clone();
        let mut pick: Option<String> = None;

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::symmetric(16, 14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 15.0), Sense::hover());
                    ui.painter().rect_filled(rect, rad(2), mode_color(current.as_deref()));
                    ui.add_space(1.0);
                    ui.add(egui::Label::new(
                        RichText::new("Power mode").font(font_semibold(13.5)).color(TEXT),
                    ));
                    ui.add_space(4.0);
                    label(ui, "applies instantly", 10.5, FAINT);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Sliders, 26.0, "Open fan settings").clicked() {
                            self.page = Page::Fans;
                        }
                        ui.add_space(2.0);
                        label(ui, "Fn+Q cycles", 10.5, FAINT);
                    });
                });
                ui.add_space(10.0);

                if choices.is_empty() {
                    label(ui, "No platform profiles are exposed by this driver.", 11.5, MUTED);
                    return;
                }

                let n = choices.len() as f32;
                let gap = 8.0;
                let tile_w = ((ui.available_width() - (n - 1.0) * gap - 3.0) / n).clamp(96.0, 340.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for raw in &choices {
                        let selected = current.as_deref() == Some(raw.as_str());
                        let accent = mode_color(Some(raw.as_str()));
                        if profile_tile(
                            ui,
                            tile_w,
                            &pretty_mode(raw),
                            mode_desc(raw),
                            selected,
                            accent,
                            mode_icon(raw),
                        )
                        .clicked()
                            && !selected
                        {
                            pick = Some(raw.clone());
                        }
                    }
                });
            });

        if let Some(raw) = pick {
            self.ask_profile(raw);
        }
    }

    // ---------------------------------------------------------- quick controls --

    fn quick_controls(&mut self, ui: &mut Ui) {
        section_header(ui, "Quick controls", None);
        ui.add_space(10.0);
        let w = ((ui.available_width() - 24.0) / 3.0).max(150.0);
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
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let lighting_sub = if zones == 1 { "1 zone" } else { "Keyboard and chassis" };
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
                self.page = Page::Lighting;
            }
            if control_tile(
                ui,
                w,
                Icon::Fan,
                "Fans",
                "Curves and live sensors",
                &format!("{avg:.0} RPM"),
                ACCENT_2,
            )
            .clicked()
            {
                self.page = Page::Fans;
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
                self.page = Page::Battery;
            }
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

// ---------------------------------------------------------------- helpers --

/// Small glyph shown at the right edge of each power-mode tile.
fn mode_icon(raw: &str) -> Icon {
    match raw {
        "low-power" | "quiet" => Icon::Moon,
        "balanced" | "balanced-performance" => Icon::Waves,
        "performance" => Icon::Rocket,
        "max-power" => Icon::Bolt,
        "custom" => Icon::Sliders,
        _ => Icon::Gauge,
    }
}

/// One telemetry card: header with a hex icon badge and the live percentage,
/// a sparkline of the recent history, then three labelled values.
#[allow(clippy::too_many_arguments)]
fn telemetry_card(
    ui: &mut Ui,
    width: f32,
    title: &str,
    pct: f32,
    color: Color32,
    icon: Icon,
    hist: &std::collections::VecDeque<f32>,
    stats: [(&str, String); 3],
) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
        .corner_radius(rad(RADIUS))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width((width - 32.0).max(150.0));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 9.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    let p = ui.painter();
                    hex_badge(p, r.center(), 13.0, mix(CARD, color, 0.18), mix(CARD, color, 0.72));
                    draw_icon(p, icon, r.center(), 6.2, color);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add(egui::Label::new(RichText::new(title).font(font_semibold(13.5)).color(TEXT)));
                        label(ui, "UTILISATION", 8.0, FAINT);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(egui::Label::new(
                            RichText::new(percent(pct)).font(font_bold(20.0)).color(color),
                        ));
                    });
                });
                ui.add_space(10.0);

                let (plot, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(plot, rad(8), BG);
                p.rect_stroke(plot, rad(8), Stroke::new(1.0_f32, BORDER_SOFT), StrokeKind::Inside);
                for i in 1..3 {
                    let y = plot.top() + plot.height() * i as f32 / 3.0;
                    p.line_segment(
                        [Pos2::new(plot.left() + 7.0, y), Pos2::new(plot.right() - 7.0, y)],
                        Stroke::new(1.0_f32, mix(BG, BORDER_SOFT, 0.55)),
                    );
                }
                sparkline(p, plot.shrink2(Vec2::new(7.0, 6.0)), hist, 100.0, color);

                ui.add_space(10.0);
                let col_w = ui.available_width() / 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (name, value) in stats {
                        ui.allocate_ui_with_layout(Vec2::new(col_w, 30.0), Layout::top_down(Align::LEFT), |ui| {
                            ui.set_width(col_w);
                            ui.spacing_mut().item_spacing.y = 1.0;
                            label(ui, name, 8.0, FAINT);
                            label(ui, value, 12.0, TEXT_SOFT);
                        });
                    }
                });
            });
        });
}

/// Draws a small translucent pill and returns the horizontal space it used.
fn hero_chip(p: &egui::Painter, x: f32, y: f32, text: &str, color: Color32, icon: Option<Icon>) -> f32 {
    let font = FontId::proportional(11.0);
    let text_w = p.layout_no_wrap(text.to_string(), font.clone(), color).size().x;
    let icon_w = if icon.is_some() { 18.0 } else { 0.0 };
    let w = text_w + 22.0 + icon_w;
    let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 24.0));
    p.rect_filled(rect, rad(255), alpha(color, 26));
    p.rect_stroke(
        rect,
        rad(255),
        Stroke::new(1.0_f32, alpha(color, 70)),
        egui::StrokeKind::Inside,
    );
    let mut tx = x + 11.0;
    if let Some(i) = icon {
        draw_icon(p, i, Pos2::new(tx + 3.0, y + 12.0), 5.0, color);
        tx += 18.0;
    }
    paint_text_truncated(p, Pos2::new(tx, y + 12.0), Align2::LEFT_CENTER, text, font, color, text_w);
    w + 8.0
}
