## Problem Description
Imported from roadmap step `STEP 48B`: Skip-and-report bad phase.toml/scope.toml/item.toml in reconcile_indexes and compute_metrics_at, and guard non-finite pace metrics (BUG-0024 / AUD-21)
- Step ID: `STEP 48B`
- Command: `/boost`
- Roadmap order: 2
- Target files:
  - `crates/backend_core/src/storage/reconcile.rs`
  - `crates/backend_core/src/workflow/metrics.rs`
  - `crates/backend_core/tests/storage_integration.rs`
  - `crates/backend_core/tests/workflow_integration.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
