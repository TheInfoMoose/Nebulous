## Problem Description
In crates/backend_core/src/mcp/mod.rs:152-194 (McpServer::discover / resolve_active_storage), when an explicit --root directory (such as ${user_config.root} from mcpb/manifest.json) has no .tracker/ workspace, discover(Some(explicit)) sets storage = None and discards the explicit path. On the first tool call, resolve_active_storage() silently falls back to the global registry active_project or CWD, risking reads/writes against a different repository instead of returning TrackerRootNotFound.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
