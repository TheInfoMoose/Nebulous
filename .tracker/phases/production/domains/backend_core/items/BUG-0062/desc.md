## Problem Description
crates/backend_core/src/mcp/mod.rs:2015-2074 & crates/backend_core/src/ingestion/mod.rs:634-638 — write_component_manifest writes nebulous.component.toml before updating project.toml without rolling back nebulous.component.toml if write_project fails. In MCP tool_record_rolling_update, if write_project fails after write_component_file_only succeeds, the tracking item or desc.md edit is rolled back while nebulous.component.toml retains the updated dependency version and rolling_updates entry with a dangling tracked_item_id; read_component_manifest then prefers nebulous.component.toml over project.toml. Also, mcp/mod.rs:2070 wraps combined manifest+rollback failures in TrackerError::ValidationError instead of preserving a persistence/IO error variant.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
