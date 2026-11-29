---
id: 2
type: spike
title: "Does the editing grammar feel right in use?"
parent: initiative-amy-tracker
covers: []
after: []
assignee: ""
refined: true
hitl: true
risk: medium
---

# Does the editing grammar feel right in use?

## Description

The editor's value is its vi-style grammar on a tracker grid. The decisions so far are on paper. This spike tests whether they feel right in real use, with no sound and no GUI dependency. Everything that builds on the vi engine waits on it.

Only the front end is throwaway. The vi engine is built as the real crate: a pure state machine taking state and a key and returning new state, with real tests. The GUI (Rune or the fallback) plugs into the same crate later.

Risk is medium: a grammar that looks right on paper but is slow in practice would be expensive to change once a GUI and tests are built on it.

## Approach

1. Create the vi-engine crate with no UI or audio dependencies. Start with a test that a full-cell insert repeats with `.`.
2. Put a throwaway terminal front end on it (ratatui). Showing fields in colour is nice to have, not required.
3. Implement the grammar in `editing-grammar-decisions.md`:
   - all motions from the brief and the decisions doc, with counts;
   - insert mode: full-cell typing, overtype with auto-advance, right-align on leaving a field, `Enter`/`Tab`/`S-Tab` flow, wrap on the last track, filling the last field moves to the next cell, arrow / ctrl / shift-ctrl movement, `.` to clear and advance, space to skip;
   - `x`, `dw`/`dW`, `dd`/`DD`, `D` as a row-wide operator, `yy`/`YY`, `p`/`P` with register shapes;
   - `.` repeat with an insert session as one change; `q` macros;
   - edit step and `:set step=`, `:set oct=`.
4. Out of scope: visual mode, `:s`, named registers, saving files, sound.
5. Ant enters the first tune's drum and bass pattern (GM drums plus Juno bass) in this front end and in Renoise, and times both.
6. Ant signs off on which commands to keep, change or drop.

## Acceptance Criteria

1. **Every in-scope command in the decisions doc behaves as written there**
   Verify: the vi-engine crate's test suite, one or more tests per command, all passing.
2. **A whole insert session repeats as one change with `.`**
   Verify: a test that types a full cell, moves with `4j`, presses `.`, and checks the cell was repeated.
3. **Ant has entered the first tune's drum and bass pattern in both this front end and Renoise, timed**
   Verify: both times recorded in this file's Notes.
4. **The commands that felt slow or surprising are listed, each with a keep / change / drop decision**
   Verify: list in this file's Notes; changes copied into `editing-grammar-decisions.md`.
5. **Ant accepts the results**
   Verify: Ant's sign-off recorded in Notes.

## References

- parent — _bmad-output/initiative-amy-tracker/initiative-amy-tracker.md
- brief — docs/brief.md, Vi style editing
- decisions — _bmad-output/initiative-amy-tracker/editing-grammar-decisions.md

## Notes

- Decision: 2026-11-29, Ant: in insert mode `.` clears the character and advances; space skips it unchanged.
- Decision: 2026-11-29, Ant: Ant writes a basic drum and bass pattern in Renoise first and times that as the baseline.
