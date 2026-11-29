# Modern soundtrack for AMY with vi-like editing interface

Idea: Build a modern GUI tracker program to write demo songs for the
AMY synthesizer library (https://github.com/shorepine/amy).

AMY runs on MCUs in real hardware, but can also be run on a CPU (it's 
a .c file and a .h file).

The editor will be a modern UI in the style of Renoise, SynTracker (https://syn-tracker.online/),
Furnace, MilkyTracker, TRX-12 etc.

The editor will be modal like vim, to switch between insert and normal
etc modes. One mode should allow the keyboard keys to be used as a piano.
ESC returns to normal mode from all modes.

The editor should accept note and CC input from MIDI devices.

The editor is a traditional BPM/LPB pattern based tracker.

The editor should have the facility to arrange patterns into a song, 
with repeats etc a la Renoise.

The editor should have the facility to load/save/view/edit samples 
for use in the AMY module. 

The editor should support all effects from Furnace / XM where those 
effects are appropriate for AMY. 

The purpose of the editor is to build demo tunes that are later playable 
on actual hardware (targets like Rpi2350B, ESP32) so we shouldn't get too 
carried away using the local machine's horsepower or storage, and at least
warn when we're straying into non-portable territory.

# Vi style editing 

There are multiple vertical tracks, that contain notes, one per line.

The `{` key or the `S-TAB` key moves to the previous track.
THe `}` key or the `TAB` key moves to the next track.
`0` and `^` move to the first track, `$` moves to the last track.

Each "note" comprises several fields, grouped together but differentiated 
by colour:

  - note value and octave. You can type e.g. "c#1" or "c1"
  - note instrument, you can type e.g. "1" or "01".
  - note volume. You can type e.g. "7f"
  - FX type and level.

Within a note, `h` and `l` move by character. `w`, `b`, `e` and `ge` move
by field, in the familiar way. 

`j` and `k` move by line. `zz`, `zt`, `zb` have their usual effects.

Visual mode selections work as expected.

`dd`, `yy`, `p` work as expected.

Repeat counts, motions, registers text operations etc all work as in vim.

A subset of ex commands work, at a minimum `:s` for search and replace,
also `:w`, `:q` etc.

# Visuals 

Tech noir, beautiful typography. Dense, minimal, lots of info on screen. Judicious use of colour.

# NFRs

Implemented in Rust. 
Uses RUNE for GUI (I *know* it's very early but I want to try it. If possible make the whole thing modular so we can later swap out to gpui/iced/egui/floem if we have to).
Uses cpal for audio.
Possibly also fundsp, symphonic/hound, xmrs, rtrb/ringbuffer.
