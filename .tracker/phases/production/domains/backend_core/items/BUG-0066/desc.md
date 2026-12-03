## Problem Description
crates/backend_core/src/git_sync/mod.rs:1497-1504 — Pre-existing sibling of BUG-0064: pull_and_merge normal-merge path still commits directly with repo.commit(Some("HEAD"), ...) instead of repo.commit(None, ...) + advance_head_cas. If HEAD concurrently switches to a sibling branch pointing at the same local_commit between repo.head() (line 1408) and line 1497, libgit2 silently advances the switched-to branch instead of rejecting the concurrent HEAD change.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
