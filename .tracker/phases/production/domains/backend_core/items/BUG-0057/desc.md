## Problem Description
In crates/backend_core/src/mcp/mod.rs:2492-2504 (tool_git_commit_documented), the dry_run: true (default) branch returns a successful preview without validating an explicit item_id, whereas dry_run: false rejects nonexistent item IDs. Sibling of BUG-0056.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
