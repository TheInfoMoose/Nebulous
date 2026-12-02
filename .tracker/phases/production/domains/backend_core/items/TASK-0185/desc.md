## Problem Description
Imported from roadmap step `STEP 55B`: Add allow_strip_passphrase policy variants to KeyPairManager::import_ssh_key_file and TrackerStorage::import_ssh_keypair (BUG-0042)
- Step ID: `STEP 55B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/backend_core/src/crypto/keys.rs`
  - `crates/backend_core/tests/credential_hygiene.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
