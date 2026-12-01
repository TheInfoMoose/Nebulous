## Problem Description
Phase 32 review (STEP 50C): crates/nebulous_cli/src/commands/mod.rs:2811-2842 runs storage.rollback_component_to_pinned before validating/recording regression on explicit --item, leaving nebulous.component.toml mutated on disk when --item is missing (default restore path). Test cli_rollback_explicit_item_propagates_error passed --no-restore. Sibling McpServer::tool_rollback_to_pinned_release (crates/backend_core/src/mcp/mod.rs:2284-2290) still swallows record_regression errors with if let Ok(...) even when item_id is explicit.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
