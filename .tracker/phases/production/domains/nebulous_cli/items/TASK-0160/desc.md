## Problem Description
Imported from roadmap step `STEP 51A`: Fix TUI PanicHookGuard::drop unwind abort (BUG-0050), stage/timer bar tight fallback (BUG-0052), MoveModal dynamic stage key hint (BUG-0053), and footer [r] Reload legend (TASK-0114 TUI slice)
- Step ID: `STEP 51A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/nebulous_cli/src/tui/mod.rs`
  - `crates/nebulous_cli/src/tui/render.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
