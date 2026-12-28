## Problem Description
Phase 44 review Finding 3: docs/ARCHITECTURE.md:75 claims Orrery step-context (orrery.step_title) resolution on plan_import, update_item_status, and close_item_with_fix. In crates/backend_core/src/mcp/mod.rs:799,1013-1014,1443-1497,3198-3221, only update_item_status and close_item_with_fix resolve orrery.step_title; plan_import accepts and ignores the orrery object like every other tool (already accurate in docs/USAGE.md:719-723).

## Reproduction Steps
1. Inspect `docs`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `docs`
