## Problem Description
crates/backend_core/tests/credential_hygiene.rs:937-979 — config_dir_env_guard_set_vault_only_restores_disable_keyring captures prior NEBULOUS_DISABLE_KEYRING from the ambient runner environment and releases CONFIG_DIR_ENV_LOCK between snapshot, guard creation, and verification. When NEBULOUS_DISABLE_KEYRING=1 is already set in the environment, all assertions pass even if set_vault_only never wrote the env var or Drop failed to restore/remove it. Exercise distinct non-1 prior values (unset and "0") under a deterministic save/restore wrapper so restoration is actually proven.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
