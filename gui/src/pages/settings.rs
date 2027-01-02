//! Settings page (LOQVerse Settings tabs, Linux edition): General,
//! Appearance, Monitoring and About. Every control writes to the persisted
//! preference file immediately; Windows-only entries (tray, startup
//! registration, smart keys, update checks) are not offered.

use crate::app::{App, Page, VERSION};
use crate::settings::config_path;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Layout, RichText, Ui, Vec2};

const TABS: [(&str, &str); 4] = [
    ("general", "General"),
    ("appearance", "Appearance"),
    ("monitoring", "Monitoring"),
    ("about", "About"),
];

impl App {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui) {
        page_title(ui, "Settings", "Preferences are saved immediately");
        ui.add_space(10.0);

        // LOQVerse-style tab strip with an accent underline.
        let options: Vec<(String, String)> = TABS.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect();
        let selected = TABS[self.settings_tab.min(TABS.len() - 1)].0;
        if let Some(key) = segmented_select(ui, ui.available_width(), &options, Some(selected)) {
            self.settings_tab = TABS.iter().position(|(k, _)| *k == key).unwrap_or(0);
        }
        ui.add_space(14.0);

        match self.settings_tab.min(TABS.len() - 1) {
            0 => self.settings_general(ui),
            1 => self.settings_appearance(ui),
            2 => self.settings_monitoring(ui),
            _ => self.settings_about(ui),
        }
    }

    fn settings_general(&mut self, ui: &mut Ui) {
        let mut changed = false;
        let mut apply_top = false;
        let mut reset = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "General", None);
            ui.add_space(8.0);

            label(ui, "Start page", 12.5, TEXT);
            label_wrapped(ui, "The page shown when Legion Lite launches (CLI --page still wins).", 10.5, MUTED);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for page in Page::ALL {
                    if preset_button(ui, page.nav_label(), self.settings.start_page == page.key()).clicked() {
                        self.settings.start_page = page.key().to_string();
                        changed = true;
                    }
                }
            });
            ui.add_space(12.0);
            divider(ui);
            ui.add_space(6.0);

            if let Some(v) = toggle_row(
                ui,
                "Always on top",
                "Keep Legion Lite above other windows (applied immediately).",
                self.settings.always_on_top,
                true,
                false,
            ) {
                self.settings.always_on_top = v;
                changed = true;
                apply_top = true;
            }
            if let Some(v) = toggle_row(
                ui,
                "Command notifications",
                "Show success/info toasts after hardware changes. Errors are always shown.",
                self.settings.toasts,
                true,
                false,
            ) {
                self.settings.toasts = v;
                changed = true;
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ghost_button(ui, "Reset all preferences", Some(Icon::Refresh), true).clicked() {
                    reset = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(ui, format!("Saved to {}", config_path().display()), 10.0, FAINT);
                });
            });
        });

        if apply_top {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.settings.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            }));
        }
        if changed {
            self.save_settings();
            self.toast("Settings saved", ToastKind::Info);
        }
        if reset {
            self.settings = Default::default();
            self.save_settings();
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            self.toast("Preferences reset to defaults", ToastKind::Success);
        }
    }

    fn settings_appearance(&mut self, ui: &mut Ui) {
        let mut changed = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Appearance", None);
            ui.add_space(8.0);

            label(ui, "Temperature unit", 12.5, TEXT);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if preset_button(ui, "\u{b0}C  Celsius", !self.settings.temp_fahrenheit).clicked() {
                    self.settings.temp_fahrenheit = false;
                    changed = true;
                }
                if preset_button(ui, "\u{b0}F  Fahrenheit", self.settings.temp_fahrenheit).clicked() {
                    self.settings.temp_fahrenheit = true;
                    changed = true;
                }
            });
            ui.add_space(12.0);
            divider(ui);
            ui.add_space(6.0);

            label(ui, "Accent colour", 12.5, TEXT);
            label_wrapped(ui, "Auto follows the active power mode, like LOQVerse's mode colour.", 10.5, MUTED);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for (key, name, color) in [
                    ("auto", "Auto (power mode)", ac()),
                    ("blue", "Blue", MODE_QUIET),
                    ("white", "White", MODE_BALANCED),
                    ("red", "Red", MODE_PERFORMANCE),
                    ("orange", "Orange", MODE_EXTREME),
                    ("purple", "Purple", MODE_CUSTOM),
                ] {
                    let selected = self.settings.accent == key;
                    let resp = preset_button(ui, name, selected);
                    if selected {
                        ui.painter().circle_filled(
                            egui::Pos2::new(resp.rect.right() - 10.0, resp.rect.center().y),
                            3.0,
                            color,
                        );
                    }
                    if resp.clicked() {
                        self.settings.accent = key.to_string();
                        changed = true;
                    }
                }
            });
            ui.add_space(12.0);
            divider(ui);
            ui.add_space(6.0);

            if let Some(v) = toggle_row(
                ui,
                "Reduced motion",
                "Disable the mode-switch spin/pulse and page fade animations.",
                self.settings.reduced_motion,
                true,
                false,
            ) {
                self.settings.reduced_motion = v;
                changed = true;
            }
            if let Some(v) = toggle_row(
                ui,
                "Reduce rendering load",
                "Flat background instead of the glow mesh, line-only graphs and instant dial values. Use on weak GPUs or battery.",
                self.settings.reduce_rendering,
                true,
                false,
            ) {
                self.settings.reduce_rendering = v;
                changed = true;
            }
        });
        if changed {
            self.save_settings();
        }
    }

    fn settings_monitoring(&mut self, ui: &mut Ui) {
        let mut changed = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Monitoring", None);
            ui.add_space(8.0);

            if let Some(v) = toggle_row(
                ui,
                "Monitor NVIDIA GPU",
                "Polls nvidia-smi for the GPU gauge. A sleeping discrete GPU is never woken; turning this off stops polling entirely.",
                self.settings.monitor_gpu,
                true,
                false,
            ) {
                self.settings.monitor_gpu = v;
                changed = true;
            }
            divider(ui);
            ui.add_space(6.0);
            label(ui, "Sensor refresh interval", 12.5, TEXT);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for secs in [1u32, 2, 5] {
                    if preset_button(ui, &format!("{secs} s"), self.settings.poll_secs == secs).clicked() {
                        self.settings.poll_secs = secs;
                        changed = true;
                    }
                }
            });
            ui.add_space(8.0);
            label_wrapped(
                ui,
                "Polling pauses completely while the window is minimized, and the GPU thread only queries a GPU that is already awake.",
                10.5,
                FAINT,
            );
        });
        if changed {
            self.save_settings();
            self.toast("Monitoring settings saved", ToastKind::Info);
        }
    }

    fn settings_about(&mut self, ui: &mut Ui) {
        let model = self.snap.system.model.clone();
        let cpu = self.snap.system.cpu.clone();
        let gpu = self
            .snap
            .gpu_info
            .as_ref()
            .map(|g| format!("{} {}", g.vendor, g.device.clone().unwrap_or_default()))
            .unwrap_or_else(|| "\u{2014}".into());
        let module = self.snap.module_loaded;
        let mut about = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "About Legion Lite", None);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(54.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 25.0, alpha(ac(), 20));
                draw_legion_mark(ui.painter(), rect.center(), 16.0, TEXT);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new("Legion Lite").font(font_bold(17.0)).color(TEXT)));
                    label(ui, format!("Version {VERSION}"), 11.0, MUTED);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if accent_button(ui, "About dialog", Some(Icon::Info), true).clicked() {
                        about = true;
                    }
                });
            });
            ui.add_space(10.0);
            kv_row(ui, "Model", &model);
            kv_row(ui, "CPU", &cpu);
            kv_row(ui, "GPU", &gpu);
            kv_row(ui, "legion_laptop module", if module { "loaded" } else { "not loaded" });
            divider(ui);
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "A native Linux control center for Lenovo Legion/LOQ laptops, built on the LenovoLegionLinux sysfs driver. \
                 The visual design, keyboard deck geometry and several panel layouts are adapted from LOQVerse \
                 (GPL-3.0) \u{2014} see the Credits section in the README. Manrope and Space Grotesk fonts are \
                 used under the SIL Open Font License.",
                11.0,
                TEXT_SOFT,
            );
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "Licensed under GPL-2.0-or-later. No affiliation with Lenovo; Lenovo, Legion and LOQ are trademarks of their owners. \
                 No hardware setting is applied automatically at startup.",
                10.5,
                MUTED,
            );
        });
        if about {
            self.show_about = true;
        }
    }
}
