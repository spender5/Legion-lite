use legion_core::geom::hex_path;
use legion_core::stats::*;
use std::fs;
use std::path::{Path, PathBuf};

fn w(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

fn fresh(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn cpu_line_and_sampler() {
    assert_eq!(
        parse_cpu_line("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1 2 3"),
        Some((800, 1000))
    );
    assert_eq!(parse_cpu_line("intr 1 2 3"), None);
    assert_eq!(parse_cpu_line("cpu 1 2"), None);

    let root = fresh("cpu");
    let mut s = CpuSampler::new(&root);
    w(&root, "proc/stat", "cpu  100 0 100 700 100 0 0 0 0 0\n");
    assert_eq!(s.sample(), None); // needs two samples
                                  // +100 busy ticks, +100 idle ticks => 50 %
    w(&root, "proc/stat", "cpu  200 0 100 800 100 0 0 0 0 0\n");
    assert_eq!(s.sample(), Some(50.0));
    // nothing elapsed => no division by zero
    assert_eq!(s.sample(), None);
}

#[test]
fn memory() {
    let m = parse_meminfo("MemTotal:       65011712 kB\nMemFree: 1 kB\nMemAvailable:   42000000 kB\n").unwrap();
    assert!((m.total_gib - 62.0).abs() < 0.1);
    assert!((m.used_gib - 22.0).abs() < 0.2);
    assert!((m.percent() - 35.4).abs() < 0.5);
    assert!(parse_meminfo("MemTotal: 10 kB\n").is_none());
}

#[test]
fn cpu_frequency_takes_the_highest_core() {
    let root = fresh("freq");
    w(&root, "sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq", "800000\n");
    w(&root, "sys/devices/system/cpu/cpu1/cpufreq/scaling_cur_freq", "3850000\n");
    w(&root, "sys/devices/system/cpu/cpufreq/policy0/x", "9999999\n"); // not a cpuN dir
    let g = cpu_freq_ghz(&root).unwrap();
    assert!((g - 3.85).abs() < 1e-4);
    assert!(cpu_freq_ghz(&fresh("freq-none")).is_none());
}

#[test]
fn nvidia_output_parsing() {
    let s = parse_nvidia_smi("44, 3850\n").unwrap();
    assert_eq!(
        s,
        GpuStats {
            util: 44.0,
            clock_mhz: Some(3850.0),
            temp_c: None,
            power_w: None,
            mem_used_mib: None,
            mem_total_mib: None,
            pstate: None,
            name: None,
        }
    );
    let s = parse_nvidia_smi("7, [N/A]\n").unwrap();
    assert_eq!(s.clock_mhz, None);
    assert!(parse_nvidia_smi("").is_none());
    assert!(parse_nvidia_smi("garbage").is_none());
}

#[test]
fn nvidia_sleep_detection_does_not_need_the_tool() {
    let none = fresh("pci-none");
    assert_eq!(nvidia_runtime_active(&none), None);

    let asleep = fresh("pci-asleep");
    w(&asleep, "sys/bus/pci/devices/0000:00:02.0/vendor", "0x8086\n"); // Intel iGPU, ignored
    w(&asleep, "sys/bus/pci/devices/0000:01:00.0/vendor", "0x10de\n");
    w(&asleep, "sys/bus/pci/devices/0000:01:00.0/class", "0x030000\n");
    w(
        &asleep,
        "sys/bus/pci/devices/0000:01:00.0/power/runtime_status",
        "suspended\n",
    );
    assert_eq!(nvidia_runtime_active(&asleep), Some(false));
    // sleeping GPU: never runs nvidia-smi, even when allowed
    assert_eq!(probe_gpu(&asleep, true), GpuState::Asleep);

    w(&asleep, "sys/bus/pci/devices/0000:01:00.0/power/runtime_status", "active\n");
    assert_eq!(nvidia_runtime_active(&asleep), Some(true));
    // awake but polling disabled => no data, and nvidia-smi is not run
    assert_eq!(probe_gpu(&asleep, false), GpuState::Unknown);

    w(
        &asleep,
        "sys/bus/pci/devices/0000:01:00.0/power/runtime_status",
        "unsupported\n",
    );
    assert_eq!(nvidia_runtime_active(&asleep), Some(true));

    // the HDMI audio function of the same card is not a display device
    let audio = fresh("pci-audio");
    w(&audio, "sys/bus/pci/devices/0000:01:00.1/vendor", "0x10de\n");
    w(&audio, "sys/bus/pci/devices/0000:01:00.1/class", "0x040300\n");
    assert_eq!(nvidia_runtime_active(&audio), None);
}

#[test]
fn amd_gpu_load() {
    let root = fresh("amd");
    w(&root, "sys/class/drm/card1/device/gpu_busy_percent", "63\n");
    assert_eq!(
        probe_gpu(&root, true),
        GpuState::Active(GpuStats {
            util: 63.0,
            clock_mhz: None,
            temp_c: None,
            power_w: None,
            mem_used_mib: None,
            mem_total_mib: None,
            pstate: None,
            name: None,
        })
    );
}

#[test]
fn names() {
    let root = fresh("dmi");
    assert_eq!(device_name(&root), "Lenovo Legion");
    w(&root, "sys/class/dmi/id/product_version", "To Be Filled By O.E.M.\n");
    w(&root, "sys/class/dmi/id/product_name", "83DG\n");
    assert_eq!(device_name(&root), "83DG");
    w(&root, "sys/class/dmi/id/product_version", "Legion Pro 7 16IRX8H\n");
    assert_eq!(device_name(&root), "Legion Pro 7 16IRX8H");

    assert_eq!(mode_label("low-power"), "Quiet");
    assert_eq!(mode_label("balanced"), "Balanced");
    assert_eq!(mode_label("max-power"), "Max Power");
    assert_eq!(mode_label("weird-new-mode"), "weird-new-mode");
}

#[test]
fn hexagon_gauge_path() {
    let (cx, cy, r) = (50.0, 50.0, 40.0);
    let empty = hex_path(cx, cy, r, 0.0);
    assert_eq!(empty.len(), 1);
    assert!((empty[0].0 - cx).abs() < 1e-3 && (empty[0].1 - (cy + r)).abs() < 1e-3); // starts at the bottom

    let full = hex_path(cx, cy, r, 1.0);
    assert_eq!(full.len(), 7);
    assert!((full[0].0 - full[6].0).abs() < 1e-3 && (full[0].1 - full[6].1).abs() < 1e-3); // closed

    let half = hex_path(cx, cy, r, 0.5);
    let end = half.last().unwrap();
    assert!((end.0 - cx).abs() < 1e-3 && (end.1 - (cy - r)).abs() < 1e-3); // ends at the top

    let small = hex_path(cx, cy, r, 0.1);
    assert_eq!(small.len(), 2); // partial first side
    assert!(hex_path(cx, cy, r, 5.0).len() == 7 && hex_path(cx, cy, r, -1.0).len() == 1);
    // clamped
}
