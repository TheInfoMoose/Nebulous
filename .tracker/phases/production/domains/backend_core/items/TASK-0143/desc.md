## Problem Description
Imported from roadmap step `STEP 48A`: Roll back working tree checkout in pull_repo_with_auth when post-merge reconcile_indexes, private staging, or commit fails (BUG-0039)
- Step ID: `STEP 48A`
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
