//! Application state, polling, navigation and the global chrome (sidebar,
//! top bar, toasts, dialogs).

use crate::backend::{Job, JobKind, Writer};
use crate::settings::Prefs;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, Vec2,
};
use legion_core::stats::{self, Battery, CpuSampler, GpuInfo, GpuMonitor, GpuState, Memory, SystemInfo};
use legion_core::{is_root, FanCurve, Led, Legion, Sensors, Toggle};
use std::collections::VecDeque;
use std::path::Path;
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const SLOW_POLL: Duration = Duration::from_millis(5000);
const HISTORY: usize = 90;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Dashboard,
    Performance,
    Fans,
    Keyboard,
    Battery,
    Display,
    Settings,
}

impl Page {
    pub const ALL: [Page; 8] = [
        Page::Home,
        Page::Dashboard,
        Page::Performance,
        Page::Fans,
        Page::Keyboard,
        Page::Battery,
        Page::Display,
        Page::Settings,
    ];

    /// Stable lowercase key used by `--page`, `LEGION_LITE_PAGE` and the
    /// persisted start-page preference.
    pub fn key(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Dashboard => "dashboard",
            Page::Performance => "performance",
            Page::Fans => "fans",
            Page::Keyboard => "keyboard",
            Page::Battery => "battery",
            Page::Display => "display",
            Page::Settings => "settings",
        }
    }

    pub fn from_key(s: &str) -> Option<Page> {
        // `lighting` is a pre-rename key, accepted so old scripts keep
        // working. Unknown keys (including the removed diagnostics/cpu
        // pages) return None, so saved preferences fall back to Home.
        let p = match s.trim().to_ascii_lowercase().as_str() {
            "home" => Page::Home,
            "dashboard" => Page::Dashboard,
            "performance" | "power" => Page::Performance,
            "fans" => Page::Fans,
            "keyboard" | "lighting" => Page::Keyboard,
            "battery" => Page::Battery,
            "display" => Page::Display,
            "settings" => Page::Settings,
            _ => return None,
        };
        Some(p)
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Live overview of your Legion",
            Page::Dashboard => "Detailed live sensor readings",
            Page::Performance => "Power modes and thermal limits",
            Page::Fans => "Tune the firmware fan curves",
            Page::Keyboard => "Keyboard and chassis lighting",
            Page::Battery => "Charge, health and conservation",
            Page::Display => "Panel, brightness and GPU modes",
            Page::Settings => "Preferences and appearance",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::Dashboard => Icon::Dashboard,
            Page::Performance => Icon::Gauge,
            Page::Fans => Icon::Fan,
            Page::Keyboard => Icon::Keyboard,
            Page::Battery => Icon::Battery,
            Page::Display => Icon::Display,
            Page::Settings => Icon::Settings,
        }
    }

    pub fn nav_label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Dashboard => "Dashboard",
            Page::Performance => "Performance",
            Page::Fans => "Power & fans",
            Page::Keyboard => "Keyboard",
            Page::Battery => "Battery",
            Page::Display => "Display",
            Page::Settings => "Settings",
        }
    }

    /// Keyboard shortcut (Ctrl+1 … Ctrl+8) for quick navigation.
    pub fn shortcut_key(self) -> egui::Key {
        match self {
            Page::Home => egui::Key::Num1,
            Page::Dashboard => egui::Key::Num2,
            Page::Performance => egui::Key::Num3,
            Page::Fans => egui::Key::Num4,
            Page::Keyboard => egui::Key::Num5,
            Page::Battery => egui::Key::Num6,
            Page::Display => egui::Key::Num7,
            Page::Settings => egui::Key::Num8,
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
    pub backlights: Vec<legion_core::stats::Backlight>,
    pub connectors: Vec<legion_core::stats::Connector>,
}

/// Session statistics for one power sensor (LOQVerse's Power page table):
/// current reading plus min/max/average since the page was opened.
#[derive(Clone)]
pub struct PowerStat {
    pub label: String,
    pub current: Option<f32>,
    pub low: f32,
    pub high: f32,
    pub sum: f64,
    pub count: u64,
}

impl PowerStat {
    pub fn record(&mut self, w: f32) {
        if !w.is_finite() {
            return;
        }
        self.current = Some(w);
        self.low = self.low.min(w);
        self.high = self.high.max(w);
        self.sum += w as f64;
        self.count += 1;
    }
    pub fn avg(&self) -> Option<f32> {
        (self.count > 0).then(|| (self.sum / self.count as f64) as f32)
    }
}

pub struct Live {
    pub cpu_pct: f32,
    pub cpu_freq: Option<f32>,
    pub mem: Option<Memory>,
    pub sensors: Sensors,
    pub gpu: GpuState,
    /// CPU package watts from Intel RAPL (differenced energy counter).
    pub cpu_watts: Option<f32>,
    rapl_prev: Option<(u64, Instant)>,
    pub cpu_hist: VecDeque<f32>,
    pub cpu_temp_hist: VecDeque<f32>,
    pub gpu_hist: VecDeque<f32>,
    pub gpu_temp_hist: VecDeque<f32>,
    pub mem_hist: VecDeque<f32>,
    /// Session min/max/average per power sensor, for the Dashboard table.
    pub power_stats: Vec<PowerStat>,
    /// Signed battery flow extrema observed this session (+ charging).
    pub bat_flow_min: Option<f32>,
    pub bat_flow_max: Option<f32>,
}

impl Live {
    fn new() -> Self {
        Live {
            cpu_pct: 0.0,
            cpu_freq: None,
            mem: None,
            sensors: Sensors::default(),
            gpu: GpuState::Unknown,
            cpu_watts: None,
            rapl_prev: None,
            cpu_hist: VecDeque::with_capacity(HISTORY),
            cpu_temp_hist: VecDeque::with_capacity(HISTORY),
            gpu_hist: VecDeque::with_capacity(HISTORY),
            gpu_temp_hist: VecDeque::with_capacity(HISTORY),
            mem_hist: VecDeque::with_capacity(HISTORY),
            power_stats: Vec::new(),
            bat_flow_min: None,
            bat_flow_max: None,
        }
    }

    pub(crate) fn record_power(&mut self, label: &str, watts: Option<f32>) {
        let Some(w) = watts.filter(|w| w.is_finite()) else {
            // Keep the row current marker fresh: a sensor that stopped
            // reporting shows its last value dimmed rather than vanishing.
            return;
        };
        if let Some(row) = self.power_stats.iter_mut().find(|r| r.label == label) {
            row.record(w);
        } else if self.power_stats.len() < 64 {
            let mut row = PowerStat {
                label: label.to_string(),
                current: None,
                low: w,
                high: w,
                sum: 0.0,
                count: 0,
            };
            row.record(w);
            self.power_stats.push(row);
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

/// Case-insensitive profile-name equality ("performance" == "Performance").
pub(crate) fn same_profile(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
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
    pub(crate) settings: Prefs,
    pub(crate) settings_tab: usize,
    pub(crate) fullscreen: bool,
    /// Backlight slider drafts keyed by device name (Display page).
    pub(crate) bl_draft: std::collections::HashMap<String, u32>,
    /// User-initiated profile writes queued with the writer, in order, so a
    /// result can be matched to the switch that caused it (engine start).
    pub(crate) pending_profiles: VecDeque<String>,
    /// Engine-start animation state (Home dials, Performance/Custom only).
    pub(crate) engine_start: Option<Instant>,
    pub(crate) engine_strength: f32,
    pub(crate) engine_dur: f32,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install(&cc.egui_ctx);
        let lll = Legion::detect();
        let root = is_root();
        let writer = Writer::new(lll.clone());
        let settings = Prefs::load();
        // Start page: CLI/env override wins over the saved preference.
        let page = std::env::var("LEGION_LITE_PAGE")
            .ok()
            .and_then(|v| Page::from_key(&v))
            .or_else(|| Page::from_key(&settings.start_page))
            .unwrap_or(Page::Home);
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
            settings_tab: 0,
            fullscreen: false,
            bl_draft: std::collections::HashMap::new(),
            pending_profiles: VecDeque::new(),
            engine_start: None,
            engine_strength: 1.0,
            engine_dur: 0.68,
            settings,
        };
        app.reload_all();
        app.cpu.sample(); // prime the delta so the first real reading is meaningful
        app.refresh_live();
        app.gpu.set_use_smi(app.settings.monitor_gpu);
        app.use_smi = app.settings.monitor_gpu;
        app.apply_prefs_to_theme();
        app
    }

    /// Push preference-backed globals (temperature unit, reduced motion)
    /// into the thread-local theme state painters read.
    pub(crate) fn apply_prefs_to_theme(&self) {
        set_temp_unit_fahrenheit(self.settings.temp_fahrenheit);
        set_reduced_motion(self.settings.reduced_motion);
        set_reduce_rendering(self.settings.reduce_rendering);
        // GPU probe cadence follows the refresh setting, floored at 3 s so
        // a 1 s UI refresh never means 1 s nvidia-smi spawns.
        self.gpu
            .set_interval(Duration::from_secs(self.settings.poll_secs.max(3) as u64));
    }

    pub(crate) fn save_settings(&mut self) {
        self.settings.save();
        self.apply_prefs_to_theme();
        self.gpu.set_use_smi(self.settings.monitor_gpu);
        self.use_smi = self.settings.monitor_gpu;
    }

    /// (strength, duration) for the engine-start animation, or `None` for
    /// profiles that never trigger it (Balanced, Quiet, ...).
    pub(crate) fn engine_params(name: &str) -> Option<(f32, f32)> {
        let m = name.to_ascii_lowercase();
        if m.contains("performance") || m.contains("perf") {
            Some((1.0, 0.68))
        } else if m.contains("custom") {
            Some((0.75, 0.60))
        } else {
            None
        }
    }

    /// Engine-start frame at this instant: `(dial offset px, glow 0..1,
    /// optional (sweep start angle deg, sweep alpha 0..1))`. Vibration is
    /// damped over the first ~0.3 s (<=1.6 px), the glow pulse peaks
    /// mid-animation and one light sweep travels the outer ring. Usage
    /// values are never altered — this only offsets/paints the dials.
    pub(crate) fn engine_frame(&self) -> Option<(Vec2, f32, Option<(f32, f32)>)> {
        if self.settings.reduced_motion || reduced_motion() {
            return None;
        }
        let start = self.engine_start?;
        let t = start.elapsed().as_secs_f32();
        if t >= self.engine_dur {
            return None;
        }
        let strength = self.engine_strength;
        // Damped turning-over vibration.
        let vib_dur = 0.30_f32;
        let offset = if t < vib_dur {
            let e = 1.0 - t / vib_dur;
            let e = e * e * (3.0 - 2.0 * e);
            let amp = 1.6 * strength * e;
            Vec2::new((t * 56.0).sin() * amp, (t * 47.0).sin() * amp * 0.55)
        } else {
            Vec2::ZERO
        };
        // Soft glow pulse following the crank.
        let gp = ((t - 0.06) / 0.52).clamp(0.0, 1.0);
        let glow = (gp * std::f32::consts::PI).sin() * strength;
        // One light sweep around the outer ring.
        let sp = ((t - 0.16) / 0.40).clamp(0.0, 1.0);
        let sweep = if sp > 0.0 && sp < 1.0 {
            Some((-90.0 + 360.0 * sp, (sp * std::f32::consts::PI).sin() * strength))
        } else {
            None
        };
        Some((offset, glow, sweep))
    }

    pub(crate) fn engine_active(&self) -> bool {
        self.engine_frame().is_some()
    }

    pub(crate) fn poll_interval(&self) -> Duration {
        Duration::from_secs(self.settings.poll_secs.max(1) as u64)
    }

    /// Accent colour for this frame: the Settings override, or the animated
    /// mode colour when set to auto.
    pub(crate) fn accent_target(&self) -> Color32 {
        match self.settings.accent.as_str() {
            "blue" => MODE_QUIET,
            "red" => MODE_PERFORMANCE,
            "orange" => MODE_EXTREME,
            "purple" => MODE_CUSTOM,
            "white" => MODE_BALANCED,
            _ => mode_color(self.snap.profile.as_deref()),
        }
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
        self.snap.backlights = stats::read_backlights(Path::new("/"));
        self.snap.connectors = stats::read_connectors(Path::new("/"));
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
        // CPU package watts from the RAPL energy counter: difference two
        // cumulative microjoule readings over the elapsed wall time. The
        // counter wraps at max_energy_range_uj; a wrap just yields no
        // reading for one poll instead of a bogus spike (clamped below).
        if let Some(energy) = stats::read_rapl_energy_uj(Path::new("/")) {
            let now = Instant::now();
            if let Some((prev, at)) = self.live.rapl_prev {
                let dt = now.duration_since(at).as_secs_f32();
                if dt >= 0.4 {
                    let delta = energy.wrapping_sub(prev) as f64;
                    let watts = (delta / 1_000_000.0) / dt as f64;
                    if (0.0..=400.0).contains(&watts) {
                        self.live.cpu_watts = Some(watts as f32);
                    }
                }
            }
            self.live.rapl_prev = Some((energy, now));
        }
        self.live.record_power("CPU package", self.live.cpu_watts);
        if let GpuState::Active(g) = &self.live.gpu {
            self.live.record_power("Discrete GPU", g.power_w);
        }
        if let Some(b) = &self.snap.battery {
            self.live.record_power("Battery flow", b.flow_w());
        }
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
        self.snap.backlights = stats::read_backlights(Path::new("/"));
        // Session extrema for signed battery flow (LOQVerse Battery page).
        if let Some(f) = self.snap.battery.as_ref().and_then(|b| b.flow_w()) {
            self.live.bat_flow_min = Some(self.live.bat_flow_min.map_or(f, |m| m.min(f)));
            self.live.bat_flow_max = Some(self.live.bat_flow_max.map_or(f, |m| m.max(f)));
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if self.last_poll.elapsed() >= self.poll_interval() {
            self.last_poll = Instant::now();
            self.refresh_live();
        }
        if self.last_slow.elapsed() >= SLOW_POLL {
            self.last_slow = Instant::now();
            self.refresh_slow();
        }
        // (requested profile, was it already active before this switch?)
        let mut user_profile_ok: Option<(String, bool)> = None;
        for r in self.writer.poll() {
            match r.result {
                Ok(msg) => {
                    self.toast(msg, ToastKind::Success);
                    match r.kind {
                        JobKind::Profile => {
                            if let Some(raw) = self.pending_profiles.pop_front() {
                                let already = self
                                    .snap
                                    .profile
                                    .as_deref()
                                    .map(|cur| same_profile(cur, &raw))
                                    .unwrap_or(false);
                                user_profile_ok = Some((raw, already));
                            }
                            self.request_reload(Reload::All);
                        }
                        JobKind::Toggle => self.request_reload(Reload::Toggles),
                        JobKind::Curves => self.request_reload(Reload::Curves),
                        JobKind::Led => self.request_reload(Reload::Leds),
                        JobKind::GpuMode => self.request_reload(Reload::All),
                        JobKind::FanDefaults => self.request_reload(Reload::Curves),
                        JobKind::Backlight => self.refresh_slow(),
                    }
                }
                Err(e) => {
                    if r.kind == JobKind::Profile {
                        self.pending_profiles.pop_front();
                    }
                    self.toast(e, ToastKind::Error);
                }
            }
        }
        self.apply_reload();
        if let Some((raw, already)) = user_profile_ok {
            // A user-initiated switch replaces the generic mode motion: mark
            // the new profile as already seen so only the engine-start
            // pulse (Performance/Custom) animates the Home dials.
            if let Some(cur) = self.snap.profile.clone() {
                crate::widgets::mark_mode_motion_seen(ctx, &cur);
            }
            if already {
                // Nothing actually changed: no animation.
            } else if let Some((strength, dur)) = Self::engine_params(&raw) {
                if !self.settings.reduced_motion {
                    // Restart rather than stack on rapid switching.
                    self.engine_start = Some(Instant::now());
                    self.engine_strength = strength;
                    self.engine_dur = dur;
                }
            } else {
                // Balanced/Quiet (or any other profile): cancel, never start.
                self.engine_start = None;
            }
        }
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
        // Errors always surface; success/info toasts honour the setting.
        if !self.settings.toasts && kind != ToastKind::Error {
            return;
        }
        let now = self.started.elapsed().as_secs_f64() + 0.001;
        self.toast = Some(Toast::new(text, kind, now));
    }

    fn toast_now(&self) -> f64 {
        self.started.elapsed().as_secs_f64() + 0.001
    }

    // ------------------------------------------------------------- actions --

    pub(crate) fn send(&mut self, job: Job) {
        let profile_name = match &job {
            Job::Profile(name) => Some(name.clone()),
            _ => None,
        };
        if !self.writer.can_write() {
            self.toast(
                "Read-only: legion-helper is not installed. Reinstall Legion Lite (or start it as root) to change settings.",
                ToastKind::Error,
            );
            return;
        }
        match self.writer.send(job) {
            Ok(()) => {
                if let Some(name) = profile_name {
                    self.pending_profiles.push_back(name);
                }
            }
            Err(e) => self.toast(e, ToastKind::Error),
        }
    }

    pub(crate) fn ask_profile(&mut self, name: String) {
        // Re-selecting the active profile is a no-op (and never animates).
        if self.snap.profile.as_deref().map(|cur| same_profile(cur, &name)).unwrap_or(false) {
            return;
        }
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
            ConfirmAction::Profile(name) => {
                if !self.snap.profile.as_deref().map(|cur| same_profile(cur, &name)).unwrap_or(false) {
                    self.send(Job::Profile(name));
                }
            }
            ConfirmAction::Toggle { name, on } => self.send(Job::Toggle { name, on }),
            ConfirmAction::Curves => self.send(Job::Curves(self.snap.curves.clone())),
            ConfirmAction::FanDefaults(profile) => self.send(Job::FanDefaults(profile)),
            ConfirmAction::GpuMode(mode) => self.send(Job::GpuMode(mode)),
        }
    }

    // --------------------------------------------------------------- chrome --

    fn sidebar(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let full = ui.max_rect();
        let accent = ac();
        let p = ui.painter().clone();
        p.rect_filled(full, 0.0, SIDEBAR);
        p.vline(full.right(), full.y_range(), Stroke::new(1.0_f32, BORDER_SOFT));

        // Wordmark + accent tagline.
        let brand = ui.allocate_exact_size(Vec2::new(w, 60.0), Sense::hover()).0;
        let bp = |x: f32, y: f32| Pos2::new(brand.left() + x, brand.top() + y);
        p.add(Shape::convex_polygon(
            vec![bp(20.0, 40.0), bp(26.0, 22.0), bp(34.0, 22.0), bp(28.0, 40.0)],
            accent,
            Stroke::NONE,
        ));
        p.text(
            Pos2::new(brand.left() + 44.0, brand.top() + 27.0),
            Align2::LEFT_CENTER,
            "LEGION LITE",
            FontId::monospace(18.0),
            TEXT,
        );
        p.text(
            Pos2::new(brand.left() + 45.0, brand.top() + 46.0),
            Align2::LEFT_CENTER,
            "LINUX  CONTROL",
            FontId::monospace(8.5),
            accent,
        );

        ui.add_space(12.0);

        // Navigation rows.
        for page in Page::ALL {
            let (row, resp) = ui.allocate_exact_size(Vec2::new(w, 42.0), Sense::click());
            let resp = resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(page.subtitle());
            let active = self.page == page;
            let hover = resp.hovered();
            let ht = ui.ctx().animate_bool_with_time(resp.id.with("hover"), hover, 0.12);
            let at = ui.ctx().animate_bool_with_time(resp.id.with("active"), active, 0.16);
            let bg = row.shrink2(Vec2::new(8.0, 2.0));
            if ht + at > 0.01 {
                p.rect_filled(bg, rad(4), Color32::from_white_alpha((9.0 * ht + 6.0 * at) as u8));
                p.rect_filled(bg, rad(4), accent.gamma_multiply(0.05 * at));
            }
            if at > 0.01 {
                let rail_h = 22.0 * at;
                p.rect_filled(
                    Rect::from_center_size(Pos2::new(row.left() + 11.0, row.center().y), Vec2::new(3.0, rail_h)),
                    rad(2),
                    accent,
                );
            }
            let icon_color = if active {
                accent
            } else if hover {
                TEXT_SOFT
            } else {
                MUTED
            };
            draw_icon(&p, page.icon(), Pos2::new(row.left() + 29.0, row.center().y), 8.4, icon_color);
            p.text(
                Pos2::new(row.left() + 50.0, row.center().y),
                Align2::LEFT_CENTER,
                page.nav_label(),
                if active {
                    font_semibold(14.0)
                } else {
                    FontId::proportional(14.0)
                },
                if active {
                    TEXT
                } else if hover {
                    TEXT_SOFT
                } else {
                    MUTED
                },
            );
            if resp.clicked() {
                self.page = page;
            }
        }

        // Footer: power/driver status and global actions.
        let mut reload = false;
        let mut open_settings = false;
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(RichText::new(format!("v{VERSION}")).font(FontId::monospace(9.5)).color(FAINT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(10.0);
                    if icon_button(ui, Icon::Settings, 28.0, "Settings").clicked() {
                        open_settings = true;
                    }
                    if icon_button(ui, Icon::Refresh, 28.0, "Reload hardware state").clicked() {
                        reload = true;
                    }
                    if self.writer.busy() {
                        ui.add_space(6.0);
                        ui.add(egui::Spinner::new().size(15.0).color(accent));
                    }
                });
            });
            ui.add_space(9.0);
            let (driver_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 15.0), Sense::hover());
            let driver_ok = self.snap.module_loaded;
            let dc = if driver_ok { GREEN } else { ORANGE };
            let ddot = Pos2::new(driver_rect.left() + 21.0, driver_rect.center().y);
            ui.painter().circle_filled(ddot, 3.0, dc);
            ui.painter().text(
                ddot + Vec2::new(11.0, 0.0),
                Align2::LEFT_CENTER,
                if driver_ok {
                    "legion_laptop active"
                } else {
                    "driver unavailable"
                },
                FontId::proportional(10.0),
                if driver_ok { MUTED } else { ORANGE },
            );
            ui.add_space(5.0);
            let (power_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
            let (power_text, power_color) = match &self.snap.battery {
                Some(b) if b.on_ac => ("AC connected".to_string(), GREEN),
                Some(_) => ("On battery".to_string(), MUTED),
                None => ("Power unavailable".to_string(), FAINT),
            };
            let pdot = Pos2::new(power_rect.left() + 21.0, power_rect.center().y);
            ui.painter().circle_filled(pdot, 3.2, power_color);
            ui.painter().text(
                pdot + Vec2::new(11.0, 0.0),
                Align2::LEFT_CENTER,
                power_text,
                FontId::proportional(11.5),
                MUTED,
            );
        });
        if reload {
            self.reload_all();
            self.refresh_live();
            self.toast("Hardware state reloaded", ToastKind::Info);
        }
        if open_settings {
            self.page = Page::Settings;
        }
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

        self.poll(ctx);

        // Ctrl+1 … Ctrl+8 jump straight to a page.
        if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.shift) {
            for page in Page::ALL {
                if ctx.input(|i| i.key_pressed(page.shortcut_key())) {
                    self.page = page;
                    break;
                }
            }
        }

        // F11 toggles fullscreen, as in LOQVerse.
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }

        // The whole interface accent follows the active firmware mode and
        // glides between colours when Fn+Q (or a click) changes it (unless
        // the user pinned an accent colour in Settings).
        let target = self.accent_target();
        let ar = ctx.animate_value_with_time(egui::Id::new("accent-r"), target.r() as f32, 0.45);
        let ag = ctx.animate_value_with_time(egui::Id::new("accent-g"), target.g() as f32, 0.45);
        let ab = ctx.animate_value_with_time(egui::Id::new("accent-b"), target.b() as f32, 0.45);
        let accent = Color32::from_rgb(ar.round() as u8, ag.round() as u8, ab.round() as u8);
        set_accent(accent);
        apply_dynamic_style(ctx, accent);

        // Page entrance fade (LOQVerse-style quick opacity rise).
        let entrance_id = egui::Id::new("page-entrance");
        let now = ctx.input(|i| i.time);
        let entrance_active = !self.settings.reduced_motion
            && ctx.data_mut(|d| match d.get_temp::<(Page, f64)>(entrance_id) {
                Some((p, start)) if p == self.page => now - start < 0.26,
                _ => {
                    d.insert_temp(entrance_id, (self.page, now));
                    true
                }
            });

        let nav_w = (ctx.screen_rect().width() * 0.155).clamp(168.0, 202.0);
        egui::SidePanel::left("nav")
            .exact_width(nav_w)
            .resizable(false)
            .frame(Frame::new().fill(SIDEBAR))
            .show(ctx, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin {
                left: 22,
                right: 18,
                top: 16,
                bottom: 18,
            }))
            .show(ctx, |ui| {
                // Ambient mode-coloured glow behind the page content.
                let glow_y = if self.page == Page::Home { 0.05 } else { 0.32 };
                mode_glow(ui.painter(), ui.max_rect(), accent, glow_y);
                egui::ScrollArea::vertical()
                    .id_salt(self.page.nav_label())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Quick fade-in whenever the page changes.
                        let t = ui.ctx().input(|i| i.time);
                        let start = ui
                            .ctx()
                            .data(|d| d.get_temp::<(Page, f64)>(entrance_id).map(|(_, s)| s).unwrap_or(t - 1.0));
                        let ep = ((t - start) / 0.24).clamp(0.0, 1.0) as f32;
                        let ep = ep * ep * (3.0 - 2.0 * ep);
                        if self.settings.reduced_motion {
                            ui.set_opacity(1.0);
                        } else {
                            ui.set_opacity(0.30 + 0.70 * ep);
                        }
                        // Keep cards clear of the scrollbar.
                        ui.set_width(ui.available_width() - 12.0);
                        match self.page {
                            Page::Home => self.page_home(ui),
                            Page::Dashboard => self.page_dashboard(ui),
                            Page::Performance => self.page_performance(ui),
                            Page::Fans => self.page_fans(ui),
                            Page::Keyboard => self.page_lighting(ui),
                            Page::Battery => self.page_battery(ui),
                            Page::Display => self.page_display(ui),
                            Page::Settings => self.page_settings(ui),
                        }
                    });
            });

        if let Some(t) = &self.toast {
            draw_toast(ctx, t, self.toast_now());
        }
        self.confirm_window(ctx);
        self.about_window(ctx);

        let animating = self.toast.is_some()
            || self.writer.busy()
            || self.confirm.is_some()
            || entrance_active
            || mode_motion_active()
            || self.engine_active();
        if animating {
            ctx.request_repaint_after(Duration::from_millis(8));
        } else {
            ctx.request_repaint_after(self.poll_interval());
        }
        // Drop expired toasts.
        if let Some(t) = &self.toast {
            if self.toast_now() - t.born > 4.6 {
                self.toast = None;
            }
        }
    }
}
