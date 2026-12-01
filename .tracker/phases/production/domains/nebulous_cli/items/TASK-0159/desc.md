## Problem Description
Imported from roadmap step `STEP 50F`: Fix TUI performance, dynamic phases, error surfacing, panic-hook restoration, dynamic hash-ID column width, and CloseModal Unicode display-width truncation (BUG-0028 / AUD-25, BUG-0029 / AUD-26)
- Step ID: `STEP 50F`
- Command: `/boost`
- Roadmap order: 6
- Target files:
  - `crates/nebulous_cli/src/tui/state.rs`
  - `crates/nebulous_cli/src/tui/render.rs`
  - `crates/nebulous_cli/src/tui/mod.rs`
  - `crates/nebulous_cli/Cargo.toml`
  - `Cargo.lock`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
