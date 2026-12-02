## Problem Description
Imported from roadmap step `STEP 56A`: Isolate tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping from the host OS keyring via NEBULOUS_DISABLE_KEYRING=1 (BUG-0065)
- Step ID: `STEP 56A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/tests/credential_hygiene.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
