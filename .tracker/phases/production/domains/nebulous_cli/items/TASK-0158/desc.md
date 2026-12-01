## Problem Description
Imported from roadmap step `STEP 50E`: Fix TUI CreateModal input UX: wrap multiline descriptions (BUG-0005), render fixed-position highlighted severity pills (BUG-0006), and support Shift+Enter/Alt+Enter/Ctrl+J line breaks in Description (BUG-0007)
- Step ID: `STEP 50E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/nebulous_cli/src/tui/state.rs`
  - `crates/nebulous_cli/src/tui/render.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
