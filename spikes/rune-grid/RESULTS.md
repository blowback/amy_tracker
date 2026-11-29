# Spike results: is Rune up to drawing and driving the pattern grid?

Ticket: `_bmad-output/initiative-amy-tracker/tickets/spike-rune-pattern-grid.md` (ticket 1).
Rune: `github.com/anomalyco/rune` branch `dev`, rev `79a187d0e481d638f6a61864063f94492e02ff04`,
built with Rust 1.99.1 (pinned in `rust-toolchain.toml`), feature `tooling` (keeps `--snap` in
release builds).

**Status: GO on Rune. All criteria pass. Ant signed off on 2026-11-29.**

## What the app is

`cargo run --release` opens a 16-track x 256-row grid of fake, seeded pattern data. Each cell is
`C-4 01 40 0C00` (note, instrument, volume, fx), each field in its own colour, one `rich()` text
run per row with a colour span per field. Only the rows that touch the window are built each
frame (about 60 at 1000pt tall). The playhead bar stays centred and the rows glide under it at a
fractional offset, 8.33 rows/s (125 BPM, LPB 4), wrapping at row 256.

Keys: the root element is focusable and owns the keyboard. Every event goes to
`logs/keys-<label>.txt`:

- `PHYS` lines come from `El::on_physical_input` (winit key code, mods, down/up, repeat). It runs
  before Rune's focus navigation and shortcuts.
- `LOGI` lines come from `El::on_key`, the logical layer after it. A `PHYS down` with no `LOGI`
  line after it means the runtime took the key on the way.
- `FOCUS` lines record focus changes. A small focusable "decoy" box sits in the header: if Tab
  moved focus, it would land there and a `FOCUS decoy gained` line would appear.
- Mods are vim-style: `S-` Shift, `C-` Ctrl, `A-` Alt, `D-` Super, `-` none.

`Space` toggles play/stop (it is logged too).

Flags (after `--`): `--label NAME` names the key log; `--bench N` plays for N seconds after a
1 s warm-up, writes `logs/frames.txt` and exits; `--all-rows` builds all 256 rows each frame
(writes `logs/frames-all-rows.txt` under `--bench`); `--pass-keys` lets `on_key` return false,
as a control run that shows the Tab check can fail.

## Run guide (Ant)

From `spikes/rune-grid`. The first build fetches Rune and its patches and takes a few minutes.

```sh
cargo test
cargo build --release
```

### 1. Frame timing (criterion 1)

Leave the window uncovered and don't touch it for 31 s each time.

```sh
./target/release/rune-grid --bench 30                 # writes logs/frames.txt
./target/release/rune-grid --bench 30 --all-rows      # headroom: logs/frames-all-rows.txt
```

If you run on more than one display or refresh rate, rename `logs/frames.txt` after each run.

### 2. Keys on the laptop keyboard (criteria 2–5)

```sh
./target/release/rune-grid --label laptop
```

Click in the window once, then in this order, pausing about a second between steps:

1. **Tab:** press `Tab` 3 times, then `Shift-Tab` 3 times.
2. **Ctrl arrows:** `C-Left`, `C-Right`, `C-Up`, `C-Down`, then `S-C-Left`, `S-C-Right`,
   `S-C-Up`, `S-C-Down`.
3. **Hold and release:** hold `a` for about 2 seconds, release.
4. **Triads:** for each shape below, press and hold the three keys one at a time, then press
   `Down` while all three are held, then release everything. Leave a 2 s gap between shapes.

   | # | Keys held | Tracker meaning (lower row = C-B, upper row = next octave) |
   |---|-----------|----------------------|
   | T1 | `z` `c` `b` | C E G (C major) |
   | T2 | `z` `d` `b` | C D# G (C minor) |
   | T3 | `v` `n` `,` | F A C (F major) |
   | T4 | `x` `v` `n` | D F A (D minor) |
   | T5 | `q` `e` `t` | C E G, upper row |
   | T6 | `q` `3` `t` | C D# G, upper row |
   | T7 | `w` `t` `u` | D G B, upper row |
   | T8 | `z` `x` `c` | three adjacent keys, a common ghosting case |
   | T9 | `s` `d` `g` | three black keys, lower row |

5. Close the window.

### 3. Keys on the external keyboard

Same steps with `--label external`.

### 4. Paste back

Paste `logs/frames.txt`, `logs/frames-all-rows.txt`, `logs/keys-laptop.txt` and
`logs/keys-external.txt` (or commit them). The agent fills the table below from them.

What to look for:

- Criterion 2 passes if each `Tab`/`S-Tab` press has a `PHYS down` and a `LOGI down    Tab`
  line, and no `FAIL` line appears. The app writes `FAIL Tab pressed but no logical Tab reached
  on_key` when a physical Tab press has no logical Tab before the next physical key, and `FAIL
  focus moved to the decoy` when the decoy gains focus.
- Criterion 3 passes if `C-` and `S-C-` arrows show different `mods=`.
- Criterion 4 passes if holding `a` gives one `PHYS down ... repeat=false`, a run of
  `repeat=true` lines, and one `PHYS up`.
- Criterion 5: for each triad, the three `PHYS down` lines should come before `ArrowDown`. A
  missing letter, or a missing `ArrowDown`, means the keyboard dropped a key for that shape.

## Results

Agent runs were done on 2026-11-29 on Ant's desktop (i9-10900K, NVIDIA T1000, niri Wayland
compositor, 59.951 Hz display). Ant ran the keyboard checks the same day on the laptop and the
external keyboard (`logs/keys-laptop.txt`, `logs/keys-external.txt`). The frame-timing figures
are still the agent's runs on Ant's desktop.

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| 1 | Steady 60fps with the playhead moving | **PASS, judged on missed vsyncs (Ant, 2026-11-29).** Frame pacing locks to the 59.95 Hz refresh, with 0–7 missed vsyncs per 30 s run, each a single doubled frame. The literal "p99 ≤ 16.7 ms" line was dropped because one refresh on this display already takes 16.68 ms. See note below | `logs/frames.txt`, `logs/frames-all-rows.txt` (agent run 2) |
| 2 | `Tab`/`S-Tab` arrive as plain key events; focus does not move | **PASS** on both keyboards: 3 `Tab` and 3 `S-Tab` each reach `on_key`, with no `FAIL` or `FOCUS decoy` line | `logs/keys-laptop.txt`, `logs/keys-external.txt`; scripted run `logs/keys-script.txt` |
| 3 | `C-Arrow` and `S-C-Arrow` are distinct | **PASS** on both keyboards: all four arrows arrive as `mods=C-` and as `mods=S-C-`, physical and logical | `logs/keys-laptop.txt`, `logs/keys-external.txt` |
| 4 | Releases arrive, and repeats can be told apart | **PASS** on both keyboards: holding `a` gives one `repeat=false` press, a run of `repeat=true` presses, and one release | `logs/keys-laptop.txt`, `logs/keys-external.txt` |
| 5 | Triads + Down, per keyboard | **PASS**: all 9 shapes arrive in full on both keyboards, with all three keys held when `Down` goes down | `logs/keys-laptop.txt`, `logs/keys-external.txt` |
| 6 | Headless render to PNG | **PASS** | `grid.png` (3200x2000, 1600x1000 pt at 2x), rendered by `--snap grid.png --size 1600x1000 --scene mid` (playhead at row 100.4) with `WAYLAND_DISPLAY` and `DISPLAY` unset |
| 7 | Go / no-go recorded | **GO** | Decision line below |
| 8 | Ant accepts | **Signed off** | Sign-off below |

### Criterion 1 detail (agent runs, 30 s each, after 1 s warm-up)

Two rounds of runs, 15 minutes apart. The code changed between them only in the fx field width
(`C00` to `0C00`). The committed logs are from run 2. Run 2 overwrote run 1's
`logs/frames.txt` and `logs/frames-all-rows.txt`. Run 1's figures below were copied from that
run's console output, so no saved file backs them up.

| Run | Rows built | Clock | Frames | p50 | p95 | p99 | max | >16.7 ms | >33 ms | missed vsync |
|-----|-----------|-------|--------|-----|-----|-----|-----|----------|--------|--------------|
| 1 | visible | presented | 1798 | 16.68 | 16.74 | 16.78 | 33.28 | 394 | 2 | 2 |
| 1 | visible | encoded | 1798 | 16.70 | 17.67 | 18.51 | 36.48 | 885 | 2 | 2 |
| 1 | all 256 | presented | 1800 | 16.68 | 16.76 | 16.79 | 16.87 | 498 | 0 | 0 |
| 1 | all 256 | encoded | 1799 | 16.68 | 17.11 | 17.90 | 35.59 | 819 | 1 | 2 |
| 2 | visible | presented | 1793 | 16.68 | 16.75 | 16.79 | 33.41 | 502 | 7 | 7 |
| 2 | visible | encoded | 1794 | 16.70 | 17.55 | 19.24 | 38.15 | 907 | 8 | 9 |
| 2 | all 256 | presented | 1792 | 16.68 | 16.78 | 16.81 | 33.37 | 544 | 7 | 7 |
| 2 | all 256 | encoded | 1791 | 16.67 | 17.03 | 18.21 | 43.02 | 727 | 6 | 7 |

Per-frame CPU cost in run 2. Visible rows: view + layout p50 4.57 ms, p99 7.74 ms, max 18.15 ms;
encode p50 1.50 ms, p99 2.34 ms. All 256 rows: view + layout p50 5.14 ms, p99 8.43 ms, max
28.41 ms. Typical frames use about a third of the budget. Building all 256 rows costs only a
little more than building the visible ones, which suggests Rune skips off-screen rows cheaply.

**The misses.** Each missed vsync is a single doubled frame (about 33 ms), never a run of them.
In run 2 a few frames' view + layout went over 16.7 ms (8 in the visible run, max 18 ms), which
lines up with the 7 misses. The desktop was not idle (other sessions were running, load average
about 1–2), so some misses may be the machine and not Rune. Ant's run on a quiet desktop is the
one to judge.

**The threshold.** The plan's check is "p99 at or under 16.7 ms". This display refreshes at
59.951 Hz, a 16.68 ms period, so scanout jitter of about ±0.1 ms puts p99 near 16.8 ms even with
no frame dropped (run 1, all rows: max 16.87 ms, 0 misses, p99 still "fails"; figures from run 1's console
output, as its log file was overwritten). Read literally,
the check fails on any display slightly under 60 Hz. The missed-vsync count (intervals over 1.5
refresh periods) is the more useful number. Ant to decide which reading counts and what miss
rate is acceptable. The agent does not propose one after seeing the data.

`presented` intervals are real scanout times and exist only on Wayland with `wp_presentation`.
On X11 that block is empty and `encoded` is the one to read.

### Criteria 2–3 detail (headless scripted run)

`scripts/keys.json` sends Tab, S-Tab, Tab, C-Left, S-C-Left and `a` through Rune's `--script`
(physical and logical events, as a window sends them):

```sh
./target/release/rune-grid --script scripts/keys.json --snap /tmp/k.png --at 1.0 --label script
```

`logs/keys-script.txt`: every Tab and S-Tab has `PHYS down`, `LOGI down    Tab` and `PHYS up`,
and focus never leaves root. With `--pass-keys` (`logs/keys-script-pass.txt`), the first Tab moves
focus to the decoy (`FOCUS decoy gained`), so the check can detect a failure. One side note from
that control run: while the decoy had focus, the root's `on_physical_input` did not hear the
S-Tab press, only its release. Physical input goes to the focused element, so the real editor
must keep its grid focused, as this app does.

This is synthetic input. It shows how Rune routes keys, not what the compositor and keyboard
deliver. Ant's hardware logs (below) confirm criteria 2–3 on real keyboards.

### Criteria 2–5 detail (Ant's hardware runs)

The logs were summarised by a script that tracks which keys are held at each fresh `ArrowDown`
press. Neither log has a `FAIL` or `FOCUS decoy` line. Focus stayed on the grid for the whole
run, and no key is left held at the end of either log. The one unmatched line in the laptop log
is the release of the `Enter` that launched the app from the terminal.

- **Tab (criterion 2):** each physical `Tab` and `S-Tab` press is followed by a logical `Tab`
  with the same mods.
- **Ctrl arrows (criterion 3):** `C-Left/Right/Up/Down` and `S-C-Left/Right/Up/Down` arrive with
  `mods=C-` and `mods=S-C-` at both layers.
- **Hold and release (criterion 4):** both keyboards give the same timing, which is the
  compositor's repeat setting, not the keyboard's:

  | Keyboard | Press | First repeat after | Repeats | Rate | Release after |
  |----------|-------|--------------------|---------|------|---------------|
  | Laptop | 1 (`repeat=false`) | 600 ms | 34 | 24.9/s | 1956 ms |
  | External | 1 (`repeat=false`) | 600 ms | 38 | 24.9/s | 2095 ms |

- **Triads (criterion 5):** all three keys were held at the moment `Down` was pressed, for every
  shape on both keyboards:

  | Triad | Laptop | External |
  |-------|--------|----------|
  | T1 `z c b` | full | full |
  | T2 `z d b` | full | full |
  | T3 `v n ,` | full | full |
  | T4 `x v n` | full | full |
  | T5 `q e t` | full | full |
  | T6 `q 3 t` | full | full |
  | T7 `w t u` | full | full |
  | T8 `z x c` | full | full |
  | T9 `s d g` | full | full |

  `Down` kept auto-repeating while the triad was held (195 repeats on the laptop, 175 on the
  external), so holding a chord doesn't stop other keys repeating.

**For piano mode:** held note keys auto-repeat too. Some letters in the triads logged
`repeat=true` presses: `b` 39 times on the laptop. The editor has to ignore `repeat=true` for
note-on and trigger note-off only on the release. Rune gives both of those directly.

## Other findings

- **Build.** Building outside Rune's workspace works with Rune's 8 `[patch.crates-io]` entries
  copied over at the same rev. Cargo printed no "patch not used" warnings. It needs Rust 1.99.1,
  newer than the local default toolchain (1.94.1). The `tooling` feature is required for `--snap`
  in release builds. Without it, Rune parses no flags.
- **Continuous redraw.** `Tx::wake_after(Duration::ZERO)` from `poll` keeps a frame per vsync,
  and `Tx::instant()` stops position changes from springing.
- **Text.** The default mono slot (`ui-monospace` → fontconfig `monospace`) renders cleanly.
  At 10 pt, 16 tracks fit in 1600 pt. The playhead bar makes the dim `...` placeholders hard to
  read on that row. That is a palette issue, not a Rune one.
- **Not tried:** Rune ships `rune::el::grid` ("a terminal's screen as one element"), which
  shapes each row once and keeps the layout while the row is unchanged. The plan said to draw with
  `text()` runs, so this spike doesn't use it. It is the obvious thing for the real editor to try
  if per-row `rich()` ever costs too much.

## Decision

Go / no-go: **GO on Rune** (2026-11-29, Ant). Reasons:
- The grid holds the display's refresh rate with only occasional single missed frames, and
  typical frames use about a third of the budget.
- On both keyboards, every key the editor needs arrives as a plain event: `Tab` and `S-Tab`
  without moving focus, distinct `C-` and `S-C-` arrows, auto-repeat flagged, releases
  delivered, and all nine triads in full.
- Headless PNG rendering works for screenshot tests.

Criterion 1 is judged on missed vsyncs, not the literal p99 line.

Carry into the GUI work:
- The grid element must keep keyboard focus, because physical keys go to the focused element.
- Piano mode ignores `repeat=true` presses.
- `rune::el::grid` is worth trying if per-row `rich()` text gets expensive.

Sign-off: Ant, 2026-11-29.
