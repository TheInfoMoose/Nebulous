## Problem Description
Phase 32 review (STEP 50A): crates/backend_core/src/mcp/mod.rs:1941-1980 creates the tracking item before write_component_manifest / record_component_rolling_update. Pre-create_item failures are now atomic, but a manifest write failure after create_item still leaves an orphaned tracking item and incremented counter.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
