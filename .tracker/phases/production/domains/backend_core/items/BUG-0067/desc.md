## Problem Description
crates/backend_core/src/ingestion/mod.rs:487-497 — Pre-existing sibling of BUG-0062: ingest_project_directory (when options.write_manifests is true) writes each discovered component's nebulous.component.toml via write_component_file_only in a loop before calling self.write_project(&project)? at the end, without snapshotting or rolling back already-written manifests if a later manifest write or write_project fails.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
