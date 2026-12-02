## Problem Description
Imported from roadmap step `STEP 55C`: Share storage::atomic::is_temp_atomic_path between git_sync and workflow::assist::infer_scope_from_git_dirty_files (BUG-0047)
- Step ID: `STEP 55C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/storage/atomic.rs`
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/src/workflow/assist.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
