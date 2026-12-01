## Problem Description
Imported from roadmap step `STEP 52B`: Validate explicit item_id in MCP rollback_to_pinned_release dry_run: true path (BUG-0056)
- Step ID: `STEP 52B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
