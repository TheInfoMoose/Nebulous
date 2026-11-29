## Problem Description
Imported from roadmap step `STEP 49A`: Scope rollback_merge_checkout to merge-touched and reconciled derived paths so unrelated unstaged tracked-file edits are preserved (BUG-0044)
- Step ID: `STEP 49A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/tests/git_safety.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
