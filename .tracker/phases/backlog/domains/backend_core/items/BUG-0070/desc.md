## Problem Description
Phase 44 review Finding 1: docs/USAGE.md:647,671 and crates/backend_core/src/mcp/mod.rs:752 claim ingest_project_directory does not write under dry_run: true (or plain scan), but tool_ingest_project_directory (mcp/mod.rs:1842-1886) unconditionally calls storage.ingest_project_directory(opts), which always persists [components] to .tracker/project.toml (crates/backend_core/src/ingestion/mod.rs:517). Add a true dry-run mode to IngestionOptions so dry_run: true leaves .tracker/project.toml byte-identical (with a regression test), or clarify the schema and docs.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
