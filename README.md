# Legion Lite

A native Linux control center for Lenovo Legion and LOQ laptops. It borrows
only the *visual language* of Lenovo Legion Space — none of its Windows-only
services, store links or warranty UI. It talks to the
[LenovoLegionLinux](https://github.com/johnfanv2/LenovoLegionLinux) kernel
module through sysfs only — no Python, no Qt, no background daemon, no root GUI.

```
core/       legion-core  (zero dependencies) sysfs access, system stats, tests; also builds legion-cli
gui/        legion-lite  eframe/egui GUI (glow renderer, Wayland + X11) and the legion-helper binary
packaging/  PKGBUILD, .desktop file, icon, polkit policy
```

## Features

Six pages in a dark, card-based layout:

- **Home** — textured hero banner with your machine and live temperature ring,
  quick links to real pages, animated CPU/RAM/GPU gauges and power-mode and
  lighting shortcuts.
- **Performance** — firmware power modes (Quiet / Balanced / Performance / Max
  Power / Custom), the hardware GPU-mode switch (Hybrid / iGPU only / dGPU),
  live thermal gauges, and firmware switches such as fan full-speed, G-Sync and
  Windows key lock.
- **Fans** — live RPM cards, a draggable fan-curve editor for both fans with a
  precise point editor, apply/discard/restore-defaults, and a clear reminder
  that custom curves need Custom power mode. Only changed values are written.
- **Battery** — capacity ring, charge/discharge status, time remaining, power
  draw, voltage, health and cycle count, plus conservation and rapid-charge
  switches.
- **Lighting** — per-zone brightness sliders and presets for the keyboard
  backlight, lid logo and rear I/O light where the firmware exposes them.
- **System** — device/software/driver information, permission status, fan unit,
  copyable diagnostics, reload, and an about dialog.

The whole UI is rendered with custom egui widgets: rounded cards, a striped
hero panel, ring gauges, sparklines, animated switches, vector icons and
runtime-loaded Noto Sans fonts. No external icon theme is needed. Use
**Ctrl+1 … Ctrl+6** to jump between pages.

## Architecture and safety

- The GUI runs as **your normal user**. It only reads sysfs directly.
- Every hardware write is sent to the tiny `legion-helper` binary through
  `pkexec` and a polkit policy (`org.legionlite.helper`). Writes happen on a
  background worker thread, so the UI never blocks on the authentication dialog.
- The helper re-validates every request: only absolute paths inside sysfs,
  only known attribute names, only regular files, and only values inside the
  driver's accepted ranges. The GUI only trusts a root-owned, non-writable
  helper at `/usr/bin/legion-helper` or `/usr/local/bin/legion-helper`.
  Fan curve points stay monotonic, and hysteresis is clamped to its temperature.
- Running the GUI as root is still supported: in that case writes go directly
  to sysfs and the helper is not used.
- GPU polling runs on its own thread and only wakes an NVIDIA dGPU that is
  already awake. If the dGPU sleeps, the gauge shows "Sleeping" and leaves it
  alone. Polling pauses completely while the window is minimized, and the UI
  itself idles at one repaint per second unless something is animating. On
  Wayland the buffer swap is non-blocking, so hiding the window on another
  workspace never stalls compositor pings (and avoids Hyprland's "not
  responding" dialog).
- Switching GPU mode reconfigures the display mux, so it asks for confirmation
  and may take effect after a logout or reboot.

## Requirements

1. The `legion_laptop` module loaded: `yay -S lenovolegionlinux-dkms-git`,
   then `sudo modprobe legion_laptop` (Secure Boot must be off or the module
   signed).
2. `polkit`, `libxkbcommon`, `libglvnd`, and `cargo` + `gcc` to build.
3. Optional: `nvidia-utils` (provides `nvidia-smi`) for the GPU usage gauge.

## Build and install

```
cd packaging
makepkg -sic
```

Then launch **Legion Lite** from your application menu. No `pkexec` is needed
to start the GUI — polkit is only asked when you actually change a setting.

The GUI accepts a few flags, which is handy for scripts and kiosks:
```
legion-lite --version
legion-lite --help
legion-lite --page fans      # home, performance, fans, battery, lighting, system
```
`LEGION_LITE_PAGE` does the same as `--page`.

Quick checks without the GUI:
```
legion-cli status
sudo legion-cli profile performance
sudo legion-cli toggle fan_unlock on
```

## Development

```
cd gui && cargo run --release          # GUI (user session; writes need the helper)
cd core && cargo test                  # 15 hardware-independent tests
cd gui && cargo clippy --all-targets -- -D warnings
```

## License

Legion Lite is free software, licensed under the GNU General Public License
v2.0 or later. See [LICENSE](LICENSE).

## Known limits

- Per-key RGB effects and colours are not part of the driver's sysfs interface;
  only brightness is exposed.
- The driver may round PWM values to its own fan levels, so a written value can
  read back slightly differently.
- Models listed as unsupported by the driver need its `force` option, and some
  need `allow_unvalidated_fancurve=1` before curves can be written.
- Wrong fan curves can overheat the machine. Test changes while watching temperatures.
