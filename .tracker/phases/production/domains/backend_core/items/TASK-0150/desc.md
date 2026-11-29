## Problem Description
Imported from roadmap step `STEP 49B`: Handle EOF before header terminator and truncated message bodies in read_next_jsonrpc_message so serve_io emits -32600 instead of crashing (BUG-0021 / AUD-18)
- Step ID: `STEP 49B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
