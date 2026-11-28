## Problem Description
In crates/backend_core/src/git_sync/mod.rs:1532-1534, rollback_merge_checkout runs repo.checkout_tree(local_tree, force) with no pathspec. When safe checkout succeeded while preserving unrelated unstaged edits to tracked files and a subsequent post-checkout step (reconcile_indexes, private staging, or commit) fails, rollback overwrites all tracked files back to local_tree and destroys those local edits. Scope rollback checkout to paths changed between local_tree and merged_tree (plus reconciled derived index paths) and add a regression test.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
