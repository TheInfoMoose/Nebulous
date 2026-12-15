## Problem Description
Imported from roadmap step `STEP 59D`: Replace rand = "0.8" (OsRng) with getrandom = "0.4" across backend_core to eliminate getrandom/rand_core duplicates and unused rand crates (advances TASK-0111)
- Step ID: `STEP 59D`
- Command: `/boost`
- Roadmap order: 4
- Target files:
  - `crates/backend_core/Cargo.toml`
  - `Cargo.lock`
  - `crates/backend_core/src/crypto/mod.rs`
  - `crates/backend_core/src/crypto/keys.rs`
  - `crates/backend_core/src/storage/id.rs`
  - `crates/backend_core/tests/credential_hygiene.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
