## Problem Description
Imported from roadmap step `STEP 56B`: Tighten storage::atomic::is_temp_atomic_path to require leading . and non-empty <name> and reuse it in watcher::mod (BUG-0063)
- Step ID: `STEP 56B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/backend_core/src/storage/atomic.rs`
  - `crates/backend_core/src/watcher/mod.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
