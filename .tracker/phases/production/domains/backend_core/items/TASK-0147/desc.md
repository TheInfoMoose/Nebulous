## Problem Description
Imported from roadmap step `STEP 48E`: Share TrackerIndex in predict_defaults, saturate timer elapsed minutes, remove duplicate timer call in start_work_item, and fix count_phase_items/suggest_next_stage (BUG-0030 / AUD-27)
- Step ID: `STEP 48E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/backend_core/src/workflow/assist.rs`
  - `crates/backend_core/src/models/timer.rs`
  - `crates/backend_core/src/workflow/timer.rs`
  - `crates/backend_core/src/workflow/lifecycle.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
