//! Display page (LOQVerse Display panel, Linux edition): a preview of the
//! primary panel, the backlight devices the kernel exposes with a working
//! brightness slider (written through the polkit helper), the modes the DRM
//! connectors advertise, and fullscreen. Resolution switching itself is a
//! compositor job on Wayland, so modes are shown read-only with an honest
//! explanation instead of fake controls.

use crate::app::App;
use crate::backend::Job;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::stats::Backlight;

impl App {
    pub(crate) fn page_display(&mut self, ui: &mut Ui) {
        page_title(ui, "Display", "Panel preview, brightness and advertised modes");
        ui.add_space(10.0);
        self.display_preview_card(ui);
        ui.add_space(14.0);
        self.backlight_card(ui);
        ui.add_space(14.0);
        self.modes_card(ui);
        ui.add_space(14.0);
        self.display_graphics_card(ui);
    }

    fn current_mode(&self) -> Option<String> {
        self.snap
            .connectors
            .iter()
            .find(|c| c.connected)
            .and_then(|c| c.modes.first().cloned())
    }

    fn display_preview_card(&mut self, ui: &mut Ui) {
        let mode = self.current_mode();
        let (w_str, h_str) = mode
            .as_deref()
            .and_then(|m| m.split_once('x'))
            .map(|(w, h)| (w.parse::<f32>().unwrap_or(1920.0), h.parse::<f32>().unwrap_or(1080.0)))
            .unwrap_or((1920.0, 1080.0));
        let connector = self
            .snap
            .connectors
            .iter()
            .find(|c| c.connected)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "primary".into());
        let mut fullscreen = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Display preview", None);
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 216.0), Sense::hover());
            paint_panel_preview(ui.painter(), rect, w_str, h_str);
            ui.vertical_centered(|ui| {
                let caption = match &mode {
                    Some(m) => format!("{connector}   \u{b7}   {m} preferred   \u{b7}   primary display"),
                    None => format!("{connector}   \u{b7}   no mode reported by DRM"),
                };
                label(ui, caption, 11.5, MUTED);
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if accent_button(ui, if self.fullscreen { "Exit fullscreen" } else { "Fullscreen (F11)" }, Some(Icon::Fullscreen), true).clicked() {
                    fullscreen = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(
                        ui,
                        "Resolution is set by your compositor (Hyprland: hyprctl / wlr-randr)",
                        10.5,
                        FAINT,
                    );
                });
            });
        });

        if fullscreen {
            self.fullscreen = !self.fullscreen;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
    }

    fn backlight_card(&mut self, ui: &mut Ui) {
        let devices = self.snap.backlights.clone();
        let mut writes: Vec<Job> = Vec::new();

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Built-in brightness", Some("kernel backlight"));
            ui.add_space(8.0);
            if devices.is_empty() {
                label_wrapped(
                    ui,
                    "No backlight device is exposed under /sys/class/backlight on this machine, so panel brightness cannot be shown or changed here. Use your Fn brightness keys or the compositor.",
                    11.5,
                    MUTED,
                );
                return;
            }
            for bl in &devices {
                self.backlight_row(ui, bl, &mut writes);
            }
            ui.add_space(4.0);
            label_wrapped(
                ui,
                "Brightness is written through the polkit helper, so the first change may ask for authentication. External changes (Fn keys) appear within a few seconds.",
                10.5,
                FAINT,
            );
        });

        for job in writes {
            self.send(job);
        }
    }

    fn backlight_row(&mut self, ui: &mut Ui, bl: &Backlight, writes: &mut Vec<Job>) {
        let max = bl.max.max(1);
        // Follow the hardware value while no write is in flight (also picks
        // up Fn-key changes and reverts after a failed write).
        if !self.writer.busy() {
            self.bl_draft.insert(bl.name.clone(), bl.actual.unwrap_or(bl.brightness));
        }
        let mut draft = *self.bl_draft.get(&bl.name).unwrap_or(&bl.brightness);
        let pct = (draft as f32 / max as f32 * 100.0).round() as u32;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add(egui::Label::new(RichText::new(&bl.name).font(font_semibold(12.5)).color(TEXT)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                chip(ui, format!("{pct}%"), if pct == 0 { MUTED } else { ac() }, Some(Icon::Light));
            });
        });
        ui.add_space(4.0);
        let resp = ui.add(
            egui::Slider::new(&mut draft, 0..=max)
                .show_value(false)
                .clamping(egui::SliderClamping::Always),
        );
        if resp.drag_stopped() {
            writes.push(Job::Backlight {
                path: bl.path.clone(),
                value: draft,
                percent: pct,
            });
        }
        self.bl_draft.insert(bl.name.clone(), draft);
        ui.add_space(2.0);
        label(
            ui,
            format!("actual {}/{max}", bl.actual.unwrap_or(bl.brightness)),
            10.0,
            FAINT,
        );
    }

    fn modes_card(&mut self, ui: &mut Ui) {
        let connectors = self.snap.connectors.clone();
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Advertised modes", Some("from DRM/EDID"));
            ui.add_space(8.0);
            let connected: Vec<_> = connectors.iter().filter(|c| c.connected).collect();
            if connected.is_empty() {
                label(ui, "No connected display connectors reported.", 11.5, MUTED);
                return;
            }
            for c in &connected {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(&c.name).font(font_semibold(12.5)).color(TEXT)));
                    if let Some(first) = c.modes.first() {
                        chip(ui, format!("preferred {first}"), ac(), None);
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for (i, m) in c.modes.iter().enumerate() {
                        // Read-only on purpose: applying a mode needs the
                        // compositor, and a wrong modeset can blank the panel.
                        let resp = preset_button(ui, m, i == 0);
                        resp.on_hover_text(
                            "Advertised by the panel (EDID). Switch modes with your compositor, e.g. hyprctl keyword monitor \u{2026}.",
                        );
                    }
                });
                ui.add_space(8.0);
            }
            for c in connectors.iter().filter(|c| !c.connected) {
                label(ui, format!("{} (disconnected)", c.name), 10.5, FAINT);
            }
        });
    }

    fn display_graphics_card(&mut self, ui: &mut Ui) {
        let gpu = self.snap.gpu_info.clone();
        let gpu_mode = self.snap.gpu_mode;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Graphics", None);
            ui.add_space(8.0);
            match &gpu {
                Some(g) => {
                    kv_row(
                        ui,
                        "Adapter",
                        &format!("{}{}", g.vendor, g.device.as_deref().map(|d| format!(" · PCI {d}")).unwrap_or_default()),
                    );
                    kv_row(ui, "GPU working mode", gpu_mode.map(|m| crate::backend::gpu_mode_label(m)).unwrap_or("\u{2014}"));
                }
                None => label(ui, "No display adapter found in PCI space.", 11.5, MUTED),
            }
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "The discrete GPU is only polled while it is already awake, so opening this page never wakes it. Switch GPU working mode on the Performance page.",
                10.5,
                FAINT,
            );
        });
    }
}

/// Painted panel preview: a 16:9-ish screen with a soft nebula gradient and
/// a stand, sized from the preferred mode's aspect ratio (LOQVerse draws
/// the desktop wallpaper here; Legion Lite has no wallpaper to borrow
/// under Wayland, so the preview is an abstract gradient).
fn paint_panel_preview(p: &egui::Painter, rect: Rect, mode_w: f32, mode_h: f32) {
    let aspect = (mode_w / mode_h.max(1.0)).clamp(1.0, 2.6);
    let avail_h = rect.height() - 34.0;
    let mut size = Vec2::new(avail_h * aspect, avail_h);
    if size.x > rect.width() * 0.86 {
        size.x = rect.width() * 0.86;
        size.y = size.x / aspect;
    }
    let screen = Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + avail_h * 0.5 + 4.0), size);
    // Nebula wash.
    radial_glow(p, screen.center() + Vec2::new(size.x * 0.12, -size.y * 0.08), size.x * 0.42, Color32::from_rgb(52, 58, 84), Color32::from_rgb(8, 10, 18));
    p.rect_filled(screen, rad(7), Color32::from_rgba_unmultiplied(10, 12, 20, 120));
    radial_glow(p, screen.center() + Vec2::new(size.x * 0.18, size.y * 0.05), size.x * 0.10, Color32::from_rgb(235, 220, 180), Color32::from_rgb(20, 16, 10));
    // Deterministic star field (no animation, no per-frame allocation cost
    // beyond this paint).
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % 1000) as f32 / 999.0
    };
    for _ in 0..46 {
        let x = screen.left() + next() * screen.width();
        let y = screen.top() + next() * screen.height();
        let b = (110.0 + next() * 140.0) as u8;
        p.circle_filled(Pos2::new(x, y), 0.9, Color32::from_rgb(b, b, b));
    }
    p.rect_stroke(
        screen,
        rad(7),
        Stroke::new(1.2_f32, Color32::from_gray(95)),
        egui::StrokeKind::Inside,
    );
    // Stand.
    let c = screen.center_bottom();
    p.line_segment([c + Vec2::new(0.0, 2.0), c + Vec2::new(0.0, 20.0)], Stroke::new(10.0_f32, Color32::from_gray(70)));
    p.line_segment(
        [c + Vec2::new(-size.x * 0.16, 21.0), c + Vec2::new(size.x * 0.16, 21.0)],
        Stroke::new(4.0_f32, Color32::from_gray(80)),
    );
    p.circle_filled(c + Vec2::new(0.0, 2.0), 2.0, ac());
    let _ = FontId::proportional(10.0);
    let _ = Align2::CENTER_CENTER;
}
