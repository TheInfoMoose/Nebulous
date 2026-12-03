# Phase 38 review

Range: `2496025d32828132ac626550b1433c0c0fb40a0c..7ba722de6df0a4c682cadf31eaa02c940fba3a21`

## Independent pass

Traced all 10 changed files (`CHANGELOG.md`, `crates/backend_core/src/storage/atomic.rs`, `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/src/ingestion/mod.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/backend_core/tests/workflow_integration.rs`) against base `2496025d32828132ac626550b1433c0c0fb40a0c`, plus sibling call sites (`repo.commit`, `is_temp_atomic_path`, `write_component_file_only`, `ConfigDirEnvGuard`, rollback error formatting). Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all passed). No regressions, no new production defects, and no sensitive data leaks were found in the changed code.

### Findings

1. **`crates/backend_core/tests/credential_hygiene.rs:937-979`** (`test defect`)
   - **Trigger:** Running `config_dir_env_guard_set_vault_only_restores_disable_keyring` in an environment where `NEBULOUS_DISABLE_KEYRING=1` is already set.
   - **Effect:** Because `prior_disable_keyring` is already `Some("1")`, all assertions pass even if `ConfigDirEnvGuard::set_vault_only` never mutated `NEBULOUS_DISABLE_KEYRING` or `Drop` failed to restore/remove it; the test also releases `CONFIG_DIR_ENV_LOCK` between snapshotting, guard creation, and verification and never exercises a distinct non-`"1"` prior value (such as unset and `"0"`) to prove restoration actually occurs.

2. **`crates/backend_core/src/git_sync/mod.rs:1497-1504`** (`old bug`)
   - **Trigger:** `pull_and_merge` normal-merge commit path when `HEAD` switches to a sibling branch pointing at the same `local_commit` between `repo.head()` (line 1408) and `repo.commit(Some("HEAD"), ...)` (line 1497).
   - **Effect:** Unlike `stage_and_commit_tracker` and `git_commit_documented`, `pull_and_merge` still calls `repo.commit(Some("HEAD"), ...)` directly instead of `repo.commit(None, ...)` + `advance_head_cas`, so a concurrent branch switch to a branch sharing the same tip silently advances the switched-to branch instead of rejecting the concurrent `HEAD` change.

3. **`crates/backend_core/src/ingestion/mod.rs:487-497`** (`old bug`)
   - **Trigger:** `TrackerStorage::ingest_project_directory` with `options.write_manifests == true` when a later component's `write_component_file_only` or the trailing `self.write_project(&project)?` fails.
   - **Effect:** Sibling of `write_component_manifest`: already-written `<component>/nebulous.component.toml` files are left created/modified on disk with no rollback, diverging from `.tracker/project.toml`.

### Not checked
- Non-Linux targets (Windows / macOS) and live host OS keyring backends.
- Live network Git remotes (SSH/HTTPS fetch, pull, push).
- Interactive TUI manual testing (no UI files changed in this phase).
- Pre-existing unstaged working-tree edits (`.orrery/phase.toml`, `STEPPED_IMPLEMENTATION_PLAN.md`) and untracked `.agents/`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step verification (`STEP 56A`–`STEP 56F`)

- **`STEP 56A` (`5561d40`, Advances `BUG-0065`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` satisfied (`ConfigDirEnvGuard::set_vault_only` isolates `NEBULOUS_DISABLE_KEYRING=1` under `CONFIG_DIR_ENV_LOCK` and asserts `!uses_keyring()`). `BUG-0065` is ready to close.
- **`STEP 56B` (`f3c3cd9`, Advances `BUG-0063`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` satisfied (`is_temp_atomic_path` requires leading `.` and non-empty `<name>`, dotfiles such as `..gitignore.tmp.12.3` remain matched, `watcher::is_atomic_temp_file` delegates to `is_temp_atomic_path`, cross-platform unit tests and `workflow_integration` test added). `BUG-0063` is ready to close.
- **`STEP 56C` (`96b58bf`, Advances `BUG-0064`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` satisfied (`stage_and_commit_tracker` and `git_commit_documented`'s `else` branch both build commits with `repo.commit(None, ...)` and advance `HEAD` via `advance_head_cas`, with pre-advance hooks and tests covering concurrent branch switch, unborn, symbolic, and detached `HEAD`). `BUG-0064` is ready to close.
- **`STEP 56D` (`f504eaf`, Advances `BUG-0061`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` satisfied (`DocumentedCommitError { error, advanced_head_sha }`, `git_commit_documented_reporting_head`, `close_item_and_commit_with`, removal of `head_before != head_after` check, and both pre/post-advance and external-HEAD-move rollback tests). `BUG-0061` is ready to close.
- **`STEP 56E` (`61132e7`, Advances `BUG-0062`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Tests` satisfied (`write_component_manifest` reads `project.toml` first, snapshots `previous_bytes`, rolls back existing/new `nebulous.component.toml` on `write_project` failure with combined `TrackerError::Io` on double failure; MCP `tool_record_rolling_update` returns `TrackerError::RawIo` on combined rollback failure; all 3 unit/integration tests present). `BUG-0062` is ready to close.
- **`STEP 56F` (`d58577f`):** All `Contract & Behavior`, `Must still work`, and `SCOPE_LOCK` items satisfied (`CHANGELOG.md` `[Unreleased]` updated cleanly, `[0.1.0]` untouched, `scripts/check-neutral.sh` exits 0).

### Independent finding origins & filed items

| # | Finding | Class | Origin | Filed |
|---|---|---|---|---|
| 1 | `crates/backend_core/tests/credential_hygiene.rs:937-979` — `config_dir_env_guard_set_vault_only_restores_disable_keyring` is vacuous when `NEBULOUS_DISABLE_KEYRING=1` is already set and releases `CONFIG_DIR_ENV_LOCK` between steps | `test defect` | `plan` (STEP 56A test spec asked to capture ambient `NEBULOUS_DISABLE_KEYRING`) | `TASK-0196` (`pending`, low) |
| 2 | `crates/backend_core/src/git_sync/mod.rs:1497-1504` — `pull_and_merge` still commits via `repo.commit(Some("HEAD"), ...)` instead of `advance_head_cas` | `old bug` | `pre-existing` | `BUG-0066` (`pending`, low) |
| 3 | `crates/backend_core/src/ingestion/mod.rs:487-497` — `ingest_project_directory` writes component manifests before `write_project` without rollback | `old bug` | `pre-existing` | `BUG-0067` (`pending`, low) |

### Deferrals, amendments, and process deviations

- **Deferrals:** None. All 6 steps (`56A`–`56F`) passed in one execution cycle.
- **Amendments:** None.
- **Staging deviation (validator/orchestrator process):** `STEPPED_IMPLEMENTATION_PLAN.md` (Phase 38 section) and `.orrery/phase.toml` (`phase = "38"`) were not committed during Phase 38 staging and remain modified in the working tree (while `.tracker/` was committed during `STEP 56A` close `0a560c4`). No product code was affected.

## Handoff

- **Verdict:** PASS — Phase 38 (`STEP 56A`–`STEP 56F`) satisfies every contract with zero regressions or new production defects; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `scripts/check-neutral.sh` all pass.
- **Ready to close (`Advances:`):** `BUG-0061` (56D), `BUG-0062` (56E), `BUG-0063` (56B), `BUG-0064` (56C), `BUG-0065` (56A).
- **New pending items (all low / non-blocking):**
  - `BUG-0066` (`backend_core`, low, pre-existing): route `pull_and_merge` normal-merge commit through `advance_head_cas`.
  - `BUG-0067` (`backend_core`, low, pre-existing): roll back already-written `nebulous.component.toml` files in `ingest_project_directory` when a later write or `write_project` fails.
  - `TASK-0196` (`backend_core`, low, plan): strengthen `config_dir_env_guard_set_vault_only_restores_disable_keyring` against pre-set `NEBULOUS_DISABLE_KEYRING=1`.
- **Deferred steps to re-split:** None (0 deferrals, 0 amendments).
- **User decisions needed:**
  1. Reply `approved` to close `BUG-0061`–`BUG-0065` and commit `.phased/reviews/phase-38.md` + `.tracker/`.
  2. Decide whether to commit the unstaged Phase 38 staging changes (`STEPPED_IMPLEMENTATION_PLAN.md` and `.orrery/phase.toml`) separately before tagging `v0.2.0`, and whether to schedule `BUG-0066`, `BUG-0067`, `TASK-0196` post-`v0.2.0`.
