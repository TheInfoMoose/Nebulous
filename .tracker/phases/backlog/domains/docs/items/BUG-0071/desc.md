## Problem Description
Phase 44 review Finding 2: README.md:273 and docs/USAGE.md:533 state that Tab/Shift+Tab, h/l, or Left/Right arrows cycle pane focus or modal fields. In crates/nebulous_cli/src/tui/state.rs:988-1209, only Tab/Shift+Tab (and Up/Down) cycle modal fields; Left/Right cycle selector values (Severity/Stage/Scope/Mode) and h/l type text into modal inputs (or set High/Low severity). Separate pane focus cycling from modal field/value navigation in both docs.

## Reproduction Steps
1. Inspect `docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `docs`
