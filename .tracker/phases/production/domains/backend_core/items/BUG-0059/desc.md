## Problem Description
In crates/backend_core/src/mcp/mod.rs:2492-2507 (tool_git_commit_documented), the dry_run: true branch only checks non-empty summary and explicit item_id existence, bypassing the read-only prepare_documented_commit checks in crates/backend_core/src/git_sync/mod.rs:1915-2029 (tracker_only/paths contradictions, unsafe or missing paths, and [git.commit_policy] rules). Dry-run previews therefore report isError: false for calls that dry_run: false rejects.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
