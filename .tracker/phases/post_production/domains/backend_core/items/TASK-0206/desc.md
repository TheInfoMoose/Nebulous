## Problem Description
Imported from roadmap step `STEP 59E`: Upgrade notify 6 -> 8 and disable unused arboard image-data feature to remove bitflags/mio/miniz_oxide duplicates and windows-sys 0.48.0
- Step ID: `STEP 59E`
- Command: `/goal`
- Roadmap order: 5
- Target files:
  - `crates/backend_core/Cargo.toml`
  - `crates/nebulous_cli/Cargo.toml`
  - `Cargo.lock`
  - `crates/backend_core/src/watcher/mod.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
