## Problem Description
crates/backend_core/tests/credential_hygiene.rs:821-899 — tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping isolates NEBULOUS_CONFIG_DIR under CONFIG_DIR_ENV_LOCK but does not set NEBULOUS_DISABLE_KEYRING=1 (checked by SecureStorage::with_config_dir at crypto/mod.rs:358). On hosts with an active OS keyring, the test writes and deletes ssh_priv:testuser/policy_storage and ssh_pub:testuser/policy_storage in the real host keyring instead of staying isolated to the tempdir vault.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
