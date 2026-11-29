//! Drives the built app headless with a Rune `--script` and checks the key log against the
//! plan's I/O matrix: Tab/S-Tab reach the app without moving focus, C- and S-C- arrows carry
//! distinct mods, a press logged with `repeat=true` is told apart from one with `repeat=false`,
//! and each press's release is logged. The script sends a plain `a` and a separate
//! repeat-flagged `a`, each released at once: that is not a hold. A real hold (one press, a run of
//! repeats, one release) and the triads need a keyboard, so they stay hardware checks
//! (RESULTS.md run guide).

use std::path::PathBuf;
use std::process::Command;

const SCRIPT: &str = r#"{"events": [
 {"t": 0.2, "type": "key", "name": "Tab", "code": "Tab"},
 {"t": 0.3, "type": "key", "name": "Tab", "shift": true, "code": "Tab"},
 {"t": 0.4, "type": "key", "name": "ArrowLeft", "ctrl": true, "code": "ArrowLeft"},
 {"t": 0.5, "type": "key", "name": "ArrowLeft", "ctrl": true, "shift": true, "code": "ArrowLeft"},
 {"t": 0.6, "type": "key", "name": "a", "code": "a"},
 {"t": 0.7, "physical": "a", "repeat": true}
]}"#;

fn run(label: &str, extra: &[&str]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(label);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("keys.json"), SCRIPT).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_rune-grid"))
        .current_dir(&dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .args(["--script", "keys.json", "--snap", "k.png", "--at", "1.0", "--label", label])
        .args(extra)
        .status()
        .expect("run rune-grid");
    assert!(status.success(), "rune-grid exited with {status}");
    // Headless render: no display, a PNG comes out.
    let png = std::fs::read(dir.join("k.png")).expect("headless --snap wrote a PNG");
    assert!(png.starts_with(b"\x89PNG"), "not a PNG");
    std::fs::read_to_string(dir.join(format!("logs/keys-{label}.txt"))).expect("key log written")
}

fn lines<'a>(log: &'a str, pat: &[&str]) -> Vec<&'a str> {
    log.lines().filter(|l| pat.iter().all(|p| l.contains(p))).collect()
}

#[test]
fn tab_and_chords_reach_the_app_and_focus_stays() {
    let log = run("t-script", &[]);
    // Tab and S-Tab: physical press, logical press, release.
    for mods in ["mods=- ", "mods=S- "] {
        assert_eq!(lines(&log, &["PHYS down", "Tab", mods]).len(), 1, "{mods}\n{log}");
        assert_eq!(lines(&log, &["LOGI down", "Tab", mods]).len(), 1, "{mods}\n{log}");
        assert_eq!(lines(&log, &["PHYS up", "Tab", mods]).len(), 1, "{mods}\n{log}");
    }
    assert!(lines(&log, &["FOCUS decoy gained"]).is_empty(), "focus moved\n{log}");
    assert!(lines(&log, &["FAIL"]).is_empty(), "no FAIL line in a normal run\n{log}");
    // C-Left and S-C-Left are distinct.
    assert_eq!(lines(&log, &["PHYS down", "ArrowLeft", "mods=C- "]).len(), 1, "{log}");
    assert_eq!(lines(&log, &["PHYS down", "ArrowLeft", "mods=S-C- "]).len(), 1, "{log}");
    // A plain press is repeat=false, a repeat-flagged one is repeat=true, both come back up.
    assert_eq!(lines(&log, &["PHYS down", "KeyA", "repeat=false"]).len(), 1, "{log}");
    assert_eq!(lines(&log, &["PHYS down", "KeyA", "repeat=true"]).len(), 1, "{log}");
    assert_eq!(lines(&log, &["PHYS up", "KeyA"]).len(), 2, "{log}");
}

#[test]
fn control_run_detects_focus_moving() {
    let log = run("t-script-pass", &["--pass-keys"]);
    assert!(!lines(&log, &["FOCUS decoy gained"]).is_empty(), "--pass-keys should let Tab move focus\n{log}");
    assert!(!lines(&log, &["FAIL"]).is_empty(), "the control run logs a FAIL line\n{log}");
}
