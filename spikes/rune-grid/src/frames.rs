//! Frame timing for `--bench N`: intervals between frames, written to `logs/frames.txt`.
//!
//! Two clocks are kept. `on_frame_presented` gives real scanout times, but only on Wayland
//! compositors that advertise `wp_presentation` (not X11). `on_frame_encoded` runs on every
//! desktop window and gives when each `Drawn` frame finished encoding, plus Rune's own update
//! and encode costs. The report lists both; presented intervals are the ones to judge when
//! present, encoded intervals otherwise.

use std::sync::Mutex;
use std::time::Instant;

use rune::{FrameEncoded, FrameOutcome, FramePresented};

#[derive(Default)]
struct Rec {
    first: Option<Instant>,
    last_encoded: Option<Instant>,
    last_presented: Option<Instant>,
    encoded_ms: Vec<f64>,
    presented_ms: Vec<f64>,
    update_ms: Vec<f64>,
    encode_ms: Vec<f64>,
    skipped: u64,
    unchanged: u64,
    discarded: u64,
    refresh_hz: Option<f64>,
}

static REC: Mutex<Option<Rec>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Rec) -> R) -> R {
    let mut g = REC.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Rec::default))
}

/// Frames in the first second (window mapping, shader warm-up, font loading) are not counted.
const WARMUP_S: f64 = 1.0;

fn warm(r: &Rec, at: Instant) -> bool {
    r.first.is_some_and(|f| at.duration_since(f).as_secs_f64() >= WARMUP_S)
}

pub fn on_encoded(f: &FrameEncoded) {
    with(|r| {
        let at = f.at();
        r.first.get_or_insert(at);
        match f.outcome() {
            FrameOutcome::Drawn => {}
            FrameOutcome::Unchanged => { r.unchanged += 1; return; }
            _ => { r.skipped += 1; return; }
        }
        if let Some(hz) = f.refresh_hz() { r.refresh_hz = Some(hz); }
        if warm(r, at) {
            if let Some(prev) = r.last_encoded { r.encoded_ms.push(at.duration_since(prev).as_secs_f64() * 1000.0); }
            if let Some(u) = f.update_ms() { r.update_ms.push(u); }
            if let Some(e) = f.encode_ms() { r.encode_ms.push(e); }
        }
        r.last_encoded = Some(at);
    });
}

pub fn on_presented(p: &FramePresented) {
    with(|r| {
        let Some(at) = p.presented_at() else { r.discarded += 1; return };
        if warm(r, at) {
            if let Some(prev) = r.last_presented { r.presented_ms.push(at.duration_since(prev).as_secs_f64() * 1000.0); }
        }
        r.last_presented = Some(at);
    });
}

/// True once `secs` have passed since the first frame (plus warm-up).
pub fn bench_due(secs: f64) -> bool {
    with(|r| r.first.is_some_and(|f| f.elapsed().as_secs_f64() >= secs + WARMUP_S))
}

pub struct Stats { pub count: usize, pub mean: f64, pub p50: f64, pub p95: f64, pub p99: f64, pub max: f64,
    pub over_16_7: usize, pub over_33: usize }

/// Nearest-rank percentiles over frame intervals in ms.
pub fn stats(xs: &[f64]) -> Option<Stats> {
    if xs.is_empty() { return None; }
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    let pct = |p: f64| v[(((p / 100.0) * v.len() as f64).ceil() as usize).clamp(1, v.len()) - 1];
    Some(Stats {
        count: v.len(),
        mean: v.iter().sum::<f64>() / v.len() as f64,
        p50: pct(50.0), p95: pct(95.0), p99: pct(99.0), max: v[v.len() - 1],
        over_16_7: v.iter().filter(|&&x| x > 16.7).count(),
        over_33: v.iter().filter(|&&x| x > 33.0).count(),
    })
}

/// Intervals longer than 1.5 refresh periods: at least one vsync was missed.
pub fn missed(xs: &[f64], refresh_hz: Option<f64>) -> Option<usize> {
    let period = 1000.0 / refresh_hz.filter(|hz| *hz > 0.0)?;
    Some(xs.iter().filter(|&&x| x > 1.5 * period).count())
}

pub fn stats_block(name: &str, xs: &[f64], refresh_hz: Option<f64>) -> String {
    let missed = match missed(xs, refresh_hz) {
        Some(n) => format!("  missed-vsync (>1.5 x {:.2} ms)  {n}\n", 1000.0 / refresh_hz.unwrap_or(60.0)),
        None => String::new(),
    };
    match stats(xs) {
        None => format!("{name}: no samples\n"),
        Some(s) => format!(
            "{name}:\n  count  {}\n  mean   {:.2} ms\n  p50    {:.2} ms\n  p95    {:.2} ms\n  p99    {:.2} ms\n  max    {:.2} ms\n  >16.7  {}\n  >33    {}\n  p99<=16.7ms  {}\n",
            s.count, s.mean, s.p50, s.p95, s.p99, s.max, s.over_16_7, s.over_33,
            if s.p99 <= 16.7 { "PASS" } else { "FAIL" }) + &missed,
    }
}

pub fn write_report(all_rows: bool) {
    let text = with(|r| {
        let mut t = String::new();
        t.push_str(&format!("rune-grid frame report ({} rows drawn per frame)\n",
            if all_rows { "all 256" } else { "only visible" }));
        t.push_str(&format!("refresh_hz {:?}   drawn-after-warmup {}   unchanged {}   skipped {}   presented-discarded {}\n\n",
            r.refresh_hz, r.encoded_ms.len(), r.unchanged, r.skipped, r.discarded));
        t.push_str(&stats_block("presented interval (wp_presentation scanout; empty on X11)", &r.presented_ms, r.refresh_hz));
        t.push('\n');
        t.push_str(&stats_block("encoded interval (every Drawn frame)", &r.encoded_ms, r.refresh_hz));
        t.push('\n');
        t.push_str(&stats_block("update cost per frame (view+layout)", &r.update_ms, None));
        t.push('\n');
        t.push_str(&stats_block("encode cost per frame", &r.encode_ms, None));
        t
    });
    let path = if all_rows { "logs/frames-all-rows.txt" } else { "logs/frames.txt" };
    let _ = std::fs::create_dir_all("logs");
    match std::fs::write(path, &text) {
        Ok(()) => eprintln!("rune-grid: wrote {path}\n{text}"),
        Err(e) => eprintln!("rune-grid: cannot write {path}: {e}\n{text}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_nearest_rank() {
        let xs: Vec<f64> = (1..=100).map(f64::from).collect();
        let s = stats(&xs).unwrap();
        assert_eq!((s.p50, s.p95, s.p99, s.max), (50.0, 95.0, 99.0, 100.0));
        assert_eq!(s.over_33, 67);
        assert!(stats(&[]).is_none());
        assert_eq!(missed(&[16.7, 16.9, 25.1, 33.4], Some(60.0)), Some(2));
        assert_eq!(missed(&[16.7], None), None);
    }
}
