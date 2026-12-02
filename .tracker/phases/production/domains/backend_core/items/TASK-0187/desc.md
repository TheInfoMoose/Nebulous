## Problem Description
Imported from roadmap step `STEP 55D`: Add HEAD CAS protection and surface doc-rollback errors in git_commit_documented (BUG-0041)
- Step ID: `STEP 55D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/tests/git_safety.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
