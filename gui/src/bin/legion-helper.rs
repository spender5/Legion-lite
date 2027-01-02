//! Small privileged writer used by the GUI.
//!
//! The GUI never runs as root. When a setting changes, it starts this binary
//! through `pkexec` and sends a batch of `path<TAB>value` lines on stdin. Every
//! path and value is validated here, so even a compromised GUI cannot ask for
//! arbitrary writes: only the sysfs attributes below are accepted.

use legion_core::is_root;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("legion-helper {VERSION}");
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        usage();
        return;
    }
    if !is_root() {
        eprintln!("legion-helper: this program must be started through pkexec (or as root)");
        std::process::exit(1);
    }

    if args.iter().any(|a| a == "--batch") {
        run_batch();
        return;
    }

    // A single write is handy for debugging and for scripts.
    if args.len() == 2 {
        match apply(&args[0], &args[1]) {
            Ok(()) => return,
            Err(e) => {
                eprintln!("legion-helper: {e}");
                std::process::exit(1);
            }
        }
    }

    usage();
    std::process::exit(2);
}

fn usage() {
    eprintln!("Usage: legion-helper --batch < path<TAB>value ...");
    eprintln!("       legion-helper <path> <value>");
    eprintln!();
    eprintln!("Only Lenovo Legion sysfs attributes are accepted.");
}

fn run_batch() {
    let stdin = io::stdin();
    let mut applied = 0usize;
    let mut failed = 0usize;
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("legion-helper: could not read the request: {e}");
                std::process::exit(1);
            }
        };
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let Some((path, value)) = line.split_once('\t') else {
            eprintln!("legion-helper: malformed request (expected path<TAB>value)");
            failed += 1;
            continue;
        };
        match apply(path, value) {
            Ok(()) => applied += 1,
            Err(e) => {
                eprintln!("legion-helper: {e}");
                failed += 1;
            }
        }
    }
    if failed > 0 {
        eprintln!("legion-helper: {failed} request(s) failed, {applied} applied");
        std::process::exit(1);
    }
}

fn apply(raw_path: &str, value: &str) -> Result<(), String> {
    let path = validate_path(raw_path)?;
    let value = validate_value(&path, value)?;
    let mut file = OpenOptions::new()
        .write(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(value.as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(())
}

fn validate_path(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.len() > 4096 || raw.contains('\0') {
        return Err("invalid path".into());
    }
    let raw = Path::new(raw);
    if !raw.is_absolute() {
        return Err("path must be absolute".into());
    }
    let path = fs::canonicalize(raw).map_err(|e| format!("{}: {e}", raw.display()))?;

    // Resolve symlinks first, then require a real sysfs location.
    let text = path.to_string_lossy();
    const ROOTS: &[&str] = &[
        "/sys/devices/",
        "/sys/firmware/acpi/",
        "/sys/class/",
        "/sys/bus/",
        "/sys/module/",
    ];
    if !ROOTS.iter().any(|r| text.starts_with(r)) {
        return Err(format!("refusing to write outside sysfs: {}", path.display()));
    }

    let meta = fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("not a regular sysfs attribute: {}", path.display()));
    }

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "invalid file name".to_string())?;
    if !allowed_name(name) {
        return Err(format!("attribute is not allowlisted: {name}"));
    }
    Ok(path)
}

fn allowed_name(name: &str) -> bool {
    matches!(
        name,
        "profile"
            | "platform_profile"
            | "brightness"
            | "fan_fullspeed"
            | "fan_maxspeed"
            | "fan_unlock"
            | "battery_conservation"
            | "rapidcharge"
            | "fn_lock"
            | "touchpad"
            | "camera_power"
            | "winkey"
            | "gsync"
            | "igpumode"
            | "conservation_mode"
            | "fancurve_defaults_powermode"
    ) || curve_name(name).is_some()
}

/// `pwmN_auto_pointM_pwm`, `..._temp` or `..._temp_hyst`.
fn curve_name(name: &str) -> Option<(&str, u32, u32)> {
    let rest = name.strip_prefix("pwm")?;
    let (fan, rest) = rest.split_once("_auto_point")?;
    let (point, kind) = rest.split_once('_')?;
    let fan: u32 = fan.parse().ok()?;
    let point: u32 = point.parse().ok()?;
    if fan == 0 || fan > 8 || point == 0 || point > 64 {
        return None;
    }
    if matches!(kind, "pwm" | "temp" | "temp_hyst") {
        Some((kind, fan, point))
    } else {
        None
    }
}

fn validate_value(path: &Path, value: &str) -> Result<String, String> {
    if value.is_empty()
        || value.len() > 64
        || value
            .chars()
            .any(|c| c.is_whitespace() || c == '\0' || c == '\n' || c == '\r')
    {
        return Err("invalid value".into());
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "invalid file name".to_string())?;

    if name == "profile" || name == "platform_profile" {
        if value.len() > 32
            || !value
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(format!("invalid profile '{value}'"));
        }
        return Ok(value.to_string());
    }

    let number: i64 = value.parse().map_err(|_| format!("'{value}' is not an integer"))?;

    let (min, max) = if name == "brightness" {
        // LED brightness caps at 255 and panels can go higher (e.g. 800);
        // the sibling max_brightness is the real limit either way.
        let max = fs::read_to_string(path.with_file_name("max_brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(255)
            .clamp(0, 65535);
        (0, max)
    } else if let Some((kind, _, _)) = curve_name(name) {
        if kind == "pwm" {
            (0, 255)
        } else {
            (0, 127)
        }
    } else if name == "fancurve_defaults_powermode" {
        (0, 255)
    } else if name == "igpumode" {
        // 0 = default/hybrid, 1 = iGPU only, 2 = auto (dGPU mode on Windows).
        (0, 2)
    } else {
        // Every other allowlisted attribute is a boolean switch.
        (0, 1)
    };
    if number < min || number > max {
        return Err(format!("{name}: {number} is outside {min}..={max}"));
    }
    Ok(number.to_string())
}
