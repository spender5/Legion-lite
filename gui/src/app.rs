//! Application state, polling, navigation and the global chrome (sidebar,
//! top bar, toasts, dialogs).

use crate::backend::{Job, JobKind, Writer};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use legion_core::stats::{self, Battery, CpuSampler, GpuInfo, GpuMonitor, GpuState, Memory, SystemInfo};
use legion_core::{is_root, FanCurve, Led, Legion, Sensors, Toggle};
use std::collections::VecDeque;
use std::path::Path;
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const POLL: Duration = Duration::from_millis(1000);
const SLOW_POLL: Duration = Duration::from_millis(5000);
const HISTORY: usize = 90;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Performance,
    Fans,
    Battery,
    Lighting,
    System,
}

impl Page {
    pub const ALL: [Page; 6] = [
        Page::Home,
        Page::Performance,
        Page::Fans,
        Page::Battery,
        Page::Lighting,
        Page::System,
    ];

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Live overview of your Legion",
            Page::Performance => "Power modes and thermal limits",
            Page::Fans => "Tune the firmware fan curves",
            Page::Battery => "Charge, health and conservation",
            Page::Lighting => "Keyboard and chassis lighting",
            Page::System => "Hardware, driver and diagnostics",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::Performance => Icon::Gauge,
            Page::Fans => Icon::Fan,
            Page::Battery => Icon::Battery,
            Page::Lighting => Icon::Light,
            Page::System => Icon::Settings,
        }
    }

    pub fn nav_label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Performance => "Performance",
            Page::Fans => "Fans",
            Page::Battery => "Battery",
            Page::Lighting => "Lighting",
            Page::System => "System",
        }
    }

    /// Keyboard shortcut (Ctrl+1 … Ctrl+6) for quick navigation.
    pub fn shortcut_key(self) -> egui::Key {
        match self {
            Page::Home => egui::Key::Num1,
            Page::Performance => egui::Key::Num2,
            Page::Fans => egui::Key::Num3,
            Page::Battery => egui::Key::Num4,
            Page::Lighting => egui::Key::Num5,
            Page::System => egui::Key::Num6,
        }
    }
}

#[derive(Default)]
pub struct Snapshot {
    pub system: SystemInfo,
    pub profile: Option<String>,
    pub choices: Vec<String>,
    pub toggles: Vec<Toggle>,
    pub curves: Vec<FanCurve>,
    pub saved_curves: Vec<FanCurve>,
    pub unit: Option<String>,
    pub fan_max: Vec<Option<u32>>,
    pub leds: Vec<Led>,
    pub battery: Option<Battery>,
    pub module_loaded: bool,
    pub hwmon: Option<String>,
    pub driver: Option<String>,
    pub profile_path: Option<String>,
    pub fan_defaults: bool,
    pub gpu_info: Option<GpuInfo>,
    pub limits: Vec<(String, String)>,
    pub gpu_mode: Option<u32>,
    pub gpu_mode_support: Option<u32>,
}

pub struct Live {
    pub cpu_pct: f32,
    pub cpu_freq: Option<f32>,
    pub mem: Option<Memory>,
    pub sensors: Sensors,
    pub gpu: GpuState,
    pub cpu_hist: VecDeque<f32>,
    pub cpu_temp_hist: VecDeque<f32>,
    pub gpu_hist: VecDeque<f32>,
    pub gpu_temp_hist: VecDeque<f32>,
    pub mem_hist: VecDeque<f32>,
}

impl Live {
    fn new() -> Self {
        Live {
            cpu_pct: 0.0,
            cpu_freq: None,
            mem: None,
            sensors: Sensors::default(),
            gpu: GpuState::Unknown,
            cpu_hist: VecDeque::with_capacity(HISTORY),
            cpu_temp_hist: VecDeque::with_capacity(HISTORY),
            gpu_hist: VecDeque::with_capacity(HISTORY),
            gpu_temp_hist: VecDeque::with_capacity(HISTORY),
            mem_hist: VecDeque::with_capacity(HISTORY),
        }
    }

    fn push(hist: &mut VecDeque<f32>, value: f32) {
        hist.push_back(value);
        while hist.len() > HISTORY {
            hist.pop_front();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reload {
    All,
    Toggles,
    Curves,
    Leds,
}

impl Reload {
    fn merge(self, other: Reload) -> Reload {
        match (self, other) {
            (Reload::All, _) | (_, Reload::All) => Reload::All,
            (a, b) if a == b => a,
            // Two different partial reloads were queued in the same frame:
            // reload everything rather than silently dropping one request.
            _ => Reload::All,
        }
    }
}

pub enum ConfirmAction {
    Profile(String),
    Toggle { name: String, on: bool },
    Curves,
    FanDefaults(String),
    GpuMode(u32),
}

pub struct Confirm {
    pub title: String,
    pub body: String,
    pub action: ConfirmAction,
    pub danger: bool,
}

pub struct App {
    pub(crate) lll: Legion,
    pub(crate) root: bool,
    pub(crate) writer: Writer,
    pub(crate) page: Page,
    pub(crate) snap: Snapshot,
    pub(crate) live: Live,
    pub(crate) cpu: CpuSampler,
    pub(crate) gpu: GpuMonitor,
    pub(crate) toast: Option<Toast>,
    pub(crate) confirm: Option<Confirm>,
    pub(crate) show_about: bool,
    pub(crate) last_poll: Instant,
    pub(crate) last_slow: Instant,
    pub(crate) started: Instant,
    pub(crate) system_at: Instant,
    pub(crate) reload: Option<Reload>,
    pub(crate) use_smi: bool,
    pub(crate) drag_point: Option<(usize, usize)>,
    pub(crate) sel_point: Option<(usize, usize)>,
    pub(crate) led_draft: std::collections::HashMap<String, u8>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install(&cc.egui_ctx);
        let lll = Legion::detect();
        let root = is_root();
        let writer = Writer::new(lll.clone());
        // Optional start page, handy for kiosk setups and UI debugging.
        let page = match std::env::var("LEGION_LITE_PAGE").as_deref() {
            Ok("performance") => Page::Performance,
            Ok("fans") => Page::Fans,
            Ok("battery") => Page::Battery,
            Ok("lighting") => Page::Lighting,
            Ok("system") => Page::System,
            _ => Page::Home,
        };
        let mut app = App {
            lll,
            root,
            writer,
            page,
            snap: Snapshot::default(),
            live: Live::new(),
            cpu: CpuSampler::new("/"),
            gpu: GpuMonitor::spawn("/"),
            toast: None,
            confirm: None,
            show_about: false,
            last_poll: Instant::now(),
            last_slow: Instant::now(),
            started: Instant::now(),
            system_at: Instant::now(),
            reload: None,
            use_smi: true,
            drag_point: None,
            sel_point: None,
            led_draft: std::collections::HashMap::new(),
        };
        app.reload_all();
        app.cpu.sample(); // prime the delta so the first real reading is meaningful
        app.refresh_live();
        app.gpu.set_use_smi(app.use_smi);
        app
    }

    // --------------------------------------------------------------- data --

    pub(crate) fn reload_all(&mut self) {
        self.system_at = Instant::now();
        self.snap.system = self.lll.system_info();
        self.snap.profile = self.lll.profile().ok();
        self.snap.choices = self.lll.profile_choices().unwrap_or_default();
        self.snap.toggles = self.lll.toggles();
        self.snap.curves = self.lll.fan_curves();
        self.snap.saved_curves = self.snap.curves.clone();
        self.snap.unit = self.lll.fan_unit();
        self.snap.fan_max = (1..=3).map(|f| self.lll.fan_max_rpm(f)).collect();
        self.snap.leds = self.lll.leds();
        self.snap.battery = self.lll.battery();
        self.snap.module_loaded = self.lll.module_loaded();
        self.snap.hwmon = self.lll.hwmon_dir().map(|p| p.display().to_string());
        self.snap.driver = self.lll.driver_dir().map(|p| p.display().to_string());
        self.snap.profile_path = self.lll.profile_path().map(|p| p.display().to_string());
        self.snap.fan_defaults = self.lll.fan_defaults_supported();
        self.snap.gpu_info = stats::gpu_info(Path::new("/"));
        self.snap.limits = self.lll.sensor_limits();
        self.snap.gpu_mode = self.lll.gpu_mode();
        self.snap.gpu_mode_support = self.lll.gpu_mode_support();
    }

    fn reload_curves(&mut self) {
        self.snap.curves = self.lll.fan_curves();
        self.snap.saved_curves = self.snap.curves.clone();
        self.snap.fan_max = (1..=3).map(|f| self.lll.fan_max_rpm(f)).collect();
    }

    fn reload_toggles(&mut self) {
        self.snap.toggles = self.lll.toggles();
    }

    fn reload_leds(&mut self) {
        self.snap.leds = self.lll.leds();
    }

    pub(crate) fn request_reload(&mut self, r: Reload) {
        self.reload = Some(match self.reload {
            Some(pending) => pending.merge(r),
            None => r,
        });
    }

    fn apply_reload(&mut self) {
        if let Some(r) = self.reload.take() {
            match r {
                Reload::All => self.reload_all(),
                Reload::Toggles => self.reload_toggles(),
                Reload::Curves => self.reload_curves(),
                Reload::Leds => self.reload_leds(),
            }
        }
    }

    pub(crate) fn refresh_live(&mut self) {
        self.live.sensors = self.lll.sensors();
        if let Some(p) = self.cpu.sample() {
            self.live.cpu_pct = p;
        }
        self.live.cpu_freq = stats::cpu_freq_ghz(Path::new("/"));
        self.live.mem = stats::read_memory(Path::new("/"));
        self.live.gpu = self.gpu.latest();
        // Fn+Q can change the mode behind our back.
        if let Ok(p) = self.lll.profile() {
            if self.snap.profile.as_deref() != Some(p.as_str()) {
                self.snap.profile = Some(p);
                if !self.curves_dirty() {
                    self.snap.curves = self.lll.fan_curves();
                    self.snap.saved_curves = self.snap.curves.clone();
                }
            }
        }
        let cpu_t = self.cpu_temp().unwrap_or(0.0);
        let gpu_t = self.gpu_temp().unwrap_or(0.0);
        Live::push(&mut self.live.cpu_hist, self.live.cpu_pct);
        Live::push(&mut self.live.cpu_temp_hist, cpu_t);
        Live::push(
            &mut self.live.gpu_hist,
            match &self.live.gpu {
                GpuState::Active(g) => g.util,
                _ => 0.0,
            },
        );
        Live::push(&mut self.live.gpu_temp_hist, gpu_t);
        let mem_pct = self.live.mem.map(|m| m.percent()).unwrap_or(0.0);
        Live::push(&mut self.live.mem_hist, mem_pct);
    }

    fn refresh_slow(&mut self) {
        // Battery percentage and GPU mode can change behind our back (Fn+Q,
        // firmware, suspend). The PCI/GPU identity scan is static, so it is
        // only refreshed on an explicit reload instead of every few seconds.
        self.snap.battery = self.lll.battery();
        self.snap.gpu_mode = self.lll.gpu_mode();
    }

    fn poll(&mut self) {
        if self.last_poll.elapsed() >= POLL {
            self.last_poll = Instant::now();
            self.refresh_live();
        }
        if self.last_slow.elapsed() >= SLOW_POLL {
            self.last_slow = Instant::now();
            self.refresh_slow();
        }
        for r in self.writer.poll() {
            match r.result {
                Ok(msg) => {
                    self.toast(msg, ToastKind::Success);
                    match r.kind {
                        JobKind::Profile => self.request_reload(Reload::All),
                        JobKind::Toggle => self.request_reload(Reload::Toggles),
                        JobKind::Curves => self.request_reload(Reload::Curves),
                        JobKind::Led => self.request_reload(Reload::Leds),
                        JobKind::GpuMode => self.request_reload(Reload::All),
                        JobKind::FanDefaults => self.request_reload(Reload::Curves),
                    }
                }
                Err(e) => self.toast(e, ToastKind::Error),
            }
        }
        self.apply_reload();
    }

    // ------------------------------------------------------------- helpers --

    pub(crate) fn curves_dirty(&self) -> bool {
        self.snap.curves != self.snap.saved_curves
    }

    pub(crate) fn cpu_temp(&self) -> Option<f32> {
        self.temp("CPU")
    }

    pub(crate) fn gpu_temp(&self) -> Option<f32> {
        self.temp("GPU")
    }

    pub(crate) fn temp(&self, key: &str) -> Option<f32> {
        self.live
            .sensors
            .temps
            .iter()
            .find(|t| t.label.to_ascii_uppercase().contains(key))
            .map(|t| t.value)
    }

    pub(crate) fn toggle(&self, name: &str) -> Option<&Toggle> {
        self.snap.toggles.iter().find(|t| t.name == name)
    }

    pub(crate) fn toggle_on(&self, name: &str) -> bool {
        self.toggle(name).map(|t| t.on).unwrap_or(false)
    }

    pub(crate) fn mode_label(&self) -> String {
        self.snap
            .profile
            .as_deref()
            .map(stats::mode_label)
            .unwrap_or_else(|| "Unavailable".into())
    }

    /// Platform profiles exposed by the driver, falling back to the active
    /// profile so the selector still reflects reality on minimal drivers.
    pub(crate) fn profile_choices(&self) -> Vec<String> {
        let mut choices = self.snap.choices.clone();
        if choices.is_empty() {
            if let Some(p) = &self.snap.profile {
                choices.push(p.clone());
            }
        }
        choices
    }

    pub(crate) fn fan_scale(&self, fan: u32) -> Option<u32> {
        let idx = (fan as usize).checked_sub(1)?;
        self.snap.fan_max.get(idx).copied().flatten()
    }

    pub(crate) fn unit_label(&self) -> String {
        match self.snap.unit.as_deref() {
            Some("rpm") => "RPM \u{00d7}100".into(),
            Some("percent") => "percent".into(),
            Some("level") => "level".into(),
            Some("pwm") => "PWM".into(),
            Some(other) => other.into(),
            None => "PWM".into(),
        }
    }

    pub(crate) fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        let now = self.started.elapsed().as_secs_f64() + 0.001;
        self.toast = Some(Toast::new(text, kind, now));
    }

    fn toast_now(&self) -> f64 {
        self.started.elapsed().as_secs_f64() + 0.001
    }

    // ------------------------------------------------------------- actions --

    pub(crate) fn send(&mut self, job: Job) {
        if !self.writer.can_write() {
            self.toast(
                "Read-only: legion-helper is not installed. Reinstall Legion Lite (or start it as root) to change settings.",
                ToastKind::Error,
            );
            return;
        }
        if let Err(e) = self.writer.send(job) {
            self.toast(e, ToastKind::Error);
        }
    }

    pub(crate) fn ask_profile(&mut self, name: String) {
        if self.curves_dirty() {
            self.confirm = Some(Confirm {
                title: "Switch power mode?".into(),
                body: "Fan curves belong to the current power mode. Switching reloads the firmware curve and discards your unsaved edits.".into(),
                action: ConfirmAction::Profile(name),
                danger: true,
            });
        } else {
            self.send(Job::Profile(name));
        }
    }

    pub(crate) fn ask_toggle(&mut self, name: &str, on: bool) {
        let dangerous = self.toggle(name).map(|t| t.dangerous).unwrap_or(false);
        if dangerous && on {
            let label = self.toggle(name).map(|t| t.label).unwrap_or("This switch");
            self.confirm = Some(Confirm {
                title: format!("Enable {label}?"),
                body: self
                    .toggle(name)
                    .map(|t| t.description)
                    .unwrap_or("This changes firmware fan behaviour.")
                    .to_string(),
                action: ConfirmAction::Toggle {
                    name: name.to_string(),
                    on,
                },
                danger: true,
            });
        } else {
            self.send(Job::Toggle {
                name: name.to_string(),
                on,
            });
        }
    }

    pub(crate) fn apply_curves(&mut self) {
        for c in &self.snap.curves {
            if let Err(e) = legion_core::validate_curve(c) {
                self.toast(format!("Not applied: {e}"), ToastKind::Error);
                return;
            }
        }
        self.confirm = Some(Confirm {
            title: "Apply fan curves?".into(),
            body: "These values are written to the embedded controller immediately. Keep an eye on temperatures after applying."
                .into(),
            action: ConfirmAction::Curves,
            danger: false,
        });
    }

    pub(crate) fn discard_curves(&mut self) {
        self.snap.curves = self.snap.saved_curves.clone();
        self.toast("Changes discarded", ToastKind::Info);
    }

    pub(crate) fn restore_defaults(&mut self) {
        let profile = self.snap.profile.clone().unwrap_or_else(|| "balanced".into());
        self.confirm = Some(Confirm {
            title: "Restore firmware fan curve?".into(),
            body: "The current fan curve is replaced by the firmware default for this power mode. Unsaved edits are lost.".into(),
            action: ConfirmAction::FanDefaults(profile),
            danger: true,
        });
    }

    fn confirm_yes(&mut self) {
        let Some(c) = self.confirm.take() else { return };
        match c.action {
            ConfirmAction::Profile(name) => self.send(Job::Profile(name)),
            ConfirmAction::Toggle { name, on } => self.send(Job::Toggle { name, on }),
            ConfirmAction::Curves => self.send(Job::Curves(self.snap.curves.clone())),
            ConfirmAction::FanDefaults(profile) => self.send(Job::FanDefaults(profile)),
            ConfirmAction::GpuMode(mode) => self.send(Job::GpuMode(mode)),
        }
    }

    // --------------------------------------------------------------- chrome --

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.add_space(14.0);

        // Legion "O" brand mark.
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::hover());
        let c = Pos2::new(rect.center().x, rect.top() + 24.0);
        let p = ui.painter();
        draw_legion_mark(p, c, 17.0, TEXT);
        p.text(
            Pos2::new(rect.center().x, rect.top() + 52.0),
            Align2::CENTER_CENTER,
            "LEGION",
            FontId::new(8.5, egui::FontFamily::Name("bold".into())),
            MUTED,
        );
        ui.add_space(10.0);

        for page in Page::ALL {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let active = self.page == page;
            let hover = resp.hovered();
            let p = ui.painter();
            if hover && !active {
                p.rect_filled(rect.shrink2(Vec2::new(6.0, 3.0)), rad(4), alpha(CARD, 160));
            }
            if active {
                // Vertical accent rail on the far left, as in Legion Space.
                p.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(rect.left(), rect.top() + 13.0),
                        Vec2::new(3.0, rect.height() - 26.0),
                    ),
                    rad(1),
                    ACCENT,
                );
                p.rect_filled(rect.shrink2(Vec2::new(6.0, 3.0)), rad(4), alpha(ACCENT, 16));
                hex_badge(
                    p,
                    Pos2::new(rect.center().x, rect.top() + 23.0),
                    14.0,
                    alpha(ACCENT, 26),
                    alpha(ACCENT, 170),
                );
            }
            let color = if active {
                ACCENT_BRIGHT
            } else if hover {
                TEXT
            } else {
                MUTED
            };
            draw_icon(
                p,
                page.icon(),
                Pos2::new(rect.center().x, rect.top() + 23.0),
                if active { 7.5 } else { 9.0 },
                color,
            );
            p.text(
                Pos2::new(rect.center().x, rect.top() + 46.0),
                Align2::CENTER_CENTER,
                page.nav_label(),
                if active {
                    font_semibold(10.0)
                } else {
                    FontId::proportional(10.0)
                },
                if active { TEXT } else { color },
            );
            if resp.clicked() {
                self.page = page;
            }
            if resp.hovered() {
                resp.clone().on_hover_text(page.subtitle());
            }
        }

        ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
            ui.add_space(12.0);
            label(ui, format!("v{VERSION}"), 9.0, FAINT);
            ui.add_space(8.0);
            let (battery, color) = self
                .snap
                .battery
                .as_ref()
                .and_then(|b| b.capacity)
                .map(|c| (format!("{c}%"), if c <= 20 { RED } else { GREEN }))
                .unwrap_or_else(|| ("--".into(), FAINT));
            // Paint the battery and driver rows manually so they stay centred
            // in the narrow sidebar at every window size.
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
            let p = ui.painter();
            let font = FontId::proportional(9.5);
            let tw = p.layout_no_wrap(battery.clone(), font.clone(), color).size().x;
            let total = 18.0 + tw;
            let x = rect.center().x - total * 0.5;
            draw_icon(p, Icon::Battery, Pos2::new(x + 6.0, rect.center().y), 5.0, color);
            paint_text_truncated(
                p,
                Pos2::new(x + 18.0, rect.center().y),
                Align2::LEFT_CENTER,
                &battery,
                font,
                color,
                tw + 2.0,
            );
            ui.add_space(8.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
            let p = ui.painter();
            let dot_color = if self.snap.module_loaded { GREEN } else { ORANGE };
            let text = if self.snap.module_loaded { "driver" } else { "no driver" };
            let font = FontId::proportional(9.0);
            let tw = p
                .layout_no_wrap(
                    text.to_string(),
                    font.clone(),
                    if self.snap.module_loaded { MUTED } else { ORANGE },
                )
                .size()
                .x;
            let total = 12.0 + tw;
            let x = rect.center().x - total * 0.5;
            let c = Pos2::new(x + 5.0, rect.center().y);
            p.circle_filled(c, 3.5, dot_color);
            if self.snap.module_loaded {
                p.circle_stroke(c, 6.5, Stroke::new(1.0_f32, alpha(GREEN, 80)));
            }
            paint_text_truncated(
                p,
                Pos2::new(x + 15.0, rect.center().y),
                Align2::LEFT_CENTER,
                text,
                font,
                if self.snap.module_loaded { MUTED } else { ORANGE },
                tw + 2.0,
            );
        });
    }

    fn topbar(&mut self, ui: &mut Ui) {
        let mode_accent = mode_color(self.snap.profile.as_deref());
        // Reserve a bounded block for the machine identity so a long DMI model
        // name can never push the status chips off the right edge.
        let left_w = (ui.available_width() * 0.50).clamp(220.0, 540.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(left_w, 42.0), Layout::top_down(Align::LEFT), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(
                    egui::Label::new(RichText::new(&self.snap.system.model).font(font_bold(17.5)).color(TEXT))
                        .wrap_mode(egui::TextWrapMode::Truncate),
                );
                let driver = if self.snap.module_loaded {
                    "legion_laptop active"
                } else {
                    "legion_laptop not loaded"
                };
                label(ui, format!("{} mode  \u{b7}  {driver}", self.mode_label()), 10.8, MUTED);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if icon_button(ui, Icon::Settings, 32.0, "System and diagnostics").clicked() {
                    self.page = Page::System;
                }
                if icon_button(ui, Icon::Refresh, 32.0, "Reload hardware state").clicked() {
                    self.reload_all();
                    self.refresh_live();
                    self.toast("Hardware state reloaded", ToastKind::Info);
                }
                if ghost_button(ui, "Details", None, true).clicked() {
                    self.page = Page::System;
                }
                if let Some(b) = &self.snap.battery {
                    if let Some(cap) = b.capacity {
                        chip(
                            ui,
                            format!("{cap}%"),
                            if cap <= 20 { RED } else { GREEN },
                            Some(Icon::Battery),
                        );
                    }
                    if b.on_ac {
                        chip(ui, "AC", ACCENT_2, Some(Icon::Plug));
                    }
                }
                if let Some(t) = self.cpu_temp() {
                    chip(ui, format!("{t:.0}\u{b0}C"), temp_color(t), Some(Icon::Temp));
                }
                if self.writer.busy() {
                    ui.add(egui::Spinner::new().size(16.0).color(mode_accent));
                }
            });
        });
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.confirm else { return };
        let mut yes = false;
        let mut no = false;
        let modal = egui::Modal::new(egui::Id::new("confirm"))
            .backdrop_color(Color32::from_black_alpha(150))
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(rad(RADIUS))
                    .inner_margin(Margin::same(22))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 12],
                        blur: 36,
                        spread: 0,
                        color: Color32::from_black_alpha(160),
                    }),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                let color = if c.danger {
                    ORANGE
                } else {
                    mode_color(self.snap.profile.as_deref())
                };
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 19.0, alpha(color, 26));
                    draw_icon(
                        ui.painter(),
                        if c.danger { Icon::Warning } else { Icon::Info },
                        rect.center(),
                        10.0,
                        color,
                    );
                    ui.add_space(2.0);
                    ui.add(egui::Label::new(
                        RichText::new(&c.title).font(font_semibold(18.0)).color(TEXT),
                    ));
                });
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(&c.body).size(12.5).color(TEXT_SOFT)).wrap_mode(egui::TextWrapMode::Wrap));
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if ghost_button(ui, "Cancel", None, true).clicked() {
                        no = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if accent_button(ui, if c.danger { "Continue" } else { "Apply" }, None, true).clicked() {
                            yes = true;
                        }
                    });
                });
            });
        if yes {
            self.confirm_yes();
        } else if no || modal.should_close() {
            self.confirm = None;
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let mut open = true;
        egui::Window::new("About Legion Lite")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(80.0, 70.0), Sense::hover());
                    draw_legion_mark(ui.painter(), rect.center(), 27.0, TEXT);
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(
                        RichText::new("Legion Lite").font(font_bold(22.0)).color(TEXT),
                    ));
                    label(ui, format!("Version {VERSION}"), 11.5, MUTED);
                    ui.add_space(10.0);
                    ui.add(egui::Label::new(
                        RichText::new(
                            "A fast, native Linux control center for Lenovo Legion laptops. \
                             Uses the LenovoLegionLinux kernel module through sysfs only.",
                        )
                        .size(12.0)
                        .color(TEXT_SOFT),
                    ));
                    ui.add_space(12.0);
                    status_dot(
                        ui,
                        if self.snap.module_loaded { GREEN } else { ORANGE },
                        if self.snap.module_loaded {
                            "legion_laptop module detected"
                        } else {
                            "legion_laptop module not loaded"
                        },
                    );
                    ui.add_space(4.0);
                    label(
                        ui,
                        if self.root {
                            "Running as root (direct writes)"
                        } else if self.writer.helper_path().is_some() {
                            "Running as user (polkit helper for writes)"
                        } else {
                            "Running as user (read-only, helper missing)"
                        },
                        10.5,
                        FAINT,
                    );
                });
            });
        if !open {
            self.show_about = false;
        }
    }

    pub(crate) fn notice(&self, ui: &mut Ui) {
        let (color, text, icon_) = if !self.snap.module_loaded {
            (
                ORANGE,
                "legion_laptop is not loaded. Install LenovoLegionLinux, then run: sudo modprobe legion_laptop",
                Icon::Warning,
            )
        } else if !self.writer.can_write() {
            (
                YELLOW,
                "Read-only mode. legion-helper is missing: reinstall Legion Lite (or start it as root) to change settings.",
                Icon::Lock,
            )
        } else if !self.snap.fan_defaults && self.snap.curves.is_empty() {
            (MUTED, "This model does not expose editable fan curves.", Icon::Info)
        } else {
            return;
        };
        Frame::new()
            .fill(alpha(color, 18))
            .stroke(Stroke::new(1.0_f32, alpha(color, 70)))
            .corner_radius(rad(RADIUS))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 13.0, alpha(color, 24));
                    draw_icon(ui.painter(), icon_, rect.center(), 7.0, color);
                    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap_mode(egui::TextWrapMode::Wrap));
                });
            });
        ui.add_space(12.0);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // While the window is hidden there is nothing to draw and nobody to
        // draw it for: stop sampling sysfs and nvidia-smi, and wake only
        // occasionally so a minimized window is effectively idle.
        if ctx.input(|i| i.viewport().minimized).unwrap_or(false) {
            self.gpu.set_paused(true);
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        self.gpu.set_paused(false);

        self.poll();

        // Ctrl+1 … Ctrl+6 jump straight to a page.
        if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.shift) {
            for page in Page::ALL {
                if ctx.input(|i| i.key_pressed(page.shortcut_key())) {
                    self.page = page;
                    break;
                }
            }
        }

        // Keep global selection highlights in sync with the active power mode.
        let accent = mode_color(self.snap.profile.as_deref());
        ctx.style_mut(|style| {
            style.visuals.selection.bg_fill = alpha(accent, 70);
            style.visuals.selection.stroke = Stroke::new(1.0_f32, accent);
        });

        egui::SidePanel::left("nav")
            .exact_width(86.0)
            .resizable(false)
            .frame(Frame::new().fill(SIDEBAR).stroke(Stroke::new(1.0_f32, BORDER_SOFT)))
            .show(ctx, |ui| self.sidebar(ui));

        egui::TopBottomPanel::top("topbar")
            .exact_height(64.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(24, 10)))
            .show(ctx, |ui| {
                paint_background(ui.painter(), ui.max_rect());
                self.topbar(ui);
                let line_y = ui.max_rect().bottom() + 10.0;
                ui.painter().line_segment(
                    [
                        Pos2::new(ui.max_rect().left() - 24.0, line_y),
                        Pos2::new(ui.max_rect().right() + 24.0, line_y),
                    ],
                    Stroke::new(1.0_f32, BORDER_SOFT),
                );
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(24, 16)))
            .show(ctx, |ui| {
                paint_background(ui.painter(), ui.max_rect());
                egui::ScrollArea::vertical()
                    .id_salt(self.page.nav_label())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Keep cards clear of the scrollbar.
                        ui.set_width(ui.available_width() - 14.0);
                        match self.page {
                            Page::Home => self.page_home(ui),
                            Page::Performance => self.page_performance(ui),
                            Page::Fans => self.page_fans(ui),
                            Page::Battery => self.page_battery(ui),
                            Page::Lighting => self.page_lighting(ui),
                            Page::System => self.page_system(ui),
                        }
                    });
            });

        if let Some(t) = &self.toast {
            draw_toast(ctx, t, self.toast_now());
        }
        self.confirm_window(ctx);
        self.about_window(ctx);

        let animating = self.toast.is_some() || self.writer.busy() || self.confirm.is_some();
        if animating {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(POLL);
        }
        // Drop expired toasts.
        if let Some(t) = &self.toast {
            if self.toast_now() - t.born > 4.6 {
                self.toast = None;
            }
        }
    }
}
