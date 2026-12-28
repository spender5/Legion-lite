use legion_core::{is_root, Legion};
use std::process::ExitCode;

const HELP: &str = "legion-cli [--root DIR] <command>

  status                      sensors, power mode, toggles, fan curves
  profile [NAME]              show or set the power mode
  toggle NAME on|off          flip a switch (fan_unlock, battery_conservation, ...)
";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = "/".to_string();
    if args.first().map(String::as_str) == Some("--root") {
        if args.len() < 2 {
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
        root = args[1].clone();
        args.drain(0..2);
    }
    let lll = Legion::detect_in(&root);

    let result: Result<(), legion_core::Error> = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["status"] => {
            status(&lll);
            Ok(())
        }
        ["profile"] => lll.profile().map(|p| println!("{p}")),
        ["profile", name] => lll.set_profile(name),
        ["toggle", name, state @ ("on" | "off")] => lll.set_toggle(name, *state == "on"),
        _ => {
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn status(lll: &Legion) {
    println!("module loaded : {}", lll.module_loaded());
    println!(
        "hwmon         : {}",
        lll.hwmon_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "not found".into())
    );
    println!("root          : {}", is_root());
    match (lll.profile(), lll.profile_choices()) {
        (Ok(p), Ok(c)) => println!("power mode    : {p}  (choices: {})", c.join(", ")),
        _ => println!("power mode    : unavailable"),
    }
    if let Some(u) = lll.fan_unit() {
        println!("fan unit      : {u}");
    }
    let s = lll.sensors();
    for f in &s.fans {
        println!("{:<14}: {:.0} RPM", f.label, f.value);
    }
    for t in &s.temps {
        println!("{:<14}: {:.1} C", t.label, t.value);
    }
    for t in lll.toggles() {
        println!("{:<14}: {}", t.name, if t.on { "on" } else { "off" });
    }
    for c in lll.fan_curves() {
        println!("fan {} curve:", c.fan);
        for p in &c.points {
            println!(
                "  point {:>2}  temp={:?}  pwm={:?}  hyst={:?}",
                p.index, p.temp, p.pwm, p.temp_hyst
            );
        }
    }
}
