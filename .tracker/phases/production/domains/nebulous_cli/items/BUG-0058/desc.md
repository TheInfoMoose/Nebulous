## Problem Description
In crates/nebulous_cli/src/tui/render.rs:665-678 (render_footer_bar), when app.status_message is Some(..), the footer appends an unadapted 80-column shortcut suffix after ' STATUS: {msg}', clipping [q] Quit and trailing hints at 64..120 cols. Sibling of BUG-0055.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
