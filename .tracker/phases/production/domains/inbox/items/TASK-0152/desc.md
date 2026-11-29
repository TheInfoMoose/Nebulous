## Problem Description
Imported from roadmap step `STEP 49D`: Lock multi-write component RMW paths under with_write_lock in MCP (upsert_component_manifest, record_rolling_update, record_verification_run, rollback_to_pinned_release) and CLI (ComponentCommand::Pin) (BUG-0034, BUG-0021 / AUD-18)
- Step ID: `STEP 49D`
- Command: `/boost`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/nebulous_cli/src/commands/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
