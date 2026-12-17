## Problem Description
Imported from roadmap step `STEP 60C`: Expose list_stages, set_active_stage, and move_item_stage MCP tools in McpServer (24 -> 27 tools; advances FEAT-0008)
- Step ID: `STEP 60C`
- Command: `/boost`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
