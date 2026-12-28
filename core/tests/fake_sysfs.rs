use legion_core::stats::{format_minutes, format_uptime, read_battery, read_system};
use legion_core::{validate_curve, CurvePoint, FanCurve, Legion};
use std::fs;
use std::path::{Path, PathBuf};

fn w(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

fn r(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap().trim().to_string()
}

fn fake(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    let hw = "sys/class/hwmon/hwmon7";
    w(&root, "sys/class/hwmon/hwmon0/name", "acpitz\n");
    w(&root, &format!("{hw}/name"), "legion_hwmon\n");
    w(&root, &format!("{hw}/fan1_input"), "2400\n");
    w(&root, &format!("{hw}/fan1_label"), "Fan 1\n");
    w(&root, &format!("{hw}/fan2_input"), "2600\n");
    w(&root, &format!("{hw}/temp1_input"), "65000\n");
    w(&root, &format!("{hw}/temp1_label"), "CPU Temperature\n");
    for (i, (t, p)) in [(40, 0), (55, 60), (70, 140), (85, 255)].iter().enumerate() {
        let i = i + 1;
        w(&root, &format!("{hw}/pwm1_auto_point{i}_pwm"), &format!("{p}\n"));
        w(&root, &format!("{hw}/pwm1_auto_point{i}_temp"), &format!("{t}\n"));
        w(&root, &format!("{hw}/pwm2_auto_point{i}_pwm"), &format!("{p}\n"));
    }
    w(&root, &format!("{hw}/pwm1_auto_point1_temp_hyst"), "5\n");
    w(&root, &format!("{hw}/fancurve_defaults_powermode"), "0\n");
    w(&root, "sys/firmware/acpi/platform_profile", "balanced\n");
    w(
        &root,
        "sys/firmware/acpi/platform_profile_choices",
        "quiet balanced performance\n",
    );
    let drv = "sys/devices/platform/legion";
    w(&root, &format!("{drv}/fan_unlock"), "0\n");
    w(&root, &format!("{drv}/battery_conservation"), "1\n");
    w(&root, &format!("{drv}/rapidcharge"), "0\n");
    w(&root, &format!("{drv}/fancurve_speed_unit"), "percent\n");
    w(&root, &format!("{drv}/fan_fullspeed"), "0\n");
    w(&root, &format!("{drv}/leds/platform::kbd_backlight/brightness"), "1\n");
    w(&root, &format!("{drv}/leds/platform::kbd_backlight/max_brightness"), "2\n");
    w(&root, &format!("{drv}/leds/platform::ylogo/brightness"), "0\n");
    w(&root, &format!("{drv}/leds/platform::ylogo/max_brightness"), "1\n");

    // ideapad-laptop owns Fn lock on many models.
    let vpc = "sys/bus/platform/devices/VPC2004:00";
    w(&root, &format!("{vpc}/fn_lock"), "1\n");
    w(&root, &format!("{vpc}/touchpad"), "1\n");
    w(&root, &format!("{vpc}/conservation_mode"), "0\n");

    // Battery + AC.
    w(&root, "sys/class/power_supply/ACAD/type", "Mains\n");
    w(&root, "sys/class/power_supply/ACAD/online", "1\n");
    w(&root, "sys/class/power_supply/BAT1/type", "Battery\n");
    w(&root, "sys/class/power_supply/BAT1/present", "1\n");
    w(&root, "sys/class/power_supply/BAT1/capacity", "77\n");
    w(&root, "sys/class/power_supply/BAT1/status", "Discharging\n");
    w(&root, "sys/class/power_supply/BAT1/energy_now", "46800000\n");
    w(&root, "sys/class/power_supply/BAT1/energy_full", "60870000\n");
    w(&root, "sys/class/power_supply/BAT1/energy_full_design", "60000000\n");
    w(&root, "sys/class/power_supply/BAT1/power_now", "12000000\n");
    w(&root, "sys/class/power_supply/BAT1/cycle_count", "72\n");

    // Static system information.
    w(&root, "sys/class/dmi/id/product_version", "Legion Test 5\n");
    w(&root, "sys/class/dmi/id/sys_vendor", "LENOVO\n");
    w(&root, "sys/class/dmi/id/bios_version", "TESTBIOS\n");
    w(&root, "proc/sys/kernel/osrelease", "6.12.0-test\n");
    w(&root, "proc/sys/kernel/hostname", "legion-test\n");
    w(&root, "etc/os-release", "PRETTY_NAME=\"Arch Linux\"\n");
    w(
        &root,
        "proc/cpuinfo",
        "processor\t: 0\nmodel name\t: Test CPU\nprocessor\t: 1\nmodel name\t: Test CPU\n",
    );
    w(&root, "proc/uptime", "12345.67 9999.00\n");
    root
}

#[test]
fn detects_and_reads_everything() {
    let root = fake("read");
    let l = Legion::detect_in(&root);
    assert!(l.module_loaded());
    assert!(l.hwmon_dir().unwrap().ends_with("hwmon7"));

    let s = l.sensors();
    assert_eq!(s.fans.len(), 2);
    assert_eq!(s.fans[0].value, 2400.0);
    assert_eq!(s.fans[1].label, "Fan 2"); // falls back when no label file
    assert_eq!(s.temps[0].label, "CPU Temperature");
    assert_eq!(s.temps[0].value, 65.0);

    assert_eq!(l.profile().unwrap(), "balanced");
    assert_eq!(l.profile_choices().unwrap(), vec!["quiet", "balanced", "performance"]);
    assert_eq!(l.fan_unit().as_deref(), Some("percent"));

    let t = l.toggles();
    assert_eq!(t.len(), 6); // only the attributes that exist
    assert!(!t.iter().find(|t| t.name == "fan_unlock").unwrap().on);
    assert!(t.iter().find(|t| t.name == "battery_conservation").unwrap().on);
    assert!(t.iter().find(|t| t.name == "fn_lock").unwrap().on);

    let curves = l.fan_curves();
    assert_eq!(curves.len(), 2);
    assert_eq!(curves[0].points.len(), 4);
    assert_eq!(curves[0].points[2].temp, Some(70));
    assert_eq!(curves[1].points[2].temp, None); // fan 2 has no temp files
}

#[test]
fn writes_profile_toggles_and_only_changed_curve_points() {
    let root = fake("write");
    let l = Legion::detect_in(&root);

    l.set_profile("performance").unwrap();
    assert_eq!(r(&root, "sys/firmware/acpi/platform_profile"), "performance");
    assert!(l.set_profile("turbo").is_err());

    l.set_toggle("fan_unlock", true).unwrap();
    assert_eq!(r(&root, "sys/devices/platform/legion/fan_unlock"), "1");
    assert!(l.set_toggle("camera_power", true).is_err()); // not present on this "model"
    assert!(l.set_toggle("../../etc/passwd", true).is_err()); // names are allowlisted

    let mut curve = l.fan_curves().remove(0);
    curve.points[1].pwm = Some(90);
    assert_eq!(l.apply_curve(&curve).unwrap(), 1);
    assert_eq!(r(&root, "sys/class/hwmon/hwmon7/pwm1_auto_point2_pwm"), "90");
    assert_eq!(l.apply_curve(&curve).unwrap(), 0); // idempotent
}

#[test]
fn rejects_unsafe_curves() {
    let pt = |index, pwm, temp| CurvePoint {
        index,
        pwm: Some(pwm),
        temp: Some(temp),
        temp_hyst: None,
    };
    let ok = FanCurve {
        fan: 1,
        points: vec![pt(1, 0, 40), pt(2, 100, 60)],
    };
    assert!(validate_curve(&ok).is_ok());
    let less_cooling_when_hotter = FanCurve {
        fan: 1,
        points: vec![pt(1, 200, 40), pt(2, 100, 60)],
    };
    assert!(validate_curve(&less_cooling_when_hotter).is_err());
    let too_big = FanCurve {
        fan: 1,
        points: vec![pt(1, 300, 40)],
    };
    assert!(validate_curve(&too_big).is_err());
    let temps_backwards = FanCurve {
        fan: 1,
        points: vec![pt(1, 10, 70), pt(2, 20, 50)],
    };
    assert!(validate_curve(&temps_backwards).is_err());
}

#[test]
fn machine_without_driver_degrades_gracefully() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("empty");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let l = Legion::detect_in(&root);
    assert!(!l.module_loaded());
    assert!(!l.has_hwmon());
    assert!(l.sensors().fans.is_empty());
    assert!(l.fan_curves().is_empty());
    assert!(l.toggles().is_empty());
    assert!(l.profile().is_err());
}

#[test]
fn reads_leds_battery_and_system_info() {
    let root = fake("extras");
    let l = Legion::detect_in(&root);

    let leds = l.leds();
    assert_eq!(leds.len(), 2);
    assert!(leds.iter().any(|l| l.label == "Keyboard backlight"));
    assert!(leds.iter().any(|l| l.label == "Lid logo"));
    let kbd = leds.iter().find(|l| l.label == "Keyboard backlight").unwrap();
    assert_eq!(kbd.max, 2);
    assert_eq!(kbd.brightness, 1);
    let w = l.led_write(&kbd.id, 9).unwrap();
    assert_eq!(w.value, "2"); // clamped to max

    let b = read_battery(&root).unwrap();
    assert_eq!(b.name, "BAT1");
    assert_eq!(b.capacity, Some(77));
    assert!(b.discharging());
    assert!(b.on_ac); // the fake AC is online
    assert!((b.energy_now_wh.unwrap() - 46.8).abs() < 0.01);
    assert!((b.health_percent().unwrap() - 101.45).abs() < 0.2);
    assert_eq!(b.cycles, Some(72));
    assert!(b.time_remaining_min().unwrap() > 200);

    let s = read_system(&root);
    assert_eq!(s.model, "Legion Test 5");
    assert_eq!(s.vendor, "LENOVO");
    assert_eq!(s.kernel, "6.12.0-test");
    assert_eq!(s.os, "Arch Linux");
    assert_eq!(s.cpu, "Test CPU");
    assert_eq!(s.cores, 2);
    assert_eq!(s.hostname, "legion-test");
    assert_eq!(format_uptime(12345), "3h 25m");
    assert_eq!(format_minutes(125), "2h 05m");
}

#[test]
fn curve_writes_include_hysteresis_and_restore_defaults() {
    let root = fake("curve-writes");
    let l = Legion::detect_in(&root);
    let mut curve = l.fan_curves().remove(0);
    curve.points[0].temp_hyst = Some(8);
    let writes = l.curve_writes(&curve).unwrap();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].path.ends_with("pwm1_auto_point1_temp_hyst"));
    assert_eq!(writes[0].value, "8");

    assert!(l.fan_defaults_supported());
    assert_eq!(l.fan_defaults_write("performance").unwrap().value, "3");
    assert_eq!(l.fan_defaults_write("custom").unwrap().value, "255");
    assert!(l.fan_defaults_write("nope").is_err());
}

#[test]
fn driver_platform_profile_is_preferred() {
    let root = fake("profile-prefer");
    let drv = "sys/devices/platform/legion/platform-profile/platform-profile-0";
    w(&root, &format!("{drv}/profile"), "quiet\n");
    w(&root, &format!("{drv}/choices"), "quiet balanced performance\n");
    let l = Legion::detect_in(&root);
    assert_eq!(l.profile().unwrap(), "quiet");
    assert_eq!(
        l.profile_write("performance").unwrap().path,
        root.join(format!("{drv}/profile"))
    );
    assert!(l.profile_write("turbo").is_err());
}
