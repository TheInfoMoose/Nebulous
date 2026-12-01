## Problem Description
Imported from roadmap step `STEP 52A`: Fix TUI default footer width regression (BUG-0055) so [q] Quit, [/] Filter, [r] Reload, and [t] Task fit cleanly at 120 cols and [q] Quit remains unclipped down to 64 cols
- Step ID: `STEP 52A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/nebulous_cli/src/tui/render.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
