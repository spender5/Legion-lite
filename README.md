<div align="center">

<img src="packaging/legion-lite.png" alt="Legion Lite logo" width="150">

# Legion Lite

**A fast, native Linux control center for Lenovo Legion & LOQ laptops.**

Power modes · Fan curves · GPU switching · Battery care · Keyboard lighting · Live sensors —  
the Legion Space experience, rebuilt for Linux with Rust and egui. No Windows services, no Python, no Qt, no background daemon, no root GUI.

[![License: GPLv2 or later](https://img.shields.io/badge/License-GPL--2.0--or--later-blue.svg)](LICENSE)
[![Platform: Linux](https://img.shields.io/badge/Platform-Linux%20%7C%20Wayland%20%2B%20X11-lightgrey.svg)](#requirements)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org)
[![Driver: LenovoLegionLinux](https://img.shields.io/badge/Driver-lenovolegionlinux-informational.svg)](https://github.com/johnfanv2/LenovoLegionLinux)

</div>

---

## 📑 Contents

- [✨ Features](#-features)
- [⌨️ Shortcuts](#️-shortcuts)
- [🚀 Installation](#-installation)
- [🎮 Usage](#-usage)
- [🧱 Architecture & Safety](#-architecture--safety)
- [⚠️ Known Limits](#️-known-limits)
- [🛠️ Development](#️-development)
- [🙏 Credits & License](#-credits--license)

---

## ✨ Features

Eight pages in a dark, card-based interface modelled on [LOQVerse](#-credits--license), all driven by **live hardware data** — nothing is mocked.

| Page | What it does |
| :--- | :--- |
| 🏠 **Home** | Instrument cluster: CPU/GPU dials flanking the RAM core, fan RPM and watt footers, GPU working-mode row, power-mode tabs, live usage graphs and quick-access cards. Switching to Performance/Custom on AC plays a subtle *"engine-start"* pulse on the dials. |
| 📊 **Dashboard** | Per-component tiles for CPU, GPU, board/battery and RAM — clocks, temperatures, fan speeds and power (CPU package watts from Intel RAPL; GPU watts, VRAM and P-state from `nvidia-smi`), a Graphics card with the NVIDIA-monitor toggle, and a session power table (now / min / max / average) with reset. |
| ⚡ **Performance** | Large CPU/GPU dials with a memory bar, power-mode tabs, keyboard brightness, fan-mode switch and fan-curve preview, GPU working mode, and firmware switches such as G-Sync and Windows-key lock. |
| 🌀 **Power & fans** | Live RPM cards and a draggable fan-curve editor for both fans with a precise point editor, apply / discard / restore-defaults, and a reminder that custom curves need Custom mode. Only changed values are written. |
| ⌨️ **Keyboard** | A full keyboard-deck preview lit by the real backlight level, plus per-zone brightness sliders and presets for the keyboard backlight, lid logo and rear I/O light where the firmware exposes them. |
| 🔋 **Battery** | Charge, status and time remaining, signed battery flow with session min/max, temperature/current where reported, voltage, health, wear and cycle count — plus conservation and rapid-charge switches. |
| 🖥️ **Display** | Panel preview with the preferred DRM mode, a working backlight-brightness slider, the modes advertised by connected displays, graphics identity, and fullscreen (**F11**). |
| ⚙️ **Settings** | Persisted preferences (start page, always-on-top, notifications, °C/°F, accent colour, reduced motion, reduce-rendering mode, GPU monitoring tied to the refresh interval) in `~/.config/legion-lite/settings.conf`, plus an About tab with detected hardware. |

**Highlights**

- 🔁 **Live mode tracking** — Fn+Q changes are picked up automatically; the whole UI accent follows the active power mode.
- 🌙 **Sleeping-GPU friendly** — the dGPU is only polled while already awake; a sleeping GPU shows *“Sleeping”* and is never woken just to draw a gauge. Polling pauses while minimized.
- 🔐 **Safe by design** — the GUI runs as your normal user; every hardware write goes through the tiny `legion-helper` via polkit and is re-validated before it touches sysfs.
- 🪶 **Lightweight** — pure-Rust egui UI (glow renderer), bundled Manrope / Space Grotesk fonts, no icon theme needed, generated hexagon/Tux logo in `packaging/`.

## ⌨️ Shortcuts

| Keys | Action |
| :--- | :--- |
| `Ctrl+1` … `Ctrl+8` | Jump to Home, Dashboard, Performance, Power & fans, Keyboard, Battery, Display, Settings |
| `F11` | Toggle fullscreen |

## 🚀 Installation

### Requirements

1. **The `legion_laptop` kernel module** (LenovoLegionLinux):
   ```bash
   yay -S lenovolegionlinux-dkms-git
   sudo modprobe legion_laptop
   ```
   Secure Boot must be off or the module signed.
2. Runtime: `polkit`, `libxkbcommon`, `libglvnd`, `wayland`/`libx11` (installed automatically as package dependencies).
3. Optional: `nvidia-utils` — provides `nvidia-smi` for the GPU gauge (a sleeping dGPU is still never woken).

### Install from this checkout (Arch Linux)

```bash
cd packaging
makepkg -si
```

Then launch **Legion Lite** from your application menu (or run `legion-lite`). No `pkexec` is needed to start the GUI — polkit is only asked when you actually change a setting. No manual copying or extra setup afterwards.

> Developed and tested on a Lenovo LOQ laptop (Intel Core i7-14700HX, RTX 5060 Laptop GPU) under Arch Linux + Hyprland/Wayland with the proprietary NVIDIA driver. Features are detected dynamically, so supported controls vary by model.

## 🎮 Usage

```bash
legion-lite --version
legion-lite --help
legion-lite --page fans   # home · dashboard · performance · fans · keyboard · battery · display · settings
```

`LEGION_LITE_PAGE` does the same as `--page`. Quick checks without the GUI:

```bash
legion-cli status
sudo legion-cli profile performance
sudo legion-cli toggle fan_unlock on
```

## 🧱 Architecture & Safety

```text
                    ┌──────────────────────────────┐
                    │  legion-lite GUI (egui)      │
                    │  normal user · sysfs reads   │
                    └──────────────┬───────────────┘
                                   │ writes only
                                   ▼
                    ┌──────────────────────────────┐
                    │  legion-helper via pkexec    │
                    │  polkit · path/value checks  │
                    └──────────────┬───────────────┘
                                   ▼
        legion_laptop sysfs · hwmon · power_supply · RAPL · DRM · NVML/nvidia-smi
```

```text
core/       legion-core (zero dependencies) — sysfs access, system stats, tests; also builds legion-cli
gui/        legion-lite — eframe/egui GUI (glow, Wayland + X11) and the legion-helper binary
packaging/  PKGBUILD · .desktop entry · icons · polkit policy
```

- The GUI only reads sysfs directly. Every write is sent to `legion-helper` on a background worker thread, so the UI never blocks on the authentication dialog.
- The helper re-validates each request (absolute sysfs paths only, allowlisted attributes, regular files, in-range values) and the GUI only trusts a root-owned, non-writable helper at `/usr/bin/legion-helper` or `/usr/local/bin/legion-helper`. Fan-curve points stay monotonic; hysteresis is clamped to its temperature.
- Running the GUI as root is supported (direct writes, helper unused) but not recommended.
- On Wayland the buffer swap is non-blocking, so hiding the window on another workspace never stalls compositor pings (no Hyprland “not responding” dialog).
- Switching GPU mode reconfigures the display mux: it asks for confirmation and may take effect after a logout or reboot.

## ⚠️ Known Limits

- Per-key RGB effects and colours are not part of the driver’s sysfs interface — only brightness is exposed.
- CPU voltage offsets and firmware (WMI) power-limit sliders have no `legion_laptop` equivalent, so they are not offered.
- Display resolution/refresh switching is left to your compositor on Wayland; the Display page lists advertised modes read-only (brightness and fullscreen do work).
- The driver may round PWM values to its own fan levels, so a written value can read back slightly differently.
- Some unsupported models need the driver’s `force` option (and possibly `allow_unvalidated_fancurve=1`) before curves can be written.
- Wrong fan curves can overheat the machine — test changes while watching temperatures.

## 🛠️ Development

```bash
cd gui && cargo run --release                 # GUI (user session; writes need the helper)
cd core && cargo test                         # hardware-independent tests
cd gui && cargo clippy --all-targets -- -D warnings
```

## 🙏 Credits & License

- The visual design, keyboard-deck geometry and several panel layouts are adapted from **[LOQVerse](https://github.com/Pahul70/LOQVerse)** by Pahul70 and contributors (GPL-3.0 upstream). Windows-only mechanisms (WMI, services, PawnIO/MSR undervolting, tray/smart-key integration) were replaced with sysfs/hwmon/RAPL/DRM equivalents or honest unavailable states.
- **[LenovoLegionLinux](https://github.com/johnfanv2/LenovoLegionLinux)** (johnfanv2) provides the kernel driver this app talks to.
- Manrope and Space Grotesk fonts are used under the SIL Open Font License (texts in `gui/fonts/`).
- Lenovo, Legion and LOQ are trademarks of their owners. No affiliation or endorsement is implied.

Legion Lite is free software, licensed under the **GNU General Public License v2.0 or later** — see [LICENSE](LICENSE).
