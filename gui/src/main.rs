//! Legion Lite — a native Linux control center for Lenovo Legion laptops.
//!
//! The UI runs as a normal user. Hardware writes are delegated to the tiny
//! `legion-helper` binary through polkit, so the whole application never needs
//! to run as root.

mod app;
mod backend;
mod pages;
mod settings;
mod theme;
mod widgets;

use app::App;
use eframe::egui;
use std::io::Write as _;

/// Leave a readable trace if the UI ever panics, even though release builds
/// abort after the hook runs. This makes intermittent daily-use crashes
/// diagnosable instead of leaving an empty terminal log.
fn install_panic_log() {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let dir = base.join("legion-lite");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("crash.log");
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "--- panic at {:?} ---", std::time::SystemTime::now());
            let _ = writeln!(file, "{info}");
            let _ = writeln!(file, "{}", std::backtrace::Backtrace::force_capture());
        }
        eprintln!("{info}");
    }));
}

const HELP: &str = "\
Legion Lite — native control center for Lenovo Legion laptops.

USAGE:
    legion-lite [OPTIONS]

OPTIONS:
    -h, --help             Print this help and exit
    -V, --version          Print the version and exit
        --page <PAGE>      Start on a page: home, dashboard, performance,
                           fans, keyboard, battery, display, settings
                           (lighting also accepted)

ENVIRONMENT:
    LEGION_LITE_PAGE       Same as --page";

/// Handle `--version` / `--help` / `--page` before opening a window. Without
/// this, a typo like `legion-lite --version` would silently start the GUI.
fn handle_args() -> eframe::Result<bool> {
    let mut args = std::env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(true);
            }
            "-V" | "--version" => {
                println!("legion-lite {}", env!("CARGO_PKG_VERSION"));
                return Ok(true);
            }
            "--page" => {
                if let Some(page) = args.next() {
                    std::env::set_var("LEGION_LITE_PAGE", page);
                }
            }
            other => {
                if let Some(page) = other.strip_prefix("--page=") {
                    std::env::set_var("LEGION_LITE_PAGE", page);
                }
            }
        }
    }
    Ok(false)
}

fn main() -> eframe::Result<()> {
    if handle_args()? {
        return Ok(());
    }
    install_panic_log();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1320.0, 860.0])
        .with_min_inner_size([1040.0, 720.0])
        .with_title("Legion Lite")
        .with_app_id("legion-lite");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../packaging/legion-lite.png")) {
        viewport = viewport.with_icon(icon);
    }

    // On Wayland, waiting for a frame callback in eglSwapBuffers can block
    // indefinitely while the window is on an inactive workspace (Hyprland then
    // shows its "application not responding" dialog until you focus it again).
    // The compositor still presents buffers at refresh rate, so use a
    // non-blocking swap on Wayland and keep vsync only on X11 where tearing
    // would be visible.
    let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        vsync: !on_wayland,
        ..Default::default()
    };

    eframe::run_native("Legion Lite", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
