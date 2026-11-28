## Problem Description
In crates/backend_core/src/workflow/assist.rs:915, infer_scope_from_git_status skips any modified path matching norm.contains('.tmp.'), a sibling of the bug fixed in git_sync/mod.rs:610-622. Legitimate workspace files like src/foo.tmp.rs are ignored during scope inference. Share the atomic temp filename matcher and add a regression test.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
