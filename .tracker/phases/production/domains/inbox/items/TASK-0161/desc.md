## Problem Description
Imported from roadmap step `STEP 51B`: Validate explicit --item/item_id before mutating nebulous.component.toml in CLI ComponentCommand::Rollback and propagate explicit item_id errors in MCP tool_rollback_to_pinned_release (BUG-0051)
- Step ID: `STEP 51B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/nebulous_cli/src/commands/mod.rs`
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
