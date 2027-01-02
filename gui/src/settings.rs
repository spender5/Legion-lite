//! Persistent user preferences, stored as plain `key=value` lines in
//! `$XDG_CONFIG_HOME/legion-lite/settings.conf` (no extra dependency needed).
//! Unknown keys are ignored so newer/older builds can share the file.

use std::path::PathBuf;

#[derive(Clone)]
pub struct Prefs {
    /// Page shown at launch: home, dashboard, performance, fans, keyboard,
    /// battery, display or settings. Removed pages fall back to home.
    pub start_page: String,
    pub temp_fahrenheit: bool,
    pub reduced_motion: bool,
    /// Skip expensive decorations (background glow mesh, graph area fill,
    /// dial smoothing) for a lighter render path.
    pub reduce_rendering: bool,
    /// Polls nvidia-smi for the GPU gauge (never wakes a sleeping GPU).
    pub monitor_gpu: bool,
    /// Success/info toasts (errors are always shown).
    pub toasts: bool,
    pub always_on_top: bool,
    /// Live-sensor poll interval in seconds (1, 2 or 5).
    pub poll_secs: u32,
    /// Accent override: auto, blue, red, orange, purple or white.
    pub accent: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            start_page: "home".into(),
            temp_fahrenheit: false,
            reduced_motion: false,
            reduce_rendering: false,
            monitor_gpu: true,
            toasts: true,
            always_on_top: false,
            poll_secs: 1,
            accent: "auto".into(),
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("legion-lite").join("settings.conf")
}

impl Prefs {
    pub fn load() -> Self {
        let mut p = Prefs::default();
        let Ok(text) = std::fs::read_to_string(config_path()) else {
            return p;
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let truthy = |s: &str| s == "1" || s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("on");
            match k {
                "start_page" => p.start_page = v.to_string(),
                "temp_fahrenheit" => p.temp_fahrenheit = truthy(v),
                "reduced_motion" => p.reduced_motion = truthy(v),
                "reduce_rendering" => p.reduce_rendering = truthy(v),
                "monitor_gpu" => p.monitor_gpu = truthy(v),
                "toasts" => p.toasts = truthy(v),
                "always_on_top" => p.always_on_top = truthy(v),
                "poll_secs" => {
                    if let Ok(n) = v.parse::<u32>() {
                        p.poll_secs = n.clamp(1, 30);
                    }
                }
                "accent" => p.accent = v.to_string(),
                _ => {}
            }
        }
        // Pages that no longer exist (and any unknown value) fall back.
        if !matches!(
            p.start_page.as_str(),
            "home" | "dashboard" | "performance" | "fans" | "keyboard" | "battery" | "display" | "settings"
        ) {
            p.start_page = "home".into();
        }
        p
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let body = format!(
            "# Legion Lite preferences\nstart_page={}\ntemp_fahrenheit={}\nreduced_motion={}\nreduce_rendering={}\nmonitor_gpu={}\ntoasts={}\nalways_on_top={}\npoll_secs={}\naccent={}\n",
            self.start_page,
            self.temp_fahrenheit as u8,
            self.reduced_motion as u8,
            self.reduce_rendering as u8,
            self.monitor_gpu as u8,
            self.toasts as u8,
            self.always_on_top as u8,
            self.poll_secs,
            self.accent,
        );
        let _ = std::fs::write(&path, body);
    }
}
