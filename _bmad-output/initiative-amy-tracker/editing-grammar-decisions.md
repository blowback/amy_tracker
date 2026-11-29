---
type: decisions
title: Editing grammar and player decisions
initiative: initiative-amy-tracker
source: party-mode session, 2026-11-28
---

# Editing grammar and player decisions

Decisions agreed on 2026-11-28, on top of `docs/brief.md`. Where this doc and the brief disagree, this doc wins.

## Target

- First target: Ant's own ESP32-S3 board running AMY.
- First instrument setup: 1 Juno patch, 1 DX7 patch, GM drums (AMY built-in PCM).
- Sample loading/editing is out of v1, since v1 needs no user samples.
- Portability warnings are numbers checked against a per-target profile (e.g. `targets/esp32s3.toml`): peak voices, oscillators per voice by type, events per second, sample bytes, fx columns per track. The profile is filled in from measurements on Ant's board, not from datasheets.

## Player

- The tracker exports a song file. A custom player loop plays it. AMY's built-in sequencer is not used.
- The player is written in C, next to AMY. The desktop app builds the same C player into the editor (via the `cc` crate and FFI) for preview, so preview and hardware run identical code.
- A Rust `no_std` port stays possible later. To keep it cheap:
  - the player API stays small (roughly: load a song buffer, tick, seek to order/row);
  - the song format is defined in one schema, and both the C header and the Rust structs are generated from it. Neither is edited by hand.
- The player calls `amy_add_event` directly. It does not format wire-message strings.
- Pitch effects (arpeggio, portamento, vibrato) are expanded into ticks by the player, not done with AMY LFOs.
- Each track owns its voice. The player does not let AMY's voice allocator choose voices, so per-track pitch effects can find their note.
- With several fx columns per track, the player adds up all pitch offsets for a voice each tick and sends one frequency event per voice per tick.

## Effects (v1 list)

`0xy` arpeggio, `1xx`/`2xx` porta up/down, `3xx` tone porta, `4xy` vibrato, `Axy` volume slide, `Bxx` position jump, `Dxx` pattern break, `Fxx` speed/tempo, `ECx` note cut, `EDx` note delay, retrigger. Everything else goes on a list with a reason for each.

Several fx columns per track are allowed. The target profile caps the number (4 suggested).

## Cell and field values

- A cell is: note+octave, instrument, volume, one or more fx columns.
- A fully blank field (`..`) means "use the default". For example, a blank volume on a note row uses the instrument's default volume (e.g. `7f`). On a row with no note, a blank means nothing happens. So each instrument has a default volume.
- A half-blank field such as `.f` means `0f`. It is redrawn as `0f` when the cursor leaves it. Fully blank fields stay blank on screen.
- `e#` and `b#` drop the `#` (they become `E` and `B`). A setting to treat them as enharmonics (`F`, next-octave `C`) can come later.
- Display uses tracker notation (`C-1`, `C#1`). Typing uses `c1`, `c#1`.

## Note off

- `X` (or `x`) typed in the note field in insert mode enters a note off. It is shown as `OFF`.
- A note off releases the note: the player sends a note-off and the envelope runs its release stage. An immediate cut uses the `ECx` effect, so no second off symbol is needed.
- After `X` the cursor jumps straight to the first fx column, skipping instrument and volume (they mean nothing on a note off). A note-off row can still carry effects.
- In normal mode, `rX` on the note field works as well.
- Piano mode needs no note-off key: releasing a key is the note off. (Decision: 2026-11-29, Ant.)
- Piano mode and MIDI input both record into the pattern, in step mode and in real-time mode. (Decision: 2026-11-29, Ant.)
- Tracks are monophonic: one note per row, no note columns. A chord is spread across several tracks. (Decision: 2026-11-29, Ant.)
- Step recording: holding one or more keys writes the notes at the cursor row, one per track. While the keys are held you can move the cursor down; releasing a key writes `OFF` in that note's track at the cursor row. If the cursor has not moved, the `OFF` goes on the next row. (Decision: 2026-11-29, Ant.)
- A chord fills the cursor's track and the tracks to its right, in the order the keys went down, overwriting that row. (Decision: 2026-11-29, Ant.)
- While piano keys are held, the down arrow moves one row and `Enter` moves by the edit step. After the last key is released, the cursor moves down by the edit step from the last `OFF`. (Decision: 2026-11-29, Ant.)
- Real-time recording uses the same rule: an `OFF` that would land on its note's own row goes on the next row. (Decision: 2026-11-29, Ant.)
- If a held note runs into another note already on its track, highlight it while the key is held (proposed by Sally; not yet confirmed).
- Laptop keyboards drop keys when several are held; accepted. Chords are mainly for MIDI input, or built one note at a time. (Decision: 2026-11-29, Ant.)

## GUI framework

- Rune first. If the Rune spike fails, try gpui next (better text rendering and a keymap system suited to modal editing; the risk is packaging outside Zed). egui only if gpui cannot be built and used standalone. (Decision: 2026-11-29, Ant.)

## Normal mode

- A row is a "line". `j`/`k` move by row, `h`/`l` by character, `w`/`b`/`e`/`ge` by field, `W`/`B`/`E` by cell.
- `{`/`S-Tab` previous track, `}`/`Tab` next track. `0`/`^` first track, `$` last track.
- `dw` deletes (clears) a field. `dW` clears a cell.
- Deletes inside a row clear; nothing shifts sideways. `x` on the `7` of `7f` gives `.f` (which then means `0f`).
- `dd` deletes the row in the current track only and pulls up that track's rows below.
- `D` no longer means `d$`. `D` is the row-wide version of `d`: `DD` deletes the row in every track and pulls everything up; `Dj` does two full rows. `Y`/`YY` work the same way for yanking.
- `C` stays as in vim or unbound for now. Revisit if a row-wide change turns out useful.
- Registers remember their shape (track strip or full row), the way vim registers remember charwise/linewise/blockwise. `p`/`P` paste according to the shape.
- `.` repeats the last change. A whole insert session counts as one change, so typing a cell once and then `4j.` repeats it. `q` macros work as in vim.

## Insert mode

- You can type a whole cell in one go, e.g. `C#1017f0200`, `c1017f` or `c11`. Typing is positional: the cursor's field decides how a key is read, so `b` in the volume field is a hex digit, not a note.
- Overtype with auto-advance. A field left half-typed is right-aligned when you leave it (Esc, moving the cursor, Enter, Tab). So `c11` then leaving gives note `C-1`, instrument `01`.
- `.` clears the character under the cursor and advances. Space skips over it, leaving it unchanged. (Decision: 2026-11-29, Ant.)
- After `c1017f` the cursor sits on the first character of the first fx column. From there:
  - type one or more fx characters;
  - `Enter` moves down by the edit step, to the start of the cell;
  - `Tab`/`S-Tab` move to the start of the cell in the next/previous track (same keys as normal mode). `Tab` on the last track wraps to the first.
- Filling the last field of a cell moves the cursor to the next cell. With several fx columns, filling one fx column moves to the next fx column.
- Arrow keys move by character, `Ctrl-Arrow` by field, `Shift-Ctrl-Arrow` by cell.

## Piano mode

- A separate mode where the keyboard plays notes. Note entry is not piano-only; insert mode accepts typed notes.
- Needs key-release events with auto-repeat filtered out, for clean note-offs.

## Settings

- Tempo, LPB, pattern length, edit step, base octave and similar have real GUI controls.
- Each is also a vim-style variable: `:set step=4`, `:set oct=3`, `:set step?`. Defaults can come from an rc file, like a `.vimrc`.
- Edit step is stored in the project. `:set` changes it for the session. `q` macros are the quick alternative to changing the edit step.

## Deferred

- Visual mode: deferred until the grammar spike's editor exists to try things in. (Decision: 2026-11-29, Ant.)
- Piano key strip (on-screen keys labelled with their computer keys, held keys lit): v2 list, a standard feature. It does not fix the feel problem; that is what MIDI input is for.
- `:s` semantics. Proposal: run ex commands over a fixed text form of each row, parse the result back and reject invalid rows.
- Named registers, file save/load in the grammar spike.
