## Problem Description
Imported from roadmap step `STEP 55A`: Synchronize NEBULOUS_CONFIG_DIR test access in credential_hygiene.rs (BUG-0040) and tighten fetch_repo_with_auth_does_not_double_retry_auth_failure to observed == 1 (BUG-0046)
- Step ID: `STEP 55A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/tests/credential_hygiene.rs`
  - `crates/backend_core/tests/git_safety.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
