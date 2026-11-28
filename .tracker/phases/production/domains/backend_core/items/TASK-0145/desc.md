## Problem Description
Imported from roadmap step `STEP 48C`: Fix compat::unknown_keys default-field re-injection, enforce per-tier MAX_*_SCHEMA_VERSION without downgrading on write, and remove uncalled compat::migrate (BUG-0025 / AUD-22)
- Step ID: `STEP 48C`
- Command: `/boost`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/storage/compat.rs`
  - `crates/backend_core/src/storage/mod.rs`
  - `crates/backend_core/tests/storage_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
