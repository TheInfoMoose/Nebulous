# Phase 39 review

Range: `f4215eb5e6c0b55cd2858782c46daef19d027c5d..4fcac346faadea5319f728ea52e413b1b0c60d3e`

## Independent pass

Traced all code changes in the range (`crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/ingestion/mod.rs`, plus `CHANGELOG.md`), ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (all green), and checked sibling ref-advance, manifest-write, and env-guard paths as well as sensitive-data hygiene.

### Findings

1. **`crates/backend_core/src/git_sync/mod.rs:1400-1415`** — `old bug`
   - **Trigger:** During a fast-forward pull (`analysis.is_fast_forward()`) in `pull_repo_with_auth` / `pull_repo_with_auth_with_pre_advance_hook`, a concurrent writer either (a) creates a local commit on `refs/heads/{head_branch}` between `merge_analysis` (line 1365) and `r.set_target` (line 1408), (b) switches `HEAD` to another branch or detaches `HEAD` between `checked_head_branch` (line 1341) and `checkout_tree` / `r.set_target`, or (c) blocks the ref update (e.g., ref lock) after `checkout_tree` (line 1401) has already modified the working tree and index.
   - **Effect:** Sibling of the `analysis.is_normal()` `advance_head_cas` + `rollback_merge_checkout` path right below it (lines 1507-1542). Because the fast-forward branch calls `r.set_target(fetch_commit.id(), "Fast-Forward pull")` / `repo.reference(...)` directly without `advance_head_cas` and without checkout rollback, (a) silently rewinds/overwrites `refs/heads/{head_branch}` and drops the concurrent local commit from the branch ref, (b) checks out `remote_tree` over the newly switched branch's worktree/index while still moving `refs/heads/{head_branch}`, and (c) leaves the working tree and index mutated to `remote_tree` if ref advancement fails.

### Traced with zero findings

- **`crates/backend_core/src/git_sync/mod.rs:1323-1551, 3248-3440` (normal-merge CAS + test):** `pull_repo_with_auth` creates the 2-parent merge commit unattached (`repo.commit(None, ...)`) and advances `refs/heads/{head_branch}` via `advance_head_cas(&repo, Some(refname.as_str()), Some(local_commit.id()), merge_commit_oid, &msg)`. On CAS mismatch or ref error, `rollback_merge_checkout` restores merge-modified paths and removes merge-added files/directories and index entries, preserving unrelated unstaged edits and propagating rollback failures alongside the original error. Test `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` exercises real `pull_repo_with_auth_with_pre_advance_hook`, verifies ref non-movement, rollback of `remote.txt`, preservation of `local.txt`, and clean 2-parent merge recovery after switching back to `main`.
- **`crates/backend_core/src/ingestion/mod.rs:319, 488-523, 949-1001, 1384-1501`:** `ingest_project_directory` snapshots each existing manifest via `snapshot_manifest_bytes` (`symlink_metadata` + `fs::read`) before `write_component_file_only`, appends `(written_path, previous_bytes)` to `manifest_rollback_journal`, and routes all fallible paths from the first manifest write through `self.write_project(&project)` into `rollback_manifest_journal`. Rollback runs in reverse order using `atomic_write_bytes` / `remove_file`, continues across rollback errors, and combines original + rollback errors. Test `ingest_project_directory_rolls_back_manifests_on_partial_failure` exercises both `write_project` failure and deterministic mid-loop (`BTreeMap` order: `alpha`, `beta`, `gamma`) failure with both pre-existing and newly created manifests.
- **`crates/backend_core/tests/credential_hygiene.rs:29-112, 970-1068`:** Split into `ConfigDirEnvRestore` and `ConfigDirEnvGuard` with field drop order (`_restore` before `_lock`) preserving mutex-held env restoration. Test `config_dir_env_guard_set_vault_only_restores_disable_keyring` holds `CONFIG_DIR_ENV_LOCK` across `capture_ambient` and tests both unset (`None`) and set (`"0"`) restoration deterministically (dropping `_ambient_restore` before `lock` even on panic), plus smoke-checks `ConfigDirEnvGuard::set_vault_only`.
- **Sensitive data:** No real hosts, IPs, emails, tokens, client names, or internal paths introduced across any changed file (`testuser@example.com` used as placeholder).

### Not checked

- Non-Unix / Windows code paths (`atomic_write_bytes` Windows retry logic, non-Unix `index_stat_for_path`) — reviewed and tested on Linux only.
- Live OS keyring daemon integration (`NEBULOUS_DISABLE_KEYRING=1` / vault-only isolation used in tests).
- Remote SSH/HTTPS network transport during `pull_repo_with_auth` (tests use local bare repositories).
- UI/TUI layout checks (no UI files changed in this range).

<!-- SEALED: Independent pass locked -->

## Contract pass

Reviewed `STEPPED_IMPLEMENTATION_PLAN.md` (`STEP 57A`–`STEP 57D`), `.rocket/components/backend_core.toml`, `.phased/deferred/`, and `neb list --json` / `neb show` (read-only).

### Step-by-step contract verification

- **STEP 57A (`TASK-0196`) — MET:** `ConfigDirEnvRestore` and `ConfigDirEnvGuard` preserve existing signatures and mutex-held drop order; `config_dir_env_guard_set_vault_only_restores_disable_keyring` holds `CONFIG_DIR_ENV_LOCK` across ambient capture/restore, exercises both `None` and `"0"` prior values, asserts `!SecureStorage::new().uses_keyring()`, and smoke-checks `ConfigDirEnvGuard::set_vault_only`. No unrequested changes.
- **STEP 57B (`BUG-0066`) — MET:** `pull_repo_with_auth` keeps its public signature and delegates to `pull_repo_with_auth_with_pre_advance_hook`; `analysis.is_normal()` creates the merge commit with `repo.commit(None, ...)`, invokes `before_advance(&repo)`, and calls `advance_head_cas(&repo, Some(refname.as_str()), Some(local_commit.id()), merge_commit_oid, &msg)?` inside `commit_result` so failure triggers `rollback_merge_checkout`. Zero production call sites in `crates/backend_core/src/git_sync/mod.rs` call `repo.commit(Some("HEAD"), ...)`. Fast-forward pull was explicitly in `FORBIDDEN_SCOPE`. Unit test `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` satisfies every contract assertion.
- **STEP 57C (`BUG-0067`) — MET:** `ingest_project_directory` snapshots existing manifests via `snapshot_manifest_bytes`, records `(written_path, previous_bytes)` in `manifest_rollback_journal`, and rolls back in reverse order on mid-loop or `write_project` failure while continuing across rollback errors and combining original + rollback failure messages. `options.write_manifests == false` and `promote_all` boundaries match contract. Test `ingest_project_directory_rolls_back_manifests_on_partial_failure` covers both failure paths.
- **STEP 57D — MET:** `CHANGELOG.md` `[Unreleased]` `### Fixed` documents both Phase 39 runtime fixes without altering `[0.1.0]` or breaking neutrality (`scripts/check-neutral.sh` exits 0).
- **Deferrals / Amendments:** None in Phase 39 (all four step tasks `TASK-0197`–`TASK-0200` are `closed`; `.phased/deferred/` contains only older phases `44C`/`44D`/`46F`/`51C`; no `.phased/amendments/`).
- **Prior review / tracker state:** Commit `4fcac34` (`phase-39.md`) already closed `TASK-0196`, `BUG-0066`, and `BUG-0067`, and filed `BUG-0068` (`pending` in `backlog`/`backend_core`).

### Origin mapping for Independent pass findings

1. **`crates/backend_core/src/git_sync/mod.rs:1400-1415`** — Origin: `pre-existing` (unchanged in Phase 39; explicitly excluded by `STEP 57B` `FORBIDDEN_SCOPE`). Already tracked as `BUG-0068` (`backlog`/`backend_core`, `pending`, `low`).

## Finding Triage Cards

### Card 1: `pull_repo_with_auth` fast-forward branch lacks `advance_head_cas` and checkout rollback (duplicate of `BUG-0068`)
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `backend_core` — `crates/backend_core/src/git_sync/mod.rs:1400-1415`
- **Impact:** Concrete runtime concurrency risk (low likelihood): during a fast-forward pull, a concurrent commit on `refs/heads/{head_branch}` between fetch and `r.set_target` is silently overwritten, a concurrent branch switch leaves `remote_tree` checked out on the switched branch, and a ref-update failure after `checkout_tree` has no rollback.
- **Fix sketch:** Replace `r.set_target`/`repo.reference` with `advance_head_cas(&repo, Some(refname.as_str()), local_commit_opt.as_ref().map(git2::Commit::id), fetch_commit.id(), "Fast-Forward pull")` and roll back `checkout_tree` on failure (`crates/backend_core/src/git_sync/mod.rs`, 1 file).
- **Recommended disposition:** `[drop]` — already filed and tracked verbatim as `BUG-0068` (`pending`, `low`, `phase = backlog`, `scope = backend_core`); filing again would create a duplicate.

## Handoff

- **Verdict:** PASS (`STEP 57A`–`57D` all met; fmt, clippy, workspace tests, and `scripts/check-neutral.sh` green).
- **Filed (`next-phase`):** none
- **Filed (`backlog`):** none
- **Closed `Advances:`:** none remaining (`TASK-0196`, `BUG-0066`, `BUG-0067` already closed in `4fcac34`)
- **Deferred steps to re-split:** none
- **Decisions for user:** Phase 39 is verified clean across two independent passes; ready to proceed to `v0.2.0` release or plan the next phase (existing `backlog` item `BUG-0068` remains parked in `backlog`/`backend_core`).
