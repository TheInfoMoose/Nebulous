## Problem Description
Imported from roadmap step `STEP 55E`: Skip .tracker/ rollback in close_item_and_commit when HEAD already advanced before a post-commit error (BUG-0043)
- Step ID: `STEP 55E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/backend_core/src/workflow/lifecycle.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
