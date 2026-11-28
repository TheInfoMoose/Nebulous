## Problem Description
In crates/backend_core/tests/git_safety.rs:212-215, fetch_repo_with_auth_does_not_double_retry_auth_failure asserts observed <= 1 rather than observed == 1, so it would pass vacuously if the mock HTTP listener were never contacted (observed == 0). Tighten the assertion to assert_eq!(observed, 1).

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
