## Problem Description
Imported from roadmap step `STEP 57C`: Roll back written nebulous.component.toml files in ingest_project_directory when a later manifest write or write_project fails (BUG-0067)
- Step ID: `STEP 57C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/src/ingestion/mod.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
