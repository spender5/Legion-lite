//! Live system numbers for the dashboard: CPU/RAM/GPU load, battery, model
//! name and static system information. Parsing is separate from file access so
//! it can be unit-tested without hardware.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// -------------------------------------------------------------------- CPU --

/// First line of /proc/stat -> (idle ticks, total ticks).
pub fn parse_cpu_line(s: &str) -> Option<(u64, u64)> {
    let line = s.lines().next()?;
    let mut it = line.split_whitespace();
    if it.next()? != "cpu" {
        return None;
    }
    let v: Vec<u64> = it.filter_map(|x| x.parse().ok()).collect();
    if v.len() < 4 {
        return None;
    }
    let idle = v[3] + v.get(4).copied().unwrap_or(0); // idle + iowait
    let total: u64 = v.iter().take(8).sum(); // guest columns are already inside user/nice
    Some((idle, total))
}

pub struct CpuSampler {
    path: PathBuf,
    prev: Option<(u64, u64)>,
}

impl CpuSampler {
    pub fn new(root: impl AsRef<Path>) -> Self {
        CpuSampler {
            path: root.as_ref().join("proc/stat"),
            prev: None,
        }
    }

    /// Usage in percent since the previous call (None on the first call).
    pub fn sample(&mut self) -> Option<f32> {
        let cur = parse_cpu_line(&fs::read_to_string(&self.path).ok()?)?;
        let out = self.prev.and_then(|(pi, pt)| {
            let dt = cur.1.saturating_sub(pt);
            let di = cur.0.saturating_sub(pi);
            if dt == 0 {
                None
            } else {
                Some((100.0 * (1.0 - di as f32 / dt as f32)).clamp(0.0, 100.0))
            }
        });
        self.prev = Some(cur);
        out
    }
}

/// Highest current core clock in GHz.
pub fn cpu_freq_ghz(root: &Path) -> Option<f32> {
    // cpufreq policy directories are cheaper than walking every CPU.
    if let Ok(rd) = fs::read_dir(root.join("sys/devices/system/cpu/cpufreq")) {
        let mut best: Option<u64> = None;
        for e in rd.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("policy") {
                continue;
            }
            if let Some(k) = fs::read_to_string(e.path().join("scaling_cur_freq"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
            {
                best = Some(best.map_or(k, |b| b.max(k)));
            }
        }
        if best.is_some() {
            return best.map(|k| k as f32 / 1_000_000.0);
        }
    }

    let mut best: Option<u64> = None;
    for e in fs::read_dir(root.join("sys/devices/system/cpu")).ok()?.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        let Some(n) = name.strip_prefix("cpu") else { continue };
        if n.parse::<u32>().is_err() {
            continue;
        }
        let khz = fs::read_to_string(e.path().join("cpufreq/scaling_cur_freq"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
        if let Some(k) = khz {
            best = Some(best.map_or(k, |b| b.max(k)));
        }
    }
    best.map(|k| k as f32 / 1_000_000.0)
}

pub fn cpu_name(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("proc/cpuinfo")).ok()?;
    text.lines()
        .find_map(|l| {
            l.strip_prefix("model name")
                .and_then(|r| r.split_once(':').map(|(_, v)| v.trim()))
        })
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

pub fn cpu_count(root: &Path) -> usize {
    let mut count = 0;
    if let Ok(rd) = fs::read_dir(root.join("sys/devices/system/cpu")) {
        for e in rd.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name
                .strip_prefix("cpu")
                .map(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
            {
                count += 1;
            }
        }
    }
    if count == 0 {
        count = fs::read_to_string(root.join("proc/cpuinfo"))
            .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
            .unwrap_or(0);
    }
    count
}

// -------------------------------------------------------------------- RAM --

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub used_gib: f32,
    pub total_gib: f32,
    /// Swap in use / total (`None` when no swap is configured).
    pub swap_used_gib: Option<f32>,
    pub swap_total_gib: Option<f32>,
}

impl Memory {
    pub fn percent(&self) -> f32 {
        if self.total_gib <= 0.0 {
            0.0
        } else {
            (self.used_gib / self.total_gib * 100.0).clamp(0.0, 100.0)
        }
    }

    pub fn available_gib(&self) -> f32 {
        (self.total_gib - self.used_gib).max(0.0)
    }
}

pub fn parse_meminfo(s: &str) -> Option<Memory> {
    let (mut total, mut avail, mut swap_total, mut swap_free) = (None, None, None, None);
    for line in s.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("MemTotal:") => total = it.next().and_then(|v| v.parse::<f64>().ok()),
            Some("MemAvailable:") => avail = it.next().and_then(|v| v.parse::<f64>().ok()),
            Some("SwapTotal:") => swap_total = it.next().and_then(|v| v.parse::<f64>().ok()),
            Some("SwapFree:") => swap_free = it.next().and_then(|v| v.parse::<f64>().ok()),
            _ => {}
        }
    }
    let (t, a) = (total?, avail?);
    const KIB_PER_GIB: f64 = 1024.0 * 1024.0;
    let gib = |v: f64| (v / KIB_PER_GIB) as f32;
    Some(Memory {
        used_gib: gib((t - a).max(0.0)),
        total_gib: gib(t),
        swap_total_gib: swap_total.filter(|v| *v > 0.0).map(gib),
        swap_used_gib: swap_total
            .zip(swap_free)
            .filter(|(tot, _)| *tot > 0.0)
            .map(|(tot, free)| gib((tot - free).max(0.0))),
    })
}

pub fn read_memory(root: &Path) -> Option<Memory> {
    parse_meminfo(&fs::read_to_string(root.join("proc/meminfo")).ok()?)
}

// -------------------------------------------------------------------- GPU --

#[derive(Debug, Clone, PartialEq)]
pub struct GpuStats {
    pub util: f32,
    pub clock_mhz: Option<f32>,
    /// Graphics-core temperature (nvidia-smi `temperature.gpu`).
    pub temp_c: Option<f32>,
    /// Board power draw in watts (`power.draw`); `None` when not metered.
    pub power_w: Option<f32>,
    pub mem_used_mib: Option<f32>,
    pub mem_total_mib: Option<f32>,
    /// Performance state such as "P0" or "P8".
    pub pstate: Option<String>,
    /// Adapter name reported by nvidia-smi.
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpuState {
    /// No data (no supported GPU, polling disabled, or the tool is missing).
    Unknown,
    /// Discrete GPU is runtime-suspended. We do not touch it so it stays asleep.
    Asleep,
    Active(GpuStats),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpuInfo {
    pub vendor: String,
    pub device: Option<String>,
    pub pci: Option<String>,
}

/// Output of `nvidia-smi --query-gpu=utilization.gpu,clocks.gr,temperature.gpu,power.draw,memory.used,memory.total,pstate,name --format=csv,noheader,nounits`.
/// Older two-field output still parses (the extra fields stay `None`).
pub fn parse_nvidia_smi(s: &str) -> Option<GpuStats> {
    let line = s.lines().next()?;
    let f: Vec<&str> = line.split(',').map(|x| x.trim()).collect();
    let num = |i: usize| f.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
    Some(GpuStats {
        util: num(0)?,
        clock_mhz: num(1),
        temp_c: num(2),
        power_w: num(3),
        mem_used_mib: num(4),
        mem_total_mib: num(5),
        pstate: f.get(6).filter(|v| !v.is_empty() && **v != "N/A").map(|v| v.to_string()),
        name: f.get(7).filter(|v| !v.is_empty() && **v != "N/A").map(|v| v.to_string()),
    })
}

/// Whether the NVIDIA display device is awake. Reading `runtime_status` does not wake it.
/// `None` = no NVIDIA GPU. Drivers without runtime PM report "unsupported", treated as awake.
pub fn nvidia_runtime_active(root: &Path) -> Option<bool> {
    for e in fs::read_dir(root.join("sys/bus/pci/devices")).ok()?.flatten() {
        let p = e.path();
        let vendor = fs::read_to_string(p.join("vendor")).unwrap_or_default();
        let class = fs::read_to_string(p.join("class")).unwrap_or_default();
        if vendor.trim() != "0x10de" || !class.trim().starts_with("0x03") {
            continue; // 0x03xx = display/3D controller (skips the HDMI audio function)
        }
        let status = fs::read_to_string(p.join("power/runtime_status")).unwrap_or_default();
        return Some(!matches!(status.trim(), "suspended" | "suspending"));
    }
    None
}

/// amdgpu exposes load directly in sysfs.
pub fn amd_gpu_busy(root: &Path) -> Option<f32> {
    for e in fs::read_dir(root.join("sys/class/drm")).ok()?.flatten() {
        if let Ok(s) = fs::read_to_string(e.path().join("device/gpu_busy_percent")) {
            if let Ok(v) = s.trim().parse::<f32>() {
                return Some(v);
            }
        }
    }
    None
}

fn query_nvidia_smi() -> Option<GpuStats> {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu,clocks.gr,temperature.gpu,power.draw,memory.used,memory.total,pstate,name",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_nvidia_smi(&String::from_utf8_lossy(&out.stdout))
}

/// `use_smi = false` still detects "asleep" but never runs nvidia-smi.
pub fn probe_gpu(root: &Path, use_smi: bool) -> GpuState {
    match nvidia_runtime_active(root) {
        Some(false) => GpuState::Asleep,
        Some(true) if use_smi => query_nvidia_smi().map(GpuState::Active).unwrap_or(GpuState::Unknown),
        Some(true) => GpuState::Unknown,
        None => amd_gpu_busy(root)
            .map(|util| {
                GpuState::Active(GpuStats {
                    util,
                    clock_mhz: None,
                    temp_c: None,
                    power_w: None,
                    mem_used_mib: None,
                    mem_total_mib: None,
                    pstate: None,
                    name: None,
                })
            })
            .unwrap_or(GpuState::Unknown),
    }
}

/// Finds the first display-class PCI device and returns a friendly vendor name.
pub fn gpu_info(root: &Path) -> Option<GpuInfo> {
    let mut best: Option<GpuInfo> = None;
    let rd = fs::read_dir(root.join("sys/bus/pci/devices")).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        let vendor = fs::read_to_string(p.join("vendor")).unwrap_or_default();
        let class = fs::read_to_string(p.join("class")).unwrap_or_default();
        if !class.trim().starts_with("0x03") {
            continue;
        }
        let vendor = vendor.trim();
        let name = match vendor {
            "0x10de" => "NVIDIA",
            "0x1002" => "AMD",
            "0x8086" => "Intel",
            other => other,
        };
        let info = GpuInfo {
            vendor: name.to_string(),
            device: fs::read_to_string(p.join("device")).ok().map(|s| s.trim().to_string()),
            pci: p.file_name().map(|n| n.to_string_lossy().into_owned()),
        };
        // Prefer a discrete GPU over the integrated one when both exist.
        if name == "NVIDIA" || name == "AMD" {
            return Some(info);
        }
        best.get_or_insert(info);
    }
    best
}

/// Polls the GPU on a background thread so the UI never blocks on nvidia-smi.
///
/// Polling can be paused (for example while the window is minimized) so a
/// hidden window costs no process spawns at all.
pub struct GpuMonitor {
    state: Arc<Mutex<GpuState>>,
    use_smi: Arc<AtomicBool>,
    /// Milliseconds between probes (matches the GUI refresh setting,
    /// floored by the caller so nvidia-smi is never spawned too often).
    interval_ms: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
}

impl GpuMonitor {
    pub fn spawn(root: impl Into<PathBuf>) -> Self {
        let state = Arc::new(Mutex::new(GpuState::Unknown));
        let use_smi = Arc::new(AtomicBool::new(true));
        let interval_ms = Arc::new(AtomicU64::new(3000));
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let (s, u, interval_thread, stop_thread, paused_thread, root) = (
            state.clone(),
            use_smi.clone(),
            interval_ms.clone(),
            stop.clone(),
            paused.clone(),
            root.into(),
        );
        std::thread::Builder::new()
            .name("gpu-monitor".into())
            .spawn(move || {
                while !stop_thread.load(Ordering::Relaxed) {
                    if !paused_thread.load(Ordering::Relaxed) {
                        let next = probe_gpu(&root, u.load(Ordering::Relaxed));
                        if let Ok(mut g) = s.lock() {
                            *g = next;
                        }
                    }
                    // nvidia-smi is a real process spawn, so probe on the
                    // configured cadence (default 3 s). Short sleeps keep
                    // shutdown and interval changes snappy without spinning.
                    let chunks = (interval_thread.load(Ordering::Relaxed) / 100).max(1);
                    for _ in 0..chunks {
                        if stop_thread.load(Ordering::Relaxed) {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
            })
            .ok();
        GpuMonitor {
            state,
            use_smi,
            interval_ms,
            stop,
            paused,
        }
    }

    pub fn latest(&self) -> GpuState {
        self.state.lock().map(|g| g.clone()).unwrap_or(GpuState::Unknown)
    }

    pub fn set_use_smi(&self, on: bool) {
        self.use_smi.store(on, Ordering::Relaxed);
    }

    /// Set the probe cadence (clamped to 0.5-120 s). The GUI floors this
    /// at 3 s so a 1 s UI refresh never turns into 1 s nvidia-smi spawns.
    pub fn set_interval(&self, d: Duration) {
        self.interval_ms
            .store(d.as_millis().clamp(500, 120_000) as u64, Ordering::Relaxed);
    }

    pub fn use_smi(&self) -> bool {
        self.use_smi.load(Ordering::Relaxed)
    }

    /// Stop probing while the window is hidden. Resumes on the next poll cycle.
    pub fn set_paused(&self, on: bool) {
        self.paused.store(on, Ordering::Relaxed);
    }
}

impl Drop for GpuMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

// ----------------------------------------------------------------- battery --

#[derive(Debug, Clone, Default)]
pub struct Battery {
    pub name: String,
    pub present: bool,
    pub capacity: Option<u8>,
    pub status: String,
    pub energy_now_wh: Option<f32>,
    pub energy_full_wh: Option<f32>,
    pub energy_design_wh: Option<f32>,
    pub power_now_w: Option<f32>,
    pub voltage_v: Option<f32>,
    pub cycles: Option<u32>,
    pub on_ac: bool,
    /// Battery temperature in °C when the firmware reports one (`temp`, in
    /// tenths of a degree). Many batteries omit this attribute entirely.
    pub temp_c: Option<f32>,
    /// Instantaneous current in amperes (`current_now`), when reported.
    pub current_a: Option<f32>,
}

impl Battery {
    /// Signed power flow following the LOQVerse convention: positive while
    /// charging, negative while discharging, `None` when unmetered.
    pub fn flow_w(&self) -> Option<f32> {
        let p = self.power_now_w?;
        if self.discharging() {
            Some(-p)
        } else {
            Some(p)
        }
    }
}

impl Battery {
    pub fn health_percent(&self) -> Option<f32> {
        let full = self.energy_full_wh?;
        let design = self.energy_design_wh?;
        if design <= 0.0 {
            None
        } else {
            Some((full / design * 100.0).clamp(0.0, 200.0))
        }
    }

    pub fn time_remaining_min(&self) -> Option<u32> {
        let power = self.power_now_w?;
        if power <= 0.01 {
            return None;
        }
        let now = self.energy_now_wh?;
        let minutes = match self.status.as_str() {
            "Discharging" => now / power * 60.0,
            "Charging" => {
                let full = self.energy_full_wh?;
                (full - now).max(0.0) / power * 60.0
            }
            _ => return None,
        };
        Some(minutes.clamp(0.0, 24.0 * 60.0) as u32)
    }

    pub fn charging(&self) -> bool {
        self.status == "Charging"
    }

    pub fn discharging(&self) -> bool {
        self.status == "Discharging"
    }
}

pub fn read_battery(root: &Path) -> Option<Battery> {
    let base = root.join("sys/class/power_supply");
    let rd = fs::read_dir(&base).ok()?;
    let mut battery = None;
    let mut on_ac = false;
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let ty = fs::read_to_string(p.join("type")).unwrap_or_default().trim().to_string();
        if ty == "Mains" || ty == "USB" {
            if fs::read_to_string(p.join("online")).map(|s| s.trim() == "1").unwrap_or(false) {
                on_ac = true;
            }
            continue;
        }
        if ty != "Battery" || battery.is_some() {
            continue;
        }
        battery = Some(read_one_battery(&p, name));
    }
    let mut b = battery?;
    b.on_ac = on_ac;
    Some(b)
}

fn read_one_battery(p: &Path, name: String) -> Battery {
    let u = |f: &str| -> Option<u64> { fs::read_to_string(p.join(f)).ok().and_then(|s| s.trim().parse::<u64>().ok()) };
    let voltage_v = u("voltage_now").map(|v| v as f32 / 1_000_000.0);
    // Energy is in microwatt-hours on most laptops; some report charge in
    // microamp-hours, so fall back to charge * voltage.
    let mut now = u("energy_now").map(|v| v as f32 / 1_000_000.0);
    let mut full = u("energy_full").map(|v| v as f32 / 1_000_000.0);
    let mut design = u("energy_full_design").map(|v| v as f32 / 1_000_000.0);
    if now.is_none() && full.is_none() {
        let v = voltage_v.unwrap_or(0.0);
        let wh = |x: Option<u64>| x.map(|x| x as f32 / 1_000_000.0 * v);
        now = wh(u("charge_now"));
        full = wh(u("charge_full"));
        design = wh(u("charge_full_design"));
    }
    let power_now_w = u("power_now")
        .map(|v| v as f32 / 1_000_000.0)
        .or_else(|| {
            let current = u("current_now")? as f32 / 1_000_000.0;
            let v = voltage_v?;
            Some(current * v)
        })
        .filter(|v| *v > 0.0);
    Battery {
        name,
        present: u("present").unwrap_or(1) != 0,
        capacity: u("capacity").map(|v| v.min(100) as u8),
        status: fs::read_to_string(p.join("status")).unwrap_or_default().trim().to_string(),
        energy_now_wh: now,
        energy_full_wh: full,
        energy_design_wh: design,
        power_now_w,
        voltage_v,
        cycles: u("cycle_count").map(|v| v as u32),
        on_ac: false,
        // `temp` is in tenths of a degree C in the power-supply ABI.
        temp_c: u("temp").map(|v| v as f32 / 10.0).filter(|t| t.is_finite() && (0.0..=100.0).contains(t)),
        current_a: u("current_now").map(|v| v as f32 / 1_000_000.0),
    }
}

// ------------------------------------------------------- display & powercap --

/// A backlight device under `/sys/class/backlight`. `brightness` is the
/// settable attribute (usually root/video-writable, so the GUI writes it
/// through the polkit helper); `actual` is what the panel currently uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Backlight {
    pub name: String,
    pub path: std::path::PathBuf,
    pub brightness: u32,
    pub max: u32,
    pub actual: Option<u32>,
}

pub fn read_backlights(root: &Path) -> Vec<Backlight> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root.join("sys/class/backlight")) else {
        return out;
    };
    let num = |p: &Path| fs::read_to_string(p).ok().and_then(|s| s.trim().parse::<u32>().ok());
    for e in rd.flatten() {
        let p = e.path();
        let (Some(b), Some(m)) = (num(&p.join("brightness")), num(&p.join("max_brightness"))) else {
            continue;
        };
        if m == 0 {
            continue;
        }
        out.push(Backlight {
            name: e.file_name().to_string_lossy().into_owned(),
            path: p.join("brightness"),
            brightness: b.min(m),
            max: m,
            actual: num(&p.join("actual_brightness")).map(|v| v.min(m)),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// A DRM connector and the modes it advertises (`/sys/class/drm/*/modes`).
/// The first mode listed is the preferred one. Kernel/sysfs exposes no
/// refresh rate here, and switching modes is a compositor job on Wayland.
#[derive(Debug, Clone, PartialEq)]
pub struct Connector {
    pub name: String,
    pub connected: bool,
    pub modes: Vec<String>,
}

pub fn read_connectors(root: &Path) -> Vec<Connector> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root.join("sys/class/drm")) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(status) = fs::read_to_string(p.join("status")) else {
            continue;
        };
        let mut modes: Vec<String> = fs::read_to_string(p.join("modes"))
            .map(|s| {
                let mut v: Vec<String> = s
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| l.contains('x'))
                    .collect();
                v.dedup();
                v
            })
            .unwrap_or_default();
        modes.dedup();
        out.push(Connector {
            name: e.file_name().to_string_lossy().into_owned(),
            connected: status.trim() == "connected",
            modes,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Cumulative CPU-package energy from Intel RAPL (`energy_uj`, microjoules).
/// The caller differences successive readings over elapsed time to get watts.
/// Reading this file does not wake anything.
pub fn read_rapl_energy_uj(root: &Path) -> Option<u64> {
    fs::read_to_string(root.join("sys/class/powercap/intel-rapl:0/energy_uj"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
}

// ------------------------------------------------------------------ system --

#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub model: String,
    pub vendor: String,
    pub bios: String,
    pub kernel: String,
    pub os: String,
    pub hostname: String,
    pub cpu: String,
    pub cores: usize,
    pub memory_gib: f32,
    pub uptime_secs: u64,
}

pub fn read_system(root: &Path) -> SystemInfo {
    let dmi = |f: &str| -> Option<String> {
        let s = fs::read_to_string(root.join("sys/class/dmi/id").join(f)).ok()?;
        let s = s.trim().to_string();
        if s.is_empty() || s == "None" || s == "Default string" || s.starts_with("To Be Filled") {
            None
        } else {
            Some(s)
        }
    };
    let os = fs::read_to_string(root.join("etc/os-release"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
        })
        .unwrap_or_else(|| "Linux".into());
    let kernel = fs::read_to_string(root.join("proc/sys/kernel/osrelease"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let hostname = fs::read_to_string(root.join("proc/sys/kernel/hostname"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let uptime_secs = fs::read_to_string(root.join("proc/uptime"))
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .unwrap_or(0.0) as u64;
    SystemInfo {
        model: dmi("product_version")
            .or_else(|| dmi("product_family"))
            .or_else(|| dmi("product_name"))
            .unwrap_or_else(|| "Lenovo Legion".into()),
        vendor: dmi("sys_vendor").unwrap_or_else(|| "LENOVO".into()),
        bios: dmi("bios_version").unwrap_or_default(),
        kernel,
        os,
        hostname,
        cpu: cpu_name(root).unwrap_or_else(|| "CPU".into()),
        cores: cpu_count(root),
        memory_gib: read_memory(root).map(|m| m.total_gib).unwrap_or(0.0),
        uptime_secs,
    }
}

// ------------------------------------------------------------------- text ---

/// Marketing name from DMI (on Lenovo, `product_version` holds e.g. "Legion 5 15ARH05").
pub fn device_name(root: &Path) -> String {
    for f in ["product_version", "product_family", "product_name"] {
        if let Ok(s) = fs::read_to_string(root.join("sys/class/dmi/id").join(f)) {
            let s = s.trim();
            let lower = s.to_lowercase();
            if !s.is_empty() && lower != "none" && lower != "default string" && !lower.starts_with("to be filled") {
                return s.to_string();
            }
        }
    }
    "Lenovo Legion".to_string()
}

/// Friendly names for platform_profile values.
pub fn mode_label(raw: &str) -> String {
    match raw {
        "low-power" | "quiet" => "Quiet",
        "balanced" => "Balanced",
        "balanced-performance" => "Balanced+",
        "performance" => "Performance",
        "max-power" => "Max Power",
        "custom" => "Custom",
        other => other,
    }
    .to_string()
}

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

pub fn format_minutes(mins: u32) -> String {
    let h = mins / 60;
    let m = mins % 60;
    if h > 0 {
        format!("{h}h {m:02}m")
    } else {
        format!("{m}m")
    }
}
