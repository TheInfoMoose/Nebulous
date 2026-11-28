## Problem Description
Imported from roadmap step `STEP 48F`: Share path normalization in registry.rs/storage/mod.rs, narrow is_temp_atomic_path, skip auth retry doubling in fetch_repo_with_auth, fix ingestion symlink/parse/ensure_items_dir hygiene, and remove legacy .gitignore entry (BUG-0032 / AUD-32)
- Step ID: `STEP 48F`
- Command: `/goal`
- Roadmap order: 6
- Target files:
  - `crates/backend_core/src/models/registry.rs`
  - `crates/backend_core/src/storage/mod.rs`
  - `crates/backend_core/src/git_sync/mod.rs`
  - `crates/backend_core/src/ingestion/mod.rs`
  - `.gitignore`
  - `crates/backend_core/tests/storage_integration.rs`
  - `crates/backend_core/tests/git_safety.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
