//! Throwaway spike: a 16-track x 256-row tracker pattern grid in Rune, scrolled under a fake
//! playhead, with every key event and frame timing logged to plain-text files.
//!
//! See RESULTS.md for the run guide. Not a starting point for the real editor.

mod frames;
mod keylog;

use std::time::Duration;

use rune::{App, AppSpec, Color, Cx, El, Family, Span, TextStyle, Tx, col, el, oklch, oklcha, rich, row, text};

pub const TRACKS: usize = 16;
pub const ROWS: usize = 256;
pub const BPM: f64 = 125.0;
pub const LPB: f64 = 4.0;

const FONT: TextStyle = TextStyle::new(10.0, 400.0).family(Family::Mono).lh(ROW_H);
const ROW_H: f32 = 16.0;
const PAD_X: f32 = 8.0;

/// Rows per second at a tempo: one beat is `lpb` rows.
pub fn rows_per_sec(bpm: f64, lpb: f64) -> f64 { bpm * lpb / 60.0 }

/// Playhead position in rows after `secs` of playback from `start`, wrapped into `0..rows`.
pub fn playhead_at(start: f64, secs: f64, rps: f64, rows: usize) -> f64 {
    (start + secs * rps).rem_euclid(rows as f64)
}

/// Top y of row `r` (an unwrapped row index) so that the row under the fractional playhead `p`
/// sits centred in a viewport `h` tall. Continuous in `p`, so the grid glides rather than jumps.
pub fn row_top(r: f64, p: f64, h: f32, row_h: f32) -> f32 {
    h / 2.0 - row_h / 2.0 + ((r - p) as f32) * row_h
}

/// Unwrapped row indices that touch a viewport `h` tall around playhead `p`, plus one row of
/// margin each side.
pub fn visible_rows(p: f64, h: f32, row_h: f32) -> std::ops::RangeInclusive<i64> {
    let half = (h / 2.0 / row_h).ceil() as i64 + 1;
    let c = p.floor() as i64;
    (c - half)..=(c + half)
}

#[derive(Clone, Copy, Default)]
pub struct Cell {
    note: Option<(u8, u8)>, // (semitone 0..12, octave)
    inst: Option<u8>,
    vol: Option<u8>,
    fx: Option<(u8, u8)>, // (type, param)
}

pub struct State {
    pattern: Vec<[Cell; TRACKS]>,
    playing: bool,
    /// Playhead in rows at the moment play last started or stopped.
    anchor: f64,
    /// Poll clock (seconds) when play last started.
    started_at: f64,
    /// Current fractional playhead row.
    playhead: f64,
    /// Last poll clock, for stop.
    clock: f64,
    all_rows: bool,
    label: String,
    bench: Option<f64>,
    focused_once: bool,
    pub keys_seen: u64,
}

/// xorshift64*: a fixed seed so every run (and the PNG) shows the same pattern.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

fn fake_pattern() -> Vec<[Cell; TRACKS]> {
    let mut rng = Rng(0x5EED_A11A_7AC4_E512);
    (0..ROWS)
        .map(|r| {
            let mut cells = [Cell::default(); TRACKS];
            for (t, c) in cells.iter_mut().enumerate() {
                // Drums on the beat in the first tracks, sparser melody further right.
                let p = if t < 3 && r % 4 == 0 { 80 } else { 22 };
                if rng.below(100) < p {
                    c.note = Some((rng.below(12) as u8, 2 + rng.below(4) as u8));
                    c.inst = Some(1 + rng.below(0x1F) as u8);
                }
                if rng.below(100) < 30 { c.vol = Some(rng.below(0x80) as u8); }
                if rng.below(100) < 15 { c.fx = Some((rng.below(16) as u8, rng.below(256) as u8)); }
            }
            cells
        })
        .collect()
}

fn args() -> (String, Option<f64>, bool) {
    let extra = rune::extra_args();
    let mut label = "unlabelled".to_string();
    let mut bench = None;
    let mut all_rows = false;
    let mut it = extra.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--label" => if let Some(v) = it.next() { label = v.clone() },
            "--bench" => bench = it.next().and_then(|v| v.parse().ok()),
            "--all-rows" => all_rows = true,
            "--pass-keys" => keylog::PASS_KEYS.store(true, std::sync::atomic::Ordering::Relaxed),
            other => eprintln!("rune-grid: ignoring argument {other:?}"),
        }
    }
    (label, bench, all_rows)
}

fn init() -> State {
    let (label, bench, all_rows) = args();
    new_state(label, bench, all_rows)
}

fn new_state(label: String, bench: Option<f64>, all_rows: bool) -> State {
    State {
        pattern: fake_pattern(),
        playing: bench.is_some(),
        anchor: 0.0,
        started_at: 0.0,
        playhead: 0.0,
        clock: 0.0,
        all_rows,
        label,
        bench,
        focused_once: false,
        keys_seen: 0,
    }
}

impl State {
    pub fn toggle_play(&mut self) {
        if self.playing { self.anchor = self.playhead; } else { self.anchor = self.playhead; self.started_at = self.clock; }
        self.playing = !self.playing;
    }
}

fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    s.clock = clock;
    let mut changed = false;
    if !s.focused_once {
        s.focused_once = true;
        tx.focus("root", false);
        changed = true;
    }
    if let Some(secs) = s.bench {
        if frames::bench_due(secs) {
            frames::write_report(s.all_rows);
            tx.quit();
            return changed;
        }
    }
    if s.playing {
        s.playhead = playhead_at(s.anchor, clock - s.started_at, rows_per_sec(BPM, LPB), ROWS);
        // Ask for the next frame: playback redraws at the display's rate.
        tx.wake_after(Duration::ZERO);
        tx.instant();
        changed = true;
    }
    changed
}

const NOTES: [&str; 12] = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];

struct Palette { bg: Color, beat: Color, bar: Color, play: Color, num: Color, num_beat: Color,
    empty: Color, note: Color, inst: Color, vol: Color, fx: Color, sep: Color, head: Color }

fn palette() -> Palette {
    Palette {
        bg: oklch(0.14, 0.01, 260.0),
        beat: oklch(0.17, 0.012, 260.0),
        bar: oklch(0.20, 0.015, 260.0),
        play: oklcha(0.55, 0.12, 250.0, 0.28),
        num: oklch(0.50, 0.02, 260.0),
        num_beat: oklch(0.75, 0.04, 260.0),
        empty: oklch(0.32, 0.015, 260.0),
        note: oklch(0.90, 0.02, 90.0),
        inst: oklch(0.75, 0.13, 150.0),
        vol: oklch(0.72, 0.13, 230.0),
        fx: oklch(0.75, 0.15, 30.0),
        sep: oklch(0.26, 0.015, 260.0),
        head: oklch(0.85, 0.03, 260.0),
    }
}

/// One row as a single text run with a coloured span per field: `NNN|C-4 01 40 0C00|...`.
fn row_line(r: usize, cells: &[Cell; TRACKS], pal: &Palette) -> El {
    let mut s = String::with_capacity(4 + TRACKS * 16);
    let mut spans = Vec::with_capacity(1 + TRACKS * 5);
    let mut push = |s: &mut String, piece: &str, c: Color| {
        let a = s.len();
        s.push_str(piece);
        spans.push(Span::new(a, s.len()).color(c));
    };
    let numc = if r % 4 == 0 { pal.num_beat } else { pal.num };
    push(&mut s, &format!("{r:03}"), numc);
    for c in cells {
        push(&mut s, "|", pal.sep);
        match c.note {
            Some((n, o)) => push(&mut s, &format!("{}{o}", NOTES[n as usize]), pal.note),
            None => push(&mut s, "...", pal.empty),
        }
        s.push(' ');
        match c.inst { Some(i) => push(&mut s, &format!("{i:02X}"), pal.inst), None => push(&mut s, "..", pal.empty) }
        s.push(' ');
        match c.vol { Some(v) => push(&mut s, &format!("{v:02X}"), pal.vol), None => push(&mut s, "..", pal.empty) }
        s.push(' ');
        match c.fx {
            Some((t, p)) => push(&mut s, &format!("{t:02X}{p:02X}"), pal.fx),
            None => push(&mut s, "....", pal.empty),
        }
    }
    rich(s, spans).font(FONT).nowrap()
}

fn header(s: &State, pal: &Palette) -> El {
    let status = format!(
        "rune-grid spike   {}   row {:06.2}   {BPM} BPM  LPB {LPB}   {} rows drawn   label={}   keys={}   Space: play/stop",
        if s.playing { "PLAY" } else { "STOP" },
        s.playhead,
        if s.all_rows { "all 256" } else { "visible" },
        s.label,
        s.keys_seen,
    );
    // A second focusable element: if Tab moved focus, it would land here, and the key log says so.
    let decoy = el().key("decoy").focusable(true).size(60.0, ROW_H).fill(pal.bar)
        .on_focus_change(|_: &mut State, gained, _| {
            keylog::note(&format!("FOCUS decoy {}", if gained { "gained" } else { "lost" }));
            if gained { keylog::note("FAIL focus moved to the decoy: Tab/S-Tab drove focus navigation"); }
        })
        .child(text("decoy").font(FONT).color(pal.num));
    row().w_full().h(ROW_H + 8.0).px(PAD_X).gap(16.0).items_center().fill(pal.bar)
        .child(text(status).font(FONT).color(pal.head).nowrap())
        .child(decoy)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let pal = palette();
    let h = cx.layout_size("grid").map_or(800.0, |sz| sz[1]);
    let p = s.playhead;
    let n = ROWS as i64;

    let mut grid = el().key("grid").w_full().grow(1.0).min_h(0.0).fill(pal.bg).clip_rounded(0.0);

    let rows: Vec<i64> = if s.all_rows {
        // Every row, each at the copy nearest the playhead, so the loop still reads as wrapped.
        (0..n).map(|r| {
            let d = (r as f64 - p + n as f64 / 2.0).rem_euclid(n as f64) - n as f64 / 2.0;
            (p + d).round() as i64
        }).collect()
    } else {
        visible_rows(p, h, ROW_H).collect()
    };

    // Beat bands under the text.
    for &u in &rows {
        let r = u.rem_euclid(n) as usize;
        if r % 4 == 0 {
            let band = if r % 16 == 0 { pal.bar } else { pal.beat };
            grid = grid.child(el().key(format!("b{u}")).w_full().h(ROW_H).fill(band)
                .absolute(0.0, row_top(u as f64, p, h, ROW_H)));
        }
    }
    // The playhead bar stays centred; the rows move under it.
    grid = grid.child(el().key("playhead").w_full().h(ROW_H).fill(pal.play).absolute(0.0, h / 2.0 - ROW_H / 2.0));
    for &u in &rows {
        let r = u.rem_euclid(n) as usize;
        grid = grid.child(row_line(r, &s.pattern[r], &pal).key(format!("r{u}"))
            .absolute(PAD_X, row_top(u as f64, p, h, ROW_H)));
    }

    col().key("root").w_full().h_full().fill(pal.bg)
        .focusable(true)
        .on_physical_input(keylog::on_physical)
        .on_key(keylog::on_key)
        .on_focus_change(|_: &mut State, gained, _| keylog::note(&format!("FOCUS root {}", if gained { "gained" } else { "lost" })))
        .child(header(s, &pal))
        .child(grid)
}

fn main() {
    let (label, _, _) = args();
    keylog::open(&label);
    let spec = AppSpec::<State> {
        poll: Some(poll),
        scenes: &[("mid", |s| s.playhead = 100.4)],
        ..AppSpec::new("rune-grid spike", (1680.0, 1000.0), init, view)
    };
    App::new(spec)
        .on_frame_encoded(frames::on_encoded)
        .on_frame_presented(frames::on_presented)
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempo_is_125_bpm_lpb_4() {
        let rps = rows_per_sec(125.0, 4.0);
        assert!((rps - 8.3333).abs() < 1e-3, "{rps}");
    }

    #[test]
    fn playhead_advances_and_wraps_at_256() {
        let rps = rows_per_sec(BPM, LPB);
        assert!((playhead_at(0.0, 1.2, rps, ROWS) - 10.0).abs() < 1e-9);
        // 256 rows take 30.72 s; one second past that is 8.33 rows in again.
        let p = playhead_at(0.0, 30.72 + 1.0, rps, ROWS);
        assert!((p - rps).abs() < 1e-9, "{p}");
        assert!(playhead_at(250.0, 1.0, rps, ROWS) < 3.0);
    }

    #[test]
    fn playhead_row_is_centred_and_motion_is_continuous() {
        let (h, rh) = (800.0, 16.0);
        // The row under an integral playhead sits exactly centred.
        assert_eq!(row_top(42.0, 42.0, h, rh), 400.0 - 8.0);
        // Half a row later it has moved up half a row: no jumping row by row.
        assert_eq!(row_top(42.0, 42.5, h, rh), 400.0 - 8.0 - 8.0);
        assert_eq!(row_top(43.0, 42.0, h, rh) - row_top(42.0, 42.0, h, rh), rh);
    }

    #[test]
    fn visible_rows_cover_the_viewport_and_no_more() {
        let (h, rh) = (800.0, 16.0);
        let v = visible_rows(100.3, h, rh);
        assert!(row_top(*v.start() as f64, 100.3, h, rh) <= -rh + 0.01);
        assert!(row_top(*v.end() as f64, 100.3, h, rh) >= h - rh);
        assert!(v.count() < 60, "only about a screen of rows is built");
    }

    #[test]
    fn toggle_play_keeps_position() {
        let mut s = new_state("test".into(), None, false);
        s.playing = false;
        s.clock = 5.0;
        s.playhead = 12.5;
        s.toggle_play();
        assert!(s.playing);
        assert_eq!((s.anchor, s.started_at), (12.5, 5.0));
        s.playhead = 20.0;
        s.toggle_play();
        assert!(!s.playing);
        assert_eq!(s.anchor, 20.0);
    }

    #[test]
    fn pattern_is_seeded() {
        let a = fake_pattern();
        let b = fake_pattern();
        assert_eq!(a.len(), ROWS);
        assert!(a.iter().zip(&b).all(|(x, y)| x.iter().zip(y).all(|(c, d)| c.note == d.note && c.fx == d.fx)));
    }
}
