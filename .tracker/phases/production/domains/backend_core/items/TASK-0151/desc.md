## Problem Description
Imported from roadmap step `STEP 49C`: Enforce deny_unknown_fields (preserving orrery), strict enum validation, resolve_phase_alias, and active-phase item_id_from_orrery_step disambiguation across all 24 MCP tools (BUG-0021 / AUD-18, BUG-0045)
- Step ID: `STEP 49C`
- Command: `/boost`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`
  - `crates/backend_core/tests/mcp_orrery_context.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
