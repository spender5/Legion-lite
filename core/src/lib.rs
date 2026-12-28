//! Thin, dependency-free access layer for the LenovoLegionLinux kernel module
//! (`legion_laptop`). Everything goes through sysfs, so no ioctl or unsafe code
//! is needed. A `root` prefix lets the whole thing run against a fake tree in
//! tests.
//!
//! The crate deliberately has no dependencies: it builds and tests offline and
//! is shared by the GUI and the small `legion-cli` / `legion-helper` binaries.

pub mod geom;
pub mod stats;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- errors ----

#[derive(Debug)]
pub enum Error {
    Io { path: PathBuf, source: io::Error },
    Missing(String),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { path, source } => {
                if source.kind() == io::ErrorKind::PermissionDenied {
                    write!(f, "{}: permission denied", path.display())
                } else {
                    write!(f, "{}: {}", path.display(), source)
                }
            }
            Error::Missing(what) => write!(f, "not available on this machine: {what}"),
            Error::Invalid(what) => write!(f, "invalid value: {what}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

fn io_err(path: &Path, source: io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn read_trim(path: &Path) -> Result<String> {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .map_err(|e| io_err(path, e))
}

fn write_str(path: &Path, value: &str) -> Result<()> {
    if value.contains('\n') || value.contains('\0') {
        return Err(Error::Invalid("value contains a newline or NUL".into()));
    }
    fs::write(path, value).map_err(|e| io_err(path, e))
}

fn read_int(path: &Path) -> Option<i64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_u64(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn first_dir(root: &Path, rels: &[&str]) -> Option<PathBuf> {
    rels.iter().map(|p| root.join(p)).find(|p| p.is_dir())
}

// ------------------------------------------------------------------ types ---

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub label: String,
    /// Fans: RPM. Temperatures: degrees Celsius.
    pub value: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Sensors {
    pub fans: Vec<Reading>,
    pub temps: Vec<Reading>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurvePoint {
    pub index: u32,
    /// 0..=255 (the hwmon PWM scale; the firmware rounds to its own levels).
    pub pwm: Option<u32>,
    pub temp: Option<i32>,
    pub temp_hyst: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FanCurve {
    pub fan: u32,
    pub points: Vec<CurvePoint>,
}

/// One sysfs write. Keeping writes as values lets the GUI batch them through
/// the polkit helper without running the whole UI as root.
#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub path: PathBuf,
    pub value: String,
}

impl Write {
    pub fn new(path: impl Into<PathBuf>, value: impl ToString) -> Self {
        Write {
            path: path.into(),
            value: value.to_string(),
        }
    }
}

/// An on/off switch exposed by the driver (or by ideapad-laptop for Fn lock).
#[derive(Debug, Clone)]
pub struct Toggle {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub on: bool,
    /// Changes fan behaviour or firmware state; ask before flipping.
    pub dangerous: bool,
    pub path: PathBuf,
}

/// A brightness LED (keyboard, lid logo, rear I/O).
#[derive(Debug, Clone)]
pub struct Led {
    /// Stable id, e.g. `platform::kbd_backlight_1`.
    pub id: String,
    pub label: String,
    pub path: PathBuf,
    pub brightness: u8,
    pub max: u8,
}

// ------------------------------------------------------------ toggle specs --

struct ToggleSpec {
    name: &'static str,
    label: &'static str,
    description: &'static str,
    /// File below the legion driver directory.
    driver_file: &'static str,
    /// File below the ideapad VPC2004 directory, when the driver does not
    /// expose the attribute itself.
    vpc_file: Option<&'static str>,
    dangerous: bool,
}

const TOGGLE_SPECS: &[ToggleSpec] = &[
    ToggleSpec {
        name: "fan_fullspeed",
        label: "Maximum fan speed",
        description: "Runs both fans at full speed. The driver only allows this in Custom mode.",
        driver_file: "fan_fullspeed",
        vpc_file: None,
        dangerous: true,
    },
    ToggleSpec {
        name: "fan_unlock",
        label: "Fan unlock",
        description: "Lets the embedded controller run the fans outside its default limits.",
        driver_file: "fan_unlock",
        vpc_file: None,
        dangerous: true,
    },
    ToggleSpec {
        name: "battery_conservation",
        label: "Battery conservation",
        description: "Stops charging at about 60% to extend battery life.",
        driver_file: "battery_conservation",
        vpc_file: Some("conservation_mode"),
        dangerous: false,
    },
    ToggleSpec {
        name: "rapidcharge",
        label: "Rapid charge",
        description: "Charges the battery faster when connected to AC.",
        driver_file: "rapidcharge",
        vpc_file: None,
        dangerous: false,
    },
    ToggleSpec {
        name: "fn_lock",
        label: "Fn lock",
        description: "Locks the top row to function keys by default.",
        driver_file: "fn_lock",
        vpc_file: Some("fn_lock"),
        dangerous: false,
    },
    ToggleSpec {
        name: "touchpad",
        label: "Touchpad",
        description: "Enables the built-in touchpad.",
        driver_file: "touchpad",
        vpc_file: Some("touchpad"),
        dangerous: false,
    },
    ToggleSpec {
        name: "camera_power",
        label: "Camera",
        description: "Powers the built-in camera.",
        driver_file: "camera_power",
        vpc_file: Some("camera_power"),
        dangerous: false,
    },
    ToggleSpec {
        name: "winkey",
        label: "Windows key",
        description: "Enables the Windows key.",
        driver_file: "winkey",
        vpc_file: None,
        dangerous: false,
    },
    ToggleSpec {
        name: "gsync",
        label: "G-Sync",
        description: "Toggles the panel's variable refresh feature.",
        driver_file: "gsync",
        vpc_file: None,
        dangerous: false,
    },
];

// ----------------------------------------------------------------- Legion ---

#[derive(Debug, Clone)]
pub struct Legion {
    root: PathBuf,
    hwmon: Option<PathBuf>,
    driver_dir: Option<PathBuf>,
    vpc_dir: Option<PathBuf>,
    profile_path: Option<PathBuf>,
    profile_choices_path: Option<PathBuf>,
}

impl Legion {
    pub fn detect() -> Self {
        Self::detect_in("/")
    }

    pub fn detect_in(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        let hwmon = find_hwmon(&root.join("sys/class/hwmon"));
        let driver_dir = first_dir(
            &root,
            &[
                "sys/devices/platform/legion",
                "sys/module/legion_laptop/drivers/platform:legion/legion",
                "sys/module/legion_laptop/drivers/platform:legion/PNP0C09:00",
                "sys/bus/platform/devices/PNP0C09:00",
                "sys/devices/platform/PNP0C09:00",
            ],
        );
        let vpc_dir = first_dir(
            &root,
            &[
                "sys/bus/platform/devices/VPC2004:00",
                "sys/devices/platform/VPC2004:00",
                "sys/bus/platform/drivers/ideapad_acpi/VPC2004:00",
            ],
        );
        let (profile_path, profile_choices_path) = find_profile(&root, driver_dir.as_deref());
        Legion {
            root,
            hwmon,
            driver_dir,
            vpc_dir,
            profile_path,
            profile_choices_path,
        }
    }

    pub fn module_loaded(&self) -> bool {
        self.root.join("sys/module/legion_laptop").is_dir() || self.hwmon.is_some()
    }

    pub fn has_hwmon(&self) -> bool {
        self.hwmon.is_some()
    }

    pub fn hwmon_dir(&self) -> Option<&Path> {
        self.hwmon.as_deref()
    }

    pub fn driver_dir(&self) -> Option<&Path> {
        self.driver_dir.as_deref()
    }

    pub fn vpc_dir(&self) -> Option<&Path> {
        self.vpc_dir.as_deref()
    }

    pub fn profile_path(&self) -> Option<&Path> {
        self.profile_path.as_deref()
    }

    // ------------------------------------------------------ power profile --

    pub fn profile(&self) -> Result<String> {
        let path = self
            .profile_path
            .as_ref()
            .ok_or_else(|| Error::Missing("platform_profile".into()))?;
        read_trim(path)
    }

    pub fn profile_choices(&self) -> Result<Vec<String>> {
        let path = self
            .profile_choices_path
            .as_ref()
            .ok_or_else(|| Error::Missing("platform_profile_choices".into()))?;
        Ok(read_trim(path)?.split_whitespace().map(String::from).collect())
    }

    pub fn profile_write(&self, name: &str) -> Result<Write> {
        let path = self
            .profile_path
            .as_ref()
            .ok_or_else(|| Error::Missing("platform_profile".into()))?;
        if let Ok(choices) = self.profile_choices() {
            if !choices.is_empty() && !choices.iter().any(|c| c == name) {
                return Err(Error::Invalid(format!("'{name}' (choices: {})", choices.join(", "))));
            }
        }
        Ok(Write::new(path, name))
    }

    pub fn set_profile(&self, name: &str) -> Result<()> {
        let w = self.profile_write(name)?;
        write_str(&w.path, &w.value)
    }

    // ----------------------------------------------------------- GPU mode --

    /// Returns the current GPU mode from the driver.
    ///
    /// Legoion's WMI interface exposes:
    /// * `0` — default / hybrid (Optimus), the usual Linux mode
    /// * `1` — iGPU only (longest battery life, dGPU powered down)
    /// * `2` — auto (firmware decides; on Windows this is "dGPU mode")
    ///
    /// `issupportigpumode` is a bitmask of the modes the firmware accepts.
    pub fn gpu_mode(&self) -> Option<u32> {
        let dir = self.driver_dir.as_ref()?;
        read_int(&dir.join("igpumode")).map(|v| v.max(0) as u32)
    }

    /// Bitmask of supported GPU modes (`issupportigpumode`).
    pub fn gpu_mode_support(&self) -> Option<u32> {
        let dir = self.driver_dir.as_ref()?;
        read_int(&dir.join("issupportigpumode")).map(|v| v.max(0) as u32)
    }

    pub fn gpu_mode_write(&self, mode: u32) -> Result<Write> {
        if mode > 2 {
            return Err(Error::Invalid(format!("GPU mode {mode} is outside 0..=2")));
        }
        let dir = self
            .driver_dir
            .as_ref()
            .ok_or_else(|| Error::Missing("legion driver".into()))?;
        let path = dir.join("igpumode");
        if !path.is_file() {
            return Err(Error::Missing("igpumode".into()));
        }
        Ok(Write::new(path, mode))
    }

    pub fn set_gpu_mode(&self, mode: u32) -> Result<()> {
        let w = self.gpu_mode_write(mode)?;
        write_str(&w.path, &w.value)
    }

    /// Whether the firmware exposes hybrid/dGPU switching at all.
    pub fn gpu_mode_supported(&self) -> bool {
        self.gpu_mode_support().unwrap_or(0) != 0
            || self
                .driver_dir
                .as_ref()
                .map(|d| d.join("igpumode").is_file())
                .unwrap_or(false)
    }

    // ------------------------------------------------------------ toggles --

    fn toggle_path(&self, spec: &ToggleSpec) -> Option<PathBuf> {
        if let Some(dir) = &self.driver_dir {
            let p = dir.join(spec.driver_file);
            if p.is_file() {
                return Some(p);
            }
        }
        if let (Some(dir), Some(file)) = (&self.vpc_dir, spec.vpc_file) {
            let p = dir.join(file);
            if p.is_file() {
                return Some(p);
            }
        }
        None
    }

    fn toggle_spec(name: &str) -> Option<&'static ToggleSpec> {
        TOGGLE_SPECS.iter().find(|s| s.name == name)
    }

    pub fn read_toggle(&self, name: &str) -> Option<bool> {
        let spec = Self::toggle_spec(name)?;
        let path = self.toggle_path(spec)?;
        read_int(&path).map(|v| v != 0)
    }

    pub fn toggles(&self) -> Vec<Toggle> {
        TOGGLE_SPECS
            .iter()
            .filter_map(|spec| {
                let path = self.toggle_path(spec)?;
                let on = read_int(&path)? != 0;
                Some(Toggle {
                    name: spec.name,
                    label: spec.label,
                    description: spec.description,
                    on,
                    dangerous: spec.dangerous,
                    path,
                })
            })
            .collect()
    }

    pub fn toggle_write(&self, name: &str, on: bool) -> Result<Write> {
        let spec = Self::toggle_spec(name).ok_or_else(|| Error::Invalid(format!("unknown toggle '{name}'")))?;
        let path = self.toggle_path(spec).ok_or_else(|| Error::Missing(spec.name.into()))?;
        Ok(Write::new(path, if on { "1" } else { "0" }))
    }

    pub fn set_toggle(&self, name: &str, on: bool) -> Result<()> {
        let w = self.toggle_write(name, on)?;
        write_str(&w.path, &w.value)
    }

    // --------------------------------------------------------------- LEDs --

    pub fn leds(&self) -> Vec<Led> {
        let mut found: BTreeMap<PathBuf, Led> = BTreeMap::new();
        if let Some(dir) = &self.driver_dir {
            collect_leds(&dir.join("leds"), &mut found);
        }
        // Older kernels expose the keyboard/logo LEDs below the ideapad device.
        let class = self.root.join("sys/class/leds");
        if let Ok(rd) = fs::read_dir(&class) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with("platform::") {
                    continue;
                }
                let path = entry.path();
                if let Some(led) = read_led(&path, &name) {
                    found.entry(led.path.clone()).or_insert(led);
                }
            }
        }
        let mut leds: Vec<Led> = found.into_values().collect();
        leds.sort_by(|a, b| a.label.cmp(&b.label).then(a.id.cmp(&b.id)));
        leds
    }

    pub fn led_write(&self, id: &str, value: u8) -> Result<Write> {
        let led = self
            .leds()
            .into_iter()
            .find(|l| l.id == id)
            .ok_or_else(|| Error::Missing(format!("LED '{id}'")))?;
        // `Led.path` is the LED device directory; sysfs exposes the writable
        // brightness attribute inside it.
        Ok(Write::new(led.path.join("brightness"), value.min(led.max)))
    }

    pub fn set_led(&self, id: &str, value: u8) -> Result<()> {
        let w = self.led_write(id, value)?;
        write_str(&w.path, &w.value)
    }

    // ------------------------------------------------------------ sensors --

    pub fn sensors(&self) -> Sensors {
        let mut out = Sensors::default();
        let Some(dir) = &self.hwmon else { return out };
        let mut fans = BTreeMap::new();
        let mut temps = BTreeMap::new();
        let Ok(rd) = fs::read_dir(dir) else { return out };
        for entry in rd.flatten() {
            let fname = entry.file_name().to_string_lossy().into_owned();
            if let Some(n) = numbered(&fname, "fan", "_input") {
                fans.insert(n, ());
            } else if let Some(n) = numbered(&fname, "temp", "_input") {
                temps.insert(n, ());
            }
        }
        for n in fans.keys() {
            if let Some(v) = read_int(&dir.join(format!("fan{n}_input"))) {
                let label = read_trim(&dir.join(format!("fan{n}_label"))).unwrap_or_else(|_| format!("Fan {n}"));
                out.fans.push(Reading {
                    label,
                    value: v.max(0) as f32,
                });
            }
        }
        for n in temps.keys() {
            if let Some(v) = read_int(&dir.join(format!("temp{n}_input"))) {
                let label = read_trim(&dir.join(format!("temp{n}_label"))).unwrap_or_else(|_| format!("Temp {n}"));
                out.temps.push(Reading {
                    label,
                    value: v as f32 / 1000.0,
                });
            }
        }
        out
    }

    /// Maximum fan speed reported by the driver, used to turn PWM into RPM.
    pub fn fan_max_rpm(&self, fan: u32) -> Option<u32> {
        let dir = self.hwmon.as_ref()?;
        read_u64(&dir.join(format!("fan{fan}_max"))).map(|v| v as u32)
    }

    pub fn fan_target_rpm(&self, fan: u32) -> Option<u32> {
        let dir = self.hwmon.as_ref()?;
        read_u64(&dir.join(format!("fan{fan}_target"))).map(|v| v as u32)
    }

    /// `rpm`, `percent` or `level`, when the driver reports it.
    pub fn fan_unit(&self) -> Option<String> {
        if let Some(dir) = &self.driver_dir {
            if let Ok(u) = read_trim(&dir.join("fancurve_speed_unit")) {
                return Some(u);
            }
        }
        let dir = self.hwmon.as_ref()?;
        read_trim(&dir.join("fancurve_speed_unit")).ok()
    }

    // --------------------------------------------------------- fan curves --

    /// Discovers curve files generically (`pwmN_auto_pointM_{pwm,temp,temp_hyst}`)
    /// instead of assuming a fixed point count, because it differs per model.
    pub fn fan_curves(&self) -> Vec<FanCurve> {
        let Some(dir) = &self.hwmon else { return vec![] };
        let Ok(rd) = fs::read_dir(dir) else { return vec![] };
        let mut found: BTreeMap<(u32, u32), CurvePoint> = BTreeMap::new();
        for entry in rd.flatten() {
            let fname = entry.file_name().to_string_lossy().into_owned();
            let Some((fan, idx, kind)) = parse_point(&fname) else {
                continue;
            };
            let val = read_int(&entry.path());
            let p = found.entry((fan, idx)).or_insert(CurvePoint {
                index: idx,
                pwm: None,
                temp: None,
                temp_hyst: None,
            });
            match kind {
                PointKind::Pwm => p.pwm = val.map(|v| v.clamp(0, 255) as u32),
                PointKind::Temp => p.temp = val.map(|v| v as i32),
                PointKind::TempHyst => p.temp_hyst = val.map(|v| v as i32),
            }
        }
        let mut curves: BTreeMap<u32, Vec<CurvePoint>> = BTreeMap::new();
        for ((fan, _), p) in found {
            curves.entry(fan).or_default().push(p);
        }
        curves
            .into_iter()
            .map(|(fan, mut points)| {
                points.sort_by_key(|p| p.index);
                FanCurve { fan, points }
            })
            .collect()
    }

    /// Builds the list of writes for the values that differ from the hardware.
    /// The GUI sends this list through the polkit helper; `apply_curve` uses it
    /// directly when running as root.
    pub fn curve_writes(&self, curve: &FanCurve) -> Result<Vec<Write>> {
        validate_curve(curve)?;
        let dir = self.hwmon.as_ref().ok_or_else(|| Error::Missing("legion_hwmon".into()))?;
        let current = self.fan_curves().into_iter().find(|c| c.fan == curve.fan);
        let mut writes = Vec::new();
        for p in &curve.points {
            let old = current.as_ref().and_then(|c| c.points.iter().find(|q| q.index == p.index));
            let base = format!("pwm{}_auto_point{}", curve.fan, p.index);
            if let Some(v) = p.pwm {
                if old.and_then(|o| o.pwm) != Some(v) {
                    writes.push(Write::new(dir.join(format!("{base}_pwm")), v));
                }
            }
            if let Some(v) = p.temp {
                if old.and_then(|o| o.temp) != Some(v) {
                    writes.push(Write::new(dir.join(format!("{base}_temp")), v));
                }
            }
            if let Some(v) = p.temp_hyst {
                if old.and_then(|o| o.temp_hyst) != Some(v) {
                    writes.push(Write::new(dir.join(format!("{base}_temp_hyst")), v));
                }
            }
        }
        Ok(writes)
    }

    /// Writes only the values that differ from what the hardware reports.
    /// Returns how many files were written.
    pub fn apply_curve(&self, curve: &FanCurve) -> Result<usize> {
        let writes = self.curve_writes(curve)?;
        for w in &writes {
            write_str(&w.path, &w.value)?;
        }
        Ok(writes.len())
    }

    /// Whether the firmware exposes a "restore defaults" attribute.
    pub fn fan_defaults_supported(&self) -> bool {
        self.hwmon
            .as_ref()
            .map(|d| d.join("fancurve_defaults_powermode").is_file())
            .unwrap_or(false)
    }

    /// Restore the firmware fan curve for a power mode (`low-power` etc.).
    pub fn fan_defaults_write(&self, profile: &str) -> Result<Write> {
        let dir = self.hwmon.as_ref().ok_or_else(|| Error::Missing("legion_hwmon".into()))?;
        let id = match profile {
            "low-power" | "quiet" => 1,
            "balanced" => 2,
            "performance" => 3,
            "max-power" => 224,
            "custom" => 255,
            other => return Err(Error::Invalid(format!("unknown power mode '{other}'"))),
        };
        let path = dir.join("fancurve_defaults_powermode");
        if !path.is_file() {
            return Err(Error::Missing("fancurve_defaults_powermode".into()));
        }
        Ok(Write::new(path, id))
    }

    // ------------------------------------------------------------- system --

    pub fn battery(&self) -> Option<stats::Battery> {
        stats::read_battery(&self.root)
    }

    pub fn system_info(&self) -> stats::SystemInfo {
        stats::read_system(&self.root)
    }

    pub fn sensor_limits(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Some(dir) = &self.hwmon {
            for (name, label) in [
                ("fan1_max", "Fan 1 max"),
                ("fan2_max", "Fan 2 max"),
                ("auto_points_size", "Curve points"),
            ] {
                if let Ok(v) = read_trim(&dir.join(name)) {
                    out.push((label.to_string(), v));
                }
            }
        }
        out
    }
}

/// Thermal sanity check: a hotter point must never ask for less cooling.
pub fn validate_curve(curve: &FanCurve) -> Result<()> {
    let mut pts: Vec<&CurvePoint> = curve.points.iter().collect();
    pts.sort_by_key(|p| p.index);
    for p in &pts {
        if let Some(v) = p.pwm {
            if v > 255 {
                return Err(Error::Invalid(format!("fan {} point {}: pwm {v} > 255", curve.fan, p.index)));
            }
        }
        if let Some(t) = p.temp {
            // The embedded controller only accepts 0..=127 C.
            if !(0..=127).contains(&t) {
                return Err(Error::Invalid(format!(
                    "fan {} point {}: temperature {t} C is outside 0..127 C",
                    curve.fan, p.index
                )));
            }
        }
        if let Some(h) = p.temp_hyst {
            if !(0..=127).contains(&h) {
                return Err(Error::Invalid(format!(
                    "fan {} point {}: hysteresis {h} C is outside 0..127 C",
                    curve.fan, p.index
                )));
            }
        }
    }
    for w in pts.windows(2) {
        if let (Some(a), Some(b)) = (w[0].pwm, w[1].pwm) {
            if b < a {
                return Err(Error::Invalid(format!(
                    "fan {}: point {} ({b}) is lower than point {} ({a})",
                    curve.fan, w[1].index, w[0].index
                )));
            }
        }
        if let (Some(a), Some(b)) = (w[0].temp, w[1].temp) {
            if b < a {
                return Err(Error::Invalid(format!(
                    "fan {}: temperatures must not decrease (point {} < point {})",
                    curve.fan, w[1].index, w[0].index
                )));
            }
        }
    }
    Ok(())
}

/// Write one value. Used directly by root processes and by `legion-helper`.
pub fn apply_write(w: &Write) -> Result<()> {
    write_str(&w.path, &w.value)
}

pub fn is_root() -> bool {
    // Effective UID is the second field of the "Uid:" line.
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(2).map(|v| v == "0"))
        })
        .unwrap_or(false)
}

// ---------------------------------------------------------------- helpers ---

fn find_hwmon(base: &Path) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(base).ok()?.flatten().map(|e| e.path()).collect();
    dirs.sort();
    dirs.into_iter().find(|d| {
        read_trim(&d.join("name"))
            .map(|n| n == "legion_hwmon" || n == "legion")
            .unwrap_or(false)
    })
}

fn find_profile(root: &Path, driver_dir: Option<&Path>) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut profiles = Vec::new();
    if let Some(dir) = driver_dir {
        profiles.push(dir.join("platform-profile/platform-profile-0"));
    }
    profiles.push(root.join("sys/class/platform-profile/platform-profile-0"));
    profiles.push(root.join("sys/firmware/acpi"));

    for dir in &profiles {
        let acpi = dir.ends_with("acpi");
        let profile = dir.join(if acpi { "platform_profile" } else { "profile" });
        if profile.is_file() {
            let choices = if acpi {
                dir.join("platform_profile_choices")
            } else {
                dir.join("choices")
            };
            return (Some(profile), choices.is_file().then_some(choices));
        }
    }
    (None, None)
}

fn collect_leds(dir: &Path, out: &mut BTreeMap<PathBuf, Led>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let id = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(led) = read_led(&path, &id) {
            out.entry(led.path.clone()).or_insert(led);
        }
    }
}

fn read_led(path: &Path, id: &str) -> Option<Led> {
    let max_raw = read_u64(&path.join("max_brightness"))?;
    if max_raw == 0 {
        return None;
    }
    // The UI and helper work in u8 steps; clamp instead of truncating so a
    // driver reporting a wider range cannot wrap around.
    let max = max_raw.min(255) as u8;
    let brightness = read_u64(&path.join("brightness"))?.min(max as u64) as u8;
    // Indicator LEDs have a max of 1 and are not useful as brightness sliders.
    let lower = id.to_ascii_lowercase();
    let useful = lower.contains("kbd")
        || lower.contains("logo")
        || lower.contains("ioport")
        || lower.contains("light")
        || lower.contains("backlight");
    if !useful {
        return None;
    }
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    Some(Led {
        id: id.to_string(),
        label: led_label(id, &canonical),
        path: canonical,
        brightness,
        max,
    })
}

fn led_label(id: &str, canonical: &Path) -> String {
    let lower = id.to_ascii_lowercase();
    if lower.contains("kbd_backlight") {
        if canonical.to_string_lossy().contains("VPC2004") {
            "Keyboard backlight (ideapad)".into()
        } else {
            "Keyboard backlight".into()
        }
    } else if lower.contains("ylogo") {
        "Lid logo".into()
    } else if lower.contains("ioport") {
        "Rear I/O light".into()
    } else if lower.contains("kbd") {
        "Keyboard backlight".into()
    } else {
        let mut s = id.replace("platform::", "").replace('_', " ");
        if let Some(c) = s.get_mut(0..1) {
            c.make_ascii_uppercase();
        }
        s
    }
}

fn numbered(name: &str, prefix: &str, suffix: &str) -> Option<u32> {
    name.strip_prefix(prefix)?.strip_suffix(suffix)?.parse().ok()
}

enum PointKind {
    Pwm,
    Temp,
    TempHyst,
}

fn parse_point(name: &str) -> Option<(u32, u32, PointKind)> {
    let rest = name.strip_prefix("pwm")?;
    let (fan, rest) = rest.split_once("_auto_point")?;
    let fan: u32 = fan.parse().ok()?;
    let (idx, kind) = rest.split_once('_')?;
    let idx: u32 = idx.parse().ok()?;
    let kind = match kind {
        "pwm" => PointKind::Pwm,
        "temp" => PointKind::Temp,
        "temp_hyst" => PointKind::TempHyst,
        _ => return None,
    };
    Some((fan, idx, kind))
}
