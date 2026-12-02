## Problem Description
Imported from roadmap step `STEP 55F`: Make MCP tool_record_rolling_update write component manifest once and roll back created/edited tracking items on manifest write failure (BUG-0054)
- Step ID: `STEP 55F`
- Command: `/goal`
- Roadmap order: 6
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
