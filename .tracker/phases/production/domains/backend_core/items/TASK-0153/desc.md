## Problem Description
Imported from roadmap step `STEP 49E`: Return workspace-relative paths from create_item/upsert_component_manifest, align git_fetch dry_run default to true, and isolate switch_project to session by default (BUG-0021 / AUD-18)
- Step ID: `STEP 49E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
