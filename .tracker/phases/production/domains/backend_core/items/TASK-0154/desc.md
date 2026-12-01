## Problem Description
Imported from roadmap step `STEP 50A`: Remove CWD Path::exists() probe in mcp_auth_request/select_credential_account (BUG-0048) and defer write_component_manifest until after create_item in tool_record_rolling_update (BUG-0049)
- Step ID: `STEP 50A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/tests/credential_hygiene.rs`
  - `crates/backend_core/tests/mcp_protocol.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
