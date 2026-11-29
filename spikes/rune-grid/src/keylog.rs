//! Every key event the root element hears, one line each, appended to `logs/keys-<label>.txt`.
//!
//! Two layers are logged. `PHYS` lines come from `El::on_physical_input`, which runs before
//! Rune's focus navigation and shortcuts and carries release and repeat. `LOGI` lines come from
//! `El::on_key`, the logical layer after it: a key with a `PHYS` line and no `LOGI` line was
//! taken by the runtime on the way. The root consumes every logical key, so Tab never reaches
//! focus navigation; `FOCUS` lines would show focus moving anyway.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use rune::{Key, KeyEvent, Mods, PhysicalInput, PhysicalKeyCode, Tx};

use crate::State;

/// `--pass-keys`: `on_key` returns false, so Rune's focus navigation gets Tab. A control run
/// that shows the check can fail (a `FOCUS decoy gained` line appears).
pub static PASS_KEYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Set by a physical Tab press, cleared when the logical Tab reaches `on_key`. Still set at the
/// next physical key event means the runtime swallowed the Tab: a `FAIL` line is written.
static TAB_PENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static LOG: Mutex<Option<File>> = Mutex::new(None);
static T0: OnceLock<Instant> = OnceLock::new();

fn ms() -> f64 { T0.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0 }

pub fn open(label: &str) {
    let _ = ms();
    let path = format!("logs/keys-{label}.txt");
    let _ = std::fs::create_dir_all("logs");
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(f) => {
            *LOG.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
            note(&format!("START label={label} pid={}", std::process::id()));
            eprintln!("rune-grid: logging keys to {path}");
        }
        Err(e) => eprintln!("rune-grid: cannot open {path}: {e}"),
    }
}

fn write(line: &str) {
    if let Some(f) = LOG.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let _ = writeln!(f, "{line}");
        let _ = f.flush();
    }
}

/// A free-form line (focus changes, start markers) with the same timestamp column.
pub fn note(what: &str) { write(&format!("{:>10.1} {what}", ms())); }

/// Vim-style modifier prefix: `S-C-A-D-` for Shift, Ctrl, Alt, Super; `-` for none.
pub fn mods_str(m: Mods) -> String {
    let mut s = String::new();
    if m.shift { s.push_str("S-"); }
    if m.ctrl { s.push_str("C-"); }
    if m.alt { s.push_str("A-"); }
    if m.logo { s.push_str("D-"); }
    if s.is_empty() { s.push('-'); }
    s
}

/// `     123.4 PHYS down    ArrowDown        mods=S-C-    repeat=false`
pub fn phys_line(t_ms: f64, key: &str, mods: Mods, pressed: bool, repeat: bool) -> String {
    format!("{t_ms:>10.1} PHYS {:<7} {key:<16} mods={:<8} repeat={repeat}",
        if pressed { "down" } else { "up" }, mods_str(mods))
}

pub fn key_name(k: PhysicalKeyCode) -> String { format!("{k:?}") }

pub fn on_physical(s: &mut State, ev: &PhysicalInput, _tx: &mut Tx) -> bool {
    match ev {
        PhysicalInput::Key { key, mods, pressed, repeat, .. } => {
            use std::sync::atomic::Ordering::Relaxed;
            if TAB_PENDING.swap(false, Relaxed) { note("FAIL Tab pressed but no logical Tab reached on_key"); }
            if *key == PhysicalKeyCode::Tab && *pressed { TAB_PENDING.store(true, Relaxed); }
            s.keys_seen += 1;
            write(&phys_line(ms(), &key_name(*key), *mods, *pressed, *repeat));
            if *key == PhysicalKeyCode::Space && *pressed && !*repeat { s.toggle_play(); }
        }
        PhysicalInput::Modifiers(m) => note(&format!("PHYS mods   {}", mods_str(*m))),
        PhysicalInput::FocusLost => note("PHYS focus-lost"),
    }
    // Let the logical layer see it too, so the log shows what reaches `on_key`.
    false
}

pub fn logi_line(t_ms: f64, key: &Key, mods: Mods, repeat: bool) -> String {
    let k = match key { Key::Text(t) => format!("Text({t:?})"), other => format!("{other:?}") };
    format!("{t_ms:>10.1} LOGI down    {k:<16} mods={:<8} repeat={repeat}", mods_str(mods))
}

pub fn on_key(_s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    write(&logi_line(ms(), &ev.key, ev.mods, tx.key_repeat()));
    if ev.key == Key::Tab { TAB_PENDING.store(false, std::sync::atomic::Ordering::Relaxed); }
    !PASS_KEYS.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phys_line_format() {
        let m = Mods { shift: true, ctrl: true, ..Mods::default() };
        let l = phys_line(1234.56, "ArrowDown", m, true, false);
        assert_eq!(l, "    1234.6 PHYS down    ArrowDown        mods=S-C-     repeat=false");
        let l = phys_line(5.0, "KeyA", Mods::default(), false, true);
        assert_eq!(l, "       5.0 PHYS up      KeyA             mods=-        repeat=true");
    }

    #[test]
    fn mods_are_distinct() {
        let c = Mods { ctrl: true, cmd: true, ..Mods::default() };
        let sc = Mods { shift: true, ..c };
        assert_eq!(mods_str(c), "C-");
        assert_eq!(mods_str(sc), "S-C-");
        assert_ne!(mods_str(c), mods_str(sc));
    }

    #[test]
    fn key_names_are_winit_codes() {
        assert_eq!(key_name(PhysicalKeyCode::Tab), "Tab");
        assert_eq!(key_name(PhysicalKeyCode::KeyZ), "KeyZ");
    }

    #[test]
    fn logi_line_format() {
        let l = logi_line(1.0, &Key::Text("a".into()), Mods::default(), false);
        assert!(l.contains("LOGI down    Text(\"a\")"), "{l}");
    }
}
