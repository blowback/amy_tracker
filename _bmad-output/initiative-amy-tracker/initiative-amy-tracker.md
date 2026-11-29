---
type: initiative
title: AMY tracker
parent: none
---

## Notes

- Decision: 2026-11-29, Ant: the GUI is built on Rune (go from spike 1, tickets/spike-rune-pattern-grid.md). GUI tickets carry these findings from it:
  - The pattern grid element must keep keyboard focus. Rune sends physical key events only to the focused element.
  - Piano mode ignores `repeat=true` presses for note-on and sends note-off on release. Held note keys auto-repeat like any other key.
  - If drawing each row as a text run gets expensive, try Rune's `rune::el::grid` element, which keeps a row's layout while the row is unchanged.
