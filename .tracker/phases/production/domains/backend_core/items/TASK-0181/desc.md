## Problem Description
Imported from roadmap step `STEP 54C`: Preserve explicit --root in McpServer::discover so resolve_active_storage never falls back to global active_project or CWD (BUG-0060)
- Step ID: `STEP 54C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
