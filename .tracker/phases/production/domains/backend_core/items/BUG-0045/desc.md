## Problem Description
STEP 48D scoped planning::import::import_plan by_source_ref to the target phase, allowing two phases to share the same step ID (e.g. STEP 1). However, crates/backend_core/src/mcp/mod.rs:2669-2691 (item_id_from_orrery_step) still scans index.all_items() across all phases and fails with ValidationError('2 items have source_ref ...'). Disambiguate by active phase (or scope to active phase first) and add a regression test.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
