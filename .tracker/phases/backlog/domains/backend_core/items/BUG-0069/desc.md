## Problem Description
In crates/backend_core/src/mcp/mod.rs:1784-1791, tool_move_item_stage only checks storage.phase_toml_path(&resolved_target)?.is_file() during dry_run: true. If phases/<target_stage>/phase.toml is a symlink, invalid TOML, or unsupported schema_version > 1, dry_run: true reports Ok(would_move: true) while dry_run: false fails on read_phase inside move_item_to_phase. Call storage.read_phase(&resolved_target)? when phase.toml exists on disk (matching tool_set_active_stage:1699-1701) and add a regression test in crates/backend_core/tests/mcp_protocol.rs.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
