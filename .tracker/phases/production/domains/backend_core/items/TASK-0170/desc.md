## Problem Description
Imported from roadmap step `STEP 52D`: Decouple TrackerError::UnsupportedSchema from the neb binary name and neutralize OS/ISO/GUI tokens in backend_core integration test fixtures (TASK-0109 part 2 / AUD-11)
- Step ID: `STEP 52D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/src/error.rs`
  - `crates/backend_core/tests/storage_integration.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
