## Problem Description
Imported from roadmap step `STEP 56E`: Roll back nebulous.component.toml when write_project fails in write_component_manifest, and preserve a persistence error variant on MCP rolling-update rollback failure (BUG-0062)
- Step ID: `STEP 56E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/backend_core/src/ingestion/mod.rs`
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
