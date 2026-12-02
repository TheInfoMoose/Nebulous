## Problem Description
crates/backend_core/src/storage/atomic.rs:184-197 & crates/backend_core/src/workflow/assist.rs:916 — create_unique_temp_file always emits .<file_name>.tmp.<pid>.<seq> (leading dot + non-empty file_name), but is_temp_atomic_path does not check basename.starts_with('.') or prefix.len() > '.tmp'.len() + 1. Non-hidden workspace files like src/report.tmp.2026.01 or .tmp.1.2 are silently ignored by both infer_scope_from_git_dirty_files and git_sync staging. (Sibling: watcher/mod.rs:371-376 still uses name.contains('.tmp.').)

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
