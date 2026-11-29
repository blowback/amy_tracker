---
id: 1
type: spike
title: "Is Rune up to drawing and driving the pattern grid?"
parent: initiative-amy-tracker
covers: []
after: []
assignee: ""
refined: true
hitl: true
risk: medium
---

# Is Rune up to drawing and driving the pattern grid?

## Description

The brief asks for Rune as the GUI. It is early, and a tracker is a demanding case: lots of monospaced text redrawn at 60fps during playback, plus key handling that many toolkits get in the way of. This spike finds out whether Rune can do it before anything is built on top of it. Everything GUI-side waits on the answer. The grammar spike (ticket 2) does not, since it uses a terminal front end.

Risk is medium: a wrong "yes" means rewriting the view layer later. That cost stays limited because the song model, vi engine and player do not depend on the GUI.

## Approach

1. Build a throwaway Rune app on Ant's Linux machine. No audio, no real song data.
2. Draw a grid of 16 tracks x 256 rows in a monospaced font, with each field (note, instrument, volume, fx) in its own colour.
3. Scroll it under a fake playhead moving at a realistic speed, e.g. 125 BPM, LPB 4, with the playhead row centred.
4. Wire up the keys the editor needs and log what arrives, including holding three keys plus the down arrow.
5. Try the headless render to PNG.
6. Timebox: 3 days. If Rune fails a check, record which one and how, and stop. Fallback order: gpui next (run this same checklist on it), then egui only if gpui cannot be built and used outside Zed.
7. Ant signs off go / no-go.

## Acceptance Criteria

1. **The grid scrolls at a steady 60fps with the playhead moving**
   Verify: frame timings over a 30-second run, recorded in this file's Notes.
2. **The app receives `Tab` and `S-Tab` as plain key events; Rune does not use them to move focus**
   Verify: key log recorded in Notes.
3. **`Ctrl-Arrow` and `Shift-Ctrl-Arrow` arrive as distinct key events**
   Verify: key log recorded in Notes.
4. **Key-release events arrive, and auto-repeat presses can be told apart from real presses (needed for piano-mode note-off)**
   Verify: key log of holding a key down and releasing it, recorded in Notes.
5. **Holding three piano keys and pressing the down arrow is logged on Ant's keyboards (laptop and external), recording which key combinations arrive in full**
   Verify: key log per keyboard recorded in Notes, listing triad shapes that work and any that drop a key.
6. **A headless render of the grid to PNG works**
   Verify: a PNG committed beside the spike code.
7. **The go / no-go on Rune, with reasons, is recorded where GUI tickets can find it**
   Verify: decision line in this file's Notes, mirrored in `editing-grammar-decisions.md` if it changes the plan.
8. **Ant accepts the decision**
   Verify: Ant's sign-off recorded in Notes.

## References

- parent — _bmad-output/initiative-amy-tracker/initiative-amy-tracker.md
- brief — docs/brief.md, NFRs
- decisions — _bmad-output/initiative-amy-tracker/editing-grammar-decisions.md

## Notes

- Decision: 2026-11-29, Ant: fallback order is Rune, then gpui, then egui. gpui is preferred over egui for its text rendering and keymap system; its risk is crate packaging outside Zed.
- Open question: if gpui is tried, does it support a headless render to PNG? Answered 2026-11-29: not needed, since Rune is a go.
- Decision: 2026-11-29, Ant: added the key-rollover check (criterion 5); Ant wants to try triads on the computer keyboard.
- Assumption: the editor will mostly draw its own grid rather than use stock widgets, so text rendering and key handling matter more than Rune's widget set.
- Decision: 2026-11-29, Ant: GO on Rune, signed off by Ant. Reasons: the grid holds the display's refresh rate with only occasional single missed frames; every key the editor needs arrives as a plain event on both keyboards; headless PNG rendering works.
- Decision: 2026-11-29, Ant: criterion 1 is judged on missed vsyncs (0–7 per 30 s run, each a single doubled frame), not on p99 ≤ 16.7 ms, which one refresh on a 59.95 Hz display (16.68 ms) cannot meet.
- Result: criteria 1–8 met. Frame timings, both keyboards' key logs, the triad table and grid.png are in spikes/rune-grid/ (RESULTS.md, logs/). Rune is pinned at rev 79a187d.
- Result: on both keyboards, Tab and S-Tab reach the app without moving focus, C- and S-C- arrows are distinct, auto-repeat is flagged (first repeat at 600 ms, 25/s) and releases arrive, and all nine triads arrive in full with Down.
