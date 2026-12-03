## Problem Description
Imported from roadmap step `STEP 57A`: Strengthen config_dir_env_guard_set_vault_only_restores_disable_keyring against pre-set NEBULOUS_DISABLE_KEYRING=1 (TASK-0196)
- Step ID: `STEP 57A`
- Command: `/goal`
- Roadmap order: 1
- Target files:
  - `crates/backend_core/tests/credential_hygiene.rs`

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
