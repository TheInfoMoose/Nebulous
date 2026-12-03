## Problem Description
Imported from roadmap step `STEP 58A`: Fix Windows CI core.autocrlf failure in pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch and add core.autocrlf = "true" regression test
- Step ID: `STEP 58A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/src/git_sync/mod.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
