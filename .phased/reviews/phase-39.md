# Phase 39 review

**Range:** `31931ec733906421fbadf5c8621b311e995e2e6f..31931ec733906421fbadf5c8621b311e995e2e6f` (`LAUNCH_COMMIT == HEAD` on `main`)

## Independent pass

### Findings

No code-diff findings (0 findings). The diff between `LAUNCH_COMMIT` (`31931ec733906421fbadf5c8621b311e995e2e6f`) and `HEAD` (`31931ec733906421fbadf5c8621b311e995e2e6f`) is empty, so no code, configuration, or test changes were introduced in this range.

> Note for contract pass: `LAUNCH_COMMIT` and `HEAD` point to the exact same commit, yielding zero changed files. Whether Phase 39 legitimately landed no code commits (e.g., all steps deferred/aborted) or `LAUNCH_COMMIT` was set to `HEAD` in error cannot be determined under the blind rule and should be checked post-seal.

### What was traced

- Confirmed `git rev-parse HEAD` equals `LAUNCH_COMMIT` (`31931ec733906421fbadf5c8621b311e995e2e6f`) on branch `main`.
- Confirmed `git diff --name-status 31931ec733906421fbadf5c8621b311e995e2e6f..HEAD` returned 0 changed files, matching the empty `### Changed files` and `### Full code diff` sections in the review prompt.
- Checked `git status --short` (excluding `STEPPED_IMPLEMENTATION_PLAN.md`, `.tracker/`, and `.phased/`): 0 staged or unstaged modifications to tracked files; untracked directories `.agents/` and `.rocket/` are present in the worktree.

### What was not checked

- `STEPPED_IMPLEMENTATION_PLAN.md`, `.tracker/`, `.phased/`, `.orrery/`, and git commit messages/history (prohibited under the strict blind rule).
- Contents of untracked `.agents/` and `.rocket/` directories (outside the commit diff).
- Pre-existing repository code at `31931ec733906421fbadf5c8621b311e995e2e6f`.
- Build, lint, and test execution (`cargo fmt`, `cargo clippy`, `cargo test`), as no code changes exist in the reviewed range.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Range resolution (`LAUNCH_COMMIT == HEAD`)

- Phase 39 was originally staged at `f4215eb` (`2026-12-02`) and executed cleanly across `f4215eb..1466a54` (`d646f71`/`47d5b25` `STEP 57A`, `de57d3b`/`2cead34` `STEP 57B`, `f5c7f31`/`3103a1b` `STEP 57C`, `a355888`/`1466a54` `STEP 57D`; `1466a54` is `origin/main`).
- A subsequent re-staging commit (`31931ec`, `[TRACKER](plan) phase-plan: stage Phase 39`, `2026-12-03`) landed on top of `1466a54`, committing `.rocket/`-created `FEAT-0002`–`FEAT-0007`, rewriting `.orrery/phase.toml` without `item = "TASK-0197"`–`"TASK-0200"`, and setting `launch_commit = 31931ec == HEAD`. That caused the sealed blind independent pass to receive an empty diff (`31931ec..31931ec`).
- To verify Phase 39's actual deliverables, this contract pass audited the full `f4215eb..1466a54` diff across all 4 changed code/doc files (`crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/ingestion/mod.rs`, `CHANGELOG.md`) and executed `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-neutral.sh`, and `NEBULOUS_DISABLE_KEYRING=1`/`0` targeted runs of `config_dir_env_guard_set_vault_only_restores_disable_keyring` (all exited 0).

### Step-by-step verification (`STEP 57A`–`STEP 57D`)

- **`STEP 57A` (`d646f71`, `TASK-0197` closed, Advances `TASK-0196`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, `Drops: none`, and `Tests` satisfied. `ConfigDirEnvRestore` factors out env save/set/restore while `ConfigDirEnvGuard` keeps exact signatures and drops `_restore` before `_lock`; `config_dir_env_guard_set_vault_only_restores_disable_keyring` holds `CONFIG_DIR_ENV_LOCK` once with `_ambient_restore`, proves transition to `"1"`, `!uses_keyring()`, and exact restoration from both `None` and `"0"`, then smoke-checks `ConfigDirEnvGuard::set_vault_only(&cfg_dir)`. Verified passing under `NEBULOUS_DISABLE_KEYRING=1`, `0`, and unset. `TASK-0196` is ready to close.
- **`STEP 57B` (`de57d3b`, `TASK-0198` closed, Advances `BUG-0066`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, `Drops: none`, and `Tests` satisfied. `pull_repo_with_auth` keeps its signature and delegates to `pull_repo_with_auth_with_pre_advance_hook`; the normal-merge branch commits detached via `repo.commit(None, ...)`, invokes `before_advance(&repo)`, and advances via `advance_head_cas` inside `commit_result` so failure flows into `rollback_merge_checkout`. Zero production `repo.commit(Some("HEAD"), ...)` sites remain in `crates/backend_core/src/git_sync/mod.rs`. `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` verifies both concurrent branch-switch rollback and subsequent 2-parent merge completion. `BUG-0066` is ready to close.
- **`STEP 57C` (`f5c7f31`, `TASK-0199` closed, Advances `BUG-0067`):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, `Drops: none`, and `Tests` satisfied. `ingest_project_directory` tracks `manifest_rollback_journal` when `options.write_manifests == true`, snapshots via `snapshot_manifest_bytes`, rolls back in reverse order via `rollback_manifest_journal` on mid-loop snapshot/write failure or `write_project` failure (attempting all entries and preserving both errors in `TrackerError::Io` if rollback also fails), and leaves `write_manifests == false` untouched. `ingest_project_directory_rolls_back_manifests_on_partial_failure` verifies both `write_project` and mid-loop manifest write failures. `BUG-0067` is ready to close.
- **`STEP 57D` (`a355888`, `TASK-0200` closed):** All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and `Drops: none` satisfied. `CHANGELOG.md` `[Unreleased]` `### Fixed` documents both `pull_repo_with_auth` normal-merge `HEAD` CAS rollback and `ingest_project_directory` partial-failure manifest rollback while keeping `[0.1.0]` intact; `scripts/check-neutral.sh` exits 0.

### Independent finding origins

- Sealed independent pass reported 0 findings (`31931ec..31931ec` empty range).
- Post-seal audit of `f4215eb..1466a54` found zero regressions or new defects in `STEP 57A`–`STEP 57D`, and 1 pre-existing sibling concurrency observation (`F1`, class: `old bug`, origin: `pre-existing`, explicitly outside `STEP 57B`'s `FORBIDDEN_SCOPE`).

### Deferrals, amendments, and process deviations

- **Deferrals:** None. All 4 steps (`57A`–`57D`) passed on their first execution cycle.
- **Amendments:** None.
- **Process deviation (re-staging commit `31931ec`):** Re-running Phase 39 staging after `1466a54` advanced `launch_commit` to `HEAD`, removed `item = "TASK-0197"`–`"TASK-0200"` from `.orrery/phase.toml`, and committed `.rocket/`-generated `FEAT-0002`–`FEAT-0007`. No product code was altered.

### Finding Triage Cards

- **Card F1**
- **Title:** Use `advance_head_cas` and checkout rollback on `pull_repo_with_auth` fast-forward branch
- **Type:** bug
- **Scope:** backend_core
- **Severity:** low
- **Location:** `backend_core` — `crates/backend_core/src/git_sync/mod.rs:1400-1415`
- **Impact:** Pre-existing (`old bug`, `pre-existing`, outside `STEP 57B`'s `FORBIDDEN_SCOPE`): `pull_repo_with_auth`'s fast-forward path updates `refs/heads/{head_branch}` via unconditional `r.set_target(fetch_commit.id(), ...)` instead of `advance_head_cas`, so a concurrent commit on that branch between fetch and ref update can be silently overwritten, and a ref-update failure after `checkout_tree` leaves the working tree on `remote_tree` without rollback.
- **Fix & Blast Radius:** Replace `r.set_target`/`repo.reference` with `advance_head_cas(&repo, Some(refname.as_str()), local_commit_opt.as_ref().map(git2::Commit::id), fetch_commit.id(), "Fast-Forward pull")` and roll back `checkout_tree` on failure (`crates/backend_core/src/git_sync/mod.rs`, 1 file).
- **Recommended:** backlog
- **Rationale:** Pre-existing low-severity concurrency hardening sibling explicitly excluded by `STEP 57B`'s `FORBIDDEN_SCOPE`; does not affect Phase 39 correctness or block `v0.2.0`.

## Handoff

- **Verdict:** PASS — Phase 39 (`STEP 57A`–`STEP 57D`, actual code range `f4215eb..1466a54`) satisfies every contract with zero regressions or new defects; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-neutral.sh`, and `NEBULOUS_DISABLE_KEYRING=1`/`0` tests all pass.
- **Note on review range:** Re-staging commit `31931ec` set `launch_commit == HEAD`, leaving the sealed blind pass with an empty diff; the contract pass audited the full `f4215eb..1466a54` diff and verified all gates.
- **Ready to close (`Advances:`, pending approval):** `TASK-0196` (57A), `BUG-0066` (57B), `BUG-0067` (57C).
- **Finding Triage Cards (zero `.tracker/` mutations performed):**
  - `F1` (`backend_core`, bug, low, pre-existing) -> recommended `backlog`: use `advance_head_cas` + checkout rollback on `pull_repo_with_auth` fast-forward branch (`crates/backend_core/src/git_sync/mod.rs:1400-1415`).
- **Deferred steps to re-split:** None (0 deferrals, 0 amendments).
- **Operator decisions needed (HITL Gate 2):**
  1. Confirm disposition for `F1` (`backlog` recommended, or `next-phase` / `drop`) and approve closing `TASK-0196`, `BUG-0066`, `BUG-0067`.
  2. Confirm whether this post-seal audit of `f4215eb..1466a54` is accepted for Phase 39 sign-off (or if a fresh blind pass on `f4215eb..1466a54` is desired) and whether to keep `31931ec` (`.rocket/` `FEAT-0002`–`FEAT-0007`) before tagging `v0.2.0`.
