## Problem Description
Imported from roadmap step `STEP 50C`: Fix CLI correctness and error-swallowing bugs in handle_sync, handle_start, handle_move, handle_sync_index, handle_init, and ComponentCommand::Rollback (BUG-0027 / AUD-24)
- Step ID: `STEP 50C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/nebulous_cli/src/commands/mod.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
