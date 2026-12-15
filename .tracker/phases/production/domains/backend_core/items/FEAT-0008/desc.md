## Problem Description
Add JSON-RPC MCP tools in crates/backend_core/src/mcp/mod.rs mirroring neb stage and neb move so MCP-connected agents can inspect stages, advance pre_production -> production -> post_production, and move carryover items across stages.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
