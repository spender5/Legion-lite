//! System page: hardware, software, driver state and diagnostics.

use crate::app::{App, Page, VERSION};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Layout, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::stats::format_uptime;
use std::fmt::Write as _;

impl App {
    pub(crate) fn page_system(&mut self, ui: &mut Ui) {
        page_title(ui, "System", "Hardware, driver and diagnostics");
        ui.add_space(8.0);
        self.system_header(ui);
        ui.add_space(14.0);

        let info = self.snap.system.clone();
        let gpu = self.snap.gpu_info.clone();
        let os = info.os.clone();
        let kernel = info.kernel.clone();
        let hostname = info.hostname.clone();
        let uptime = info.uptime_secs + self.system_at.elapsed().as_secs();
        let cpu = info.cpu.clone();
        let cores = info.cores;
        let memory = info.memory_gib;
        let session = session_name();

        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Device", Some("DMI"));
                ui.add_space(8.0);
                kv_row(ui, "Model", &info.model);
                kv_row(ui, "Vendor", &info.vendor);
                kv_row(ui, "BIOS", if info.bios.is_empty() { "—" } else { info.bios.as_str() });
                kv_row(ui, "Hostname", if hostname.is_empty() { "—" } else { hostname.as_str() });
                if let Some(g) = &gpu {
                    kv_row(
                        ui,
                        "GPU",
                        &format!(
                            "{} {}{}",
                            g.vendor,
                            g.device.clone().unwrap_or_default(),
                            g.pci.as_ref().map(|p| format!(" · {p}")).unwrap_or_default()
                        ),
                    );
                }
            });

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Software", Some("live"));
                ui.add_space(8.0);
                kv_row(ui, "Distribution", &os);
                kv_row(ui, "Kernel", if kernel.is_empty() { "—" } else { kernel.as_str() });
                kv_row(ui, "Session", &session);
                kv_row(ui, "Uptime", &format_uptime(uptime));
                kv_row(ui, "CPU", &cpu);
                kv_row(ui, "Cores / threads", &cores.to_string());
                kv_row(ui, "Memory", &format!("{memory:.1} GiB"));
            });
        });

        ui.add_space(14.0);

        let module = self.snap.module_loaded;
        let hwmon = self.snap.hwmon.clone().unwrap_or_else(|| "not found".into());
        let driver = self.snap.driver.clone().unwrap_or_else(|| "not found".into());
        let profile_path = self.snap.profile_path.clone().unwrap_or_else(|| "not found".into());
        let profile = self.snap.profile.clone().unwrap_or_else(|| "unavailable".into());
        let unit = self.unit_label();
        let limits = self.snap.limits.clone();
        let curves = self.snap.curves.len();
        let defaults = self.snap.fan_defaults;
        let ctx = ui.ctx().clone();

        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Kernel driver", Some("legion_laptop"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    status_dot(
                        ui,
                        if module { GREEN } else { ORANGE },
                        if module { "module loaded" } else { "module not loaded" },
                    );
                });
                ui.add_space(6.0);
                kv_row(ui, "hwmon", &hwmon);
                kv_row(ui, "Driver directory", &driver);
                kv_row(ui, "Profile file", &profile_path);
                kv_row(ui, "Power mode", &profile);
                kv_row(ui, "Fan unit", &unit);
                kv_row(
                    ui,
                    "Fan curves",
                    &if curves > 0 {
                        format!("{curves} fans")
                    } else {
                        "not exposed".into()
                    },
                );
                kv_row(ui, "Firmware defaults", if defaults { "available" } else { "not available" });
                if !limits.is_empty() {
                    ui.add_space(4.0);
                    divider(ui);
                    ui.add_space(4.0);
                    for (key, value) in &limits {
                        kv_row(ui, key, value);
                    }
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ghost_button(ui, "Open performance", Some(Icon::Gauge), true).clicked() {
                        self.page = Page::Performance;
                    }
                });
            });

            let root = self.root;
            let helper = self.writer.helper_path().map(|p| p.display().to_string());
            let can_write = self.writer.can_write();
            let mut reload = false;
            let mut copy = false;
            let mut about = false;

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_header(ui, "Permissions & tools", Some("how writes work"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    status_dot(
                        ui,
                        if can_write { GREEN } else { ORANGE },
                        if root {
                            "running as root"
                        } else if can_write {
                            "helper installed"
                        } else {
                            "read-only"
                        },
                    );
                });
                ui.add_space(6.0);
                kv_row(ui, "Helper", helper.as_deref().unwrap_or("not installed"));
                kv_row(ui, "Policy", "/usr/share/polkit-1/actions");
                ui.add_space(6.0);
                label_wrapped(
                    ui,
                    if root {
                        "Legion Lite is running with root privileges and writes to sysfs directly."
                    } else if can_write {
                        "The GUI runs as your user. Each hardware change is sent to legion-helper through polkit."
                    } else {
                        "legion-helper is missing, so settings are read-only. Install the package to enable writes."
                    },
                    11.0,
                    MUTED,
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ghost_button(ui, "Reload", Some(Icon::Refresh), true).clicked() {
                        reload = true;
                    }
                    if ghost_button(ui, "Copy diagnostics", Some(Icon::Copy), true).clicked() {
                        copy = true;
                    }
                    if ghost_button(ui, "About", Some(Icon::Info), true).clicked() {
                        about = true;
                    }
                });
            });

            if reload {
                self.reload_all();
                self.refresh_live();
                self.toast("Hardware state reloaded", ToastKind::Info);
            }
            if copy {
                let text = self.diagnostics();
                ctx.copy_text(text);
                self.toast("Diagnostics copied to the clipboard", ToastKind::Success);
            }
            if about {
                self.show_about = true;
            }
        });

        ui.add_space(14.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Safety", None);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 14.0, alpha(ORANGE, 22));
                draw_icon(ui.painter(), Icon::Shield, rect.center(), 7.0, ORANGE);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "All access goes through the kernel driver's sysfs interface; no \
                             embedded-controller commands are issued directly. Values are \
                             validated before they are written.",
                        )
                        .size(11.5)
                        .color(TEXT_SOFT),
                    )
                    .wrap_mode(egui::TextWrapMode::Wrap),
                );
            });
        });
    }

    fn system_header(&mut self, ui: &mut Ui) {
        let mut about = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(62.0, 56.0), Sense::hover());
                let p = ui.painter();
                let c = rect.center();
                // Subtle hexagon backdrop around the Legion mark.
                p.add(egui::Shape::convex_polygon(
                    hex_marker_points(c, 27.0),
                    mix(CARD, ACCENT, 0.08),
                    Stroke::new(1.0_f32, alpha(ACCENT, 90)),
                ));
                draw_legion_mark(p, c, 17.0, TEXT);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(
                        RichText::new(format!("Legion Lite {VERSION}"))
                            .font(font_bold(18.0))
                            .color(TEXT),
                    ));
                    label(
                        ui,
                        "Native Linux control center for Lenovo Legion laptops \u{b7} GPL-2.0-or-later",
                        11.0,
                        MUTED,
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if accent_button(ui, "About", Some(Icon::Info), true).clicked() {
                        about = true;
                    }
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(52.0, 30.0), Sense::hover());
                    let p = ui.painter();
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            Pos2::new(rect.left(), rect.center().y),
                            Pos2::new(rect.left() + 6.0, rect.top()),
                            Pos2::new(rect.right() - 6.0, rect.top()),
                            Pos2::new(rect.right(), rect.center().y),
                            Pos2::new(rect.right() - 6.0, rect.bottom()),
                            Pos2::new(rect.left() + 6.0, rect.bottom()),
                        ],
                        CARD_2,
                        Stroke::new(1.0_f32, BORDER),
                    ));
                    p.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        format!("v{VERSION}"),
                        font_semibold(10.0),
                        ACCENT_BRIGHT,
                    );
                });
            });
        });
        if about {
            self.show_about = true;
        }
    }

    fn diagnostics(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "Legion Lite {VERSION}");
        let _ = writeln!(s, "model: {}", self.snap.system.model);
        let _ = writeln!(s, "vendor: {}", self.snap.system.vendor);
        let _ = writeln!(s, "bios: {}", self.snap.system.bios);
        let _ = writeln!(s, "os: {}", self.snap.system.os);
        let _ = writeln!(s, "kernel: {}", self.snap.system.kernel);
        let _ = writeln!(s, "hostname: {}", self.snap.system.hostname);
        let _ = writeln!(s, "cpu: {}", self.snap.system.cpu);
        let _ = writeln!(s, "cores: {}", self.snap.system.cores);
        let _ = writeln!(s, "memory: {:.1} GiB", self.snap.system.memory_gib);
        let _ = writeln!(s, "module_loaded: {}", self.snap.module_loaded);
        let _ = writeln!(s, "hwmon: {}", self.snap.hwmon.as_deref().unwrap_or("none"));
        let _ = writeln!(s, "driver: {}", self.snap.driver.as_deref().unwrap_or("none"));
        let _ = writeln!(s, "profile: {}", self.snap.profile.as_deref().unwrap_or("none"));
        let _ = writeln!(s, "profile_path: {}", self.snap.profile_path.as_deref().unwrap_or("none"));
        let _ = writeln!(s, "fan_unit: {}", self.snap.unit.as_deref().unwrap_or("none"));
        let _ = writeln!(s, "fan_curves: {}", self.snap.curves.len());
        let _ = writeln!(s, "fan_defaults: {}", self.snap.fan_defaults);
        let _ = writeln!(s, "root: {}", self.root);
        let _ = writeln!(
            s,
            "helper: {}",
            self.writer
                .helper_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "none".into())
        );
        let _ = writeln!(s, "toggles: {}", self.snap.toggles.len());
        let _ = writeln!(s, "leds: {}", self.snap.leds.len());
        s
    }
}

fn session_name() -> String {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_default();
    let backend = if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        "Wayland"
    } else if std::env::var_os("DISPLAY").is_some() {
        "X11"
    } else {
        "headless"
    };
    if desktop.is_empty() {
        backend.to_string()
    } else {
        format!("{desktop} · {backend}")
    }
}
