## Problem Description
Imported from roadmap step `STEP 52C`: Neutralize backend_core source strings and default_rolling_dep_kind ("cargo"), keeping all Suite-3 MCP tool names/schemas non-breaking (TASK-0109 part 1 / AUD-11)
- Step ID: `STEP 52C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/src/models/component.rs`
  - `crates/backend_core/src/watcher/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
