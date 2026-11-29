## Problem Description
Phase 31 review (Finding 2): In crates/backend_core/src/mcp/mod.rs:1900-1964 (tool_record_rolling_update), when dependency_name is new and create_tracking_item is true, storage.write_component_manifest(&manifest) writes the new dependency to nebulous.component.toml and .tracker/project.toml before storage.create_item(...) runs. If create_item fails (e.g. invalid phase_id or scope_id), the manifest remains mutated even though the tool returned an error and no rolling update entry was recorded.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
