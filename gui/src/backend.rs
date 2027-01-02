//! Non-blocking hardware writes.
//!
//! The UI thread never waits for polkit or a slow sysfs write. A worker thread
//! turns a high-level job into a list of [`Write`]s, then either writes them
//! directly (when the app is already root) or asks polkit to run the small
//! `legion-helper` binary once per batch.

use legion_core::{apply_write, is_root, FanCurve, Legion, Write};
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Profile,
    Toggle,
    Curves,
    Led,
    GpuMode,
    FanDefaults,
    Backlight,
}

#[derive(Debug)]
pub enum Job {
    Profile(String),
    Toggle { name: String, on: bool },
    Curves(Vec<FanCurve>),
    Led { id: String, value: u8 },
    GpuMode(u32),
    FanDefaults(String),
    /// Panel brightness: a `/sys/class/backlight/<dev>/brightness` write,
    /// range-checked by the helper against that device's `max_brightness`.
    Backlight { path: PathBuf, value: u32, percent: u32 },
}

impl Job {
    pub fn kind(&self) -> JobKind {
        match self {
            Job::Profile(_) => JobKind::Profile,
            Job::Toggle { .. } => JobKind::Toggle,
            Job::Curves(_) => JobKind::Curves,
            Job::Led { .. } => JobKind::Led,
            Job::GpuMode(_) => JobKind::GpuMode,
            Job::FanDefaults(_) => JobKind::FanDefaults,
            Job::Backlight { .. } => JobKind::Backlight,
        }
    }
}

pub struct JobResult {
    pub kind: JobKind,
    pub result: Result<String, String>,
}

pub struct Writer {
    tx: Sender<Job>,
    rx: Receiver<JobResult>,
    helper: Option<PathBuf>,
    busy: usize,
}

impl Writer {
    pub fn new(lll: Legion) -> Self {
        let (tx, job_rx) = mpsc::channel::<Job>();
        let (res_tx, rx) = mpsc::channel::<JobResult>();
        let helper = find_helper();
        let worker_helper = helper.clone();
        std::thread::Builder::new()
            .name("legion-writer".into())
            .spawn(move || {
                while let Ok(job) = job_rx.recv() {
                    let kind = job.kind();
                    let result = run_job(&lll, &job, worker_helper.as_deref());
                    if res_tx.send(JobResult { kind, result }).is_err() {
                        break;
                    }
                }
            })
            .ok();
        Writer { tx, rx, helper, busy: 0 }
    }

    pub fn helper_path(&self) -> Option<&Path> {
        self.helper.as_deref()
    }

    pub fn can_write(&self) -> bool {
        is_root() || self.helper.is_some()
    }

    pub fn busy(&self) -> bool {
        self.busy > 0
    }

    pub fn send(&mut self, job: Job) -> Result<(), String> {
        self.tx.send(job).map_err(|_| "The write worker is not running".to_string())?;
        self.busy += 1;
        Ok(())
    }

    pub fn poll(&mut self) -> Vec<JobResult> {
        let mut out = Vec::new();
        loop {
            match self.rx.try_recv() {
                Ok(r) => {
                    self.busy = self.busy.saturating_sub(1);
                    out.push(r);
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.busy = 0;
                    break;
                }
            }
        }
        out
    }
}

fn run_job(lll: &Legion, job: &Job, helper: Option<&Path>) -> Result<String, String> {
    let (writes, message): (Vec<Write>, String) = match job {
        Job::Profile(name) => (
            vec![lll.profile_write(name).map_err(|e| e.to_string())?],
            format!("Power mode set to {}", crate::theme::pretty_mode(name)),
        ),
        Job::Toggle { name, on } => (
            vec![lll.toggle_write(name, *on).map_err(|e| e.to_string())?],
            format!("{}: {}", pretty_toggle(name), if *on { "on" } else { "off" }),
        ),
        Job::Curves(curves) => {
            let mut writes = Vec::new();
            for c in curves {
                // Temperature-only curves (GPU fan tables) have no PWM values.
                if c.points.iter().all(|p| p.pwm.is_none()) {
                    continue;
                }
                writes.extend(lll.curve_writes(c).map_err(|e| e.to_string())?);
            }
            let n = writes.len();
            (
                writes,
                if n == 0 {
                    "Fan curves already match the hardware".to_string()
                } else {
                    format!("Fan curves applied ({n} values written)")
                },
            )
        }
        Job::Led { id, value } => (
            vec![lll.led_write(id, *value).map_err(|e| e.to_string())?],
            "Lighting updated".to_string(),
        ),
        Job::GpuMode(mode) => (
            vec![lll.gpu_mode_write(*mode).map_err(|e| e.to_string())?],
            format!("GPU mode set to {}", gpu_mode_label(*mode)),
        ),
        Job::FanDefaults(profile) => (
            vec![lll.fan_defaults_write(profile).map_err(|e| e.to_string())?],
            "Firmware fan curve restored".to_string(),
        ),
        Job::Backlight { path, value, percent } => (
            vec![Write::new(path.clone(), value.to_string())],
            format!("Display brightness set to {percent}%"),
        ),
    };

    if writes.is_empty() {
        return Ok(message);
    }
    if is_root() {
        for w in &writes {
            apply_write(w).map_err(|e| e.to_string())?;
        }
    } else {
        let helper = helper
            .ok_or_else(|| "legion-helper is not installed. Install the package or run Legion Lite as root.".to_string())?;
        run_helper(helper, &writes)?;
    }
    Ok(message)
}

fn run_helper(helper: &Path, writes: &[Write]) -> Result<(), String> {
    let mut child = Command::new("pkexec")
        .arg(helper)
        .arg("--batch")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "pkexec was not found (install polkit)".to_string()
            } else {
                format!("Could not start pkexec: {e}")
            }
        })?;
    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "Could not open the helper's input".to_string())?;
        for w in writes {
            writeln!(stdin, "{}\t{}", w.path.display(), w.value)
                .map_err(|e| format!("Could not send the request to the helper: {e}"))?;
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("The helper did not finish: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        if err.is_empty() {
            let code = out.status.code().unwrap_or(-1);
            Err(match code {
                126 => "Authentication was cancelled".to_string(),
                127 => "Not authorized to change hardware settings".to_string(),
                _ => format!("The privileged helper failed (exit code {code})"),
            })
        } else {
            Err(err.to_string())
        }
    }
}

fn find_helper() -> Option<PathBuf> {
    // Only use a root-owned system helper for pkexec. Never honor an
    // environment variable or a user-writable binary here: pkexec would run
    // it as root.
    for p in ["/usr/bin/legion-helper", "/usr/local/bin/legion-helper"] {
        let p = PathBuf::from(p);
        if is_trusted_helper(&p) {
            return Some(p);
        }
    }
    None
}

fn is_trusted_helper(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match std::fs::metadata(path) {
            Ok(m) => m.is_file() && m.uid() == 0 && (m.mode() & 0o022) == 0,
            Err(_) => false,
        }
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn pretty_toggle(name: &str) -> &'static str {
    match name {
        "fan_fullspeed" => "Maximum fan speed",
        "fan_unlock" => "Fan unlock",
        "battery_conservation" => "Battery conservation",
        "rapidcharge" => "Rapid charge",
        "fn_lock" => "Fn lock",
        "touchpad" => "Touchpad",
        "camera_power" => "Camera",
        "winkey" => "Windows key",
        "gsync" => "G-Sync",
        _ => "Switch",
    }
}

pub fn gpu_mode_label(mode: u32) -> &'static str {
    match mode {
        0 => "Hybrid",
        1 => "iGPU only",
        2 => "dGPU (auto)",
        _ => "Unknown",
    }
}
