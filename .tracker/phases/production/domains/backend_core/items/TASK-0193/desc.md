## Problem Description
Imported from roadmap step `STEP 56D`: Report actual HEAD advancement from git_commit_documented and fix close_item_and_commit rollback on concurrent external HEAD move (BUG-0061)
- Step ID: `STEP 56D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/src/workflow/lifecycle.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
