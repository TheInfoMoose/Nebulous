## Problem Description
Imported from roadmap step `STEP 59C`: Align backend_core RustCrypto (aes-gcm 0.11, sha2 0.11) with ssh-key to eliminate 14 crypto duplicates (advances TASK-0111)
- Step ID: `STEP 59C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `crates/backend_core/Cargo.toml`
  - `Cargo.lock`
  - `crates/backend_core/src/crypto/mod.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
