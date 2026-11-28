## Problem Description
Imported from roadmap step `STEP 48D`: Harden parse_roadmap code-fence/escape handling, scope import_plan source_ref per phase, and skip malformed item.toml in source_ref scans (BUG-0026 / AUD-23, TASK-0093)
- Step ID: `STEP 48D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/src/planning/mod.rs`
  - `crates/backend_core/src/planning/import.rs`
  - `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/plan_import.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
