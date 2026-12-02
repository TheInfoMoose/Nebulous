# Phase 37 review

Range: `c3608b0fe5ef1ac87005b5280729347fdb8e0056..a560ea7695aaa03491242a95f81235c92842ce5a`

## Independent pass

Changed code files reviewed in full:
- `crates/backend_core/src/crypto/keys.rs`
- `crates/backend_core/src/git_sync/mod.rs`
- `crates/backend_core/src/mcp/mod.rs`
- `crates/backend_core/src/storage/atomic.rs`
- `crates/backend_core/src/workflow/assist.rs`
- `crates/backend_core/src/workflow/lifecycle.rs`
- `crates/backend_core/tests/credential_hygiene.rs`
- `crates/backend_core/tests/git_safety.rs`
- `crates/backend_core/tests/mcp_protocol.rs`
- `crates/backend_core/tests/workflow_integration.rs`

Static/test verification run: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all exited `0`. No sensitive data (real hosts, IPs, emails, tokens, internal paths, or client names) found in any changed file. No existing test assertions were loosened or deleted (`git_safety.rs` tightened `observed <= 1` to `assert_eq!(observed, 1)`).

### Findings

1. **`crates/backend_core/src/workflow/lifecycle.rs:599-668`** (`new defect`) — **`close_item_and_commit` treats any external `HEAD` movement as its own commit landing and skips rollback**
   - **Trigger:** Between `close_item_and_commit` reading `head_before` (lines 600-604) and `git_commit_documented` updating `HEAD`, a concurrent external Git operation moves `HEAD` (e.g., another commit `B` on the same branch, checkout to another commit, or `git checkout --orphan`). `git_commit_documented` then fails *before* advancing `HEAD` (in `advance_head_cas` on CAS mismatch, in `repo.commit(Some("HEAD"), ...)` on `GIT_EMODIFIED`, or earlier in `write_item_manifest` at line 617).
   - **Effect:** `head_after != head_before` (line 644) is `true` even though this call's closing commit never landed on `HEAD`. `close_item_and_commit` skips `rollback_close_and_commit` and returns `HEAD already advanced to <B>; .tracker/ on disk was preserved rather than rolled back: ...` (or `HEAD already advanced; ...` when `head_after` is `None`). The item stays `Closed` on disk (and when `auto_append_to_desc` is true, its `previous_fixes` entry was popped at line 616 and never re-appended) and the active timer stays stopped, contradicting `HEAD` where the item is still `Open`.

2. **`crates/backend_core/src/mcp/mod.rs:2015-2074` & `crates/backend_core/src/ingestion/mod.rs:634-638`** (`new defect`, backed by `old bug` in `write_component_manifest`) — **`record_rolling_update` rollback leaves `nebulous.component.toml` mutated on partial `write_component_manifest` failure, and wraps rollback failures as `ValidationError`**
   - **Trigger:** In `tool_record_rolling_update`, `storage.write_component_manifest(&manifest)` (line 2015) succeeds on `write_component_file_only` (`ingestion/mod.rs:634`, writing `<relative_path>/nebulous.component.toml`) and then fails on `write_project` (`ingestion/mod.rs:638`, writing `.tracker/project.toml`).
   - **Effect:** `write_component_manifest` returns `Err` without restoring `nebulous.component.toml`. `tool_record_rolling_update` catches `Err` and rolls back the created tracking item (deleting its item directory and restoring counters) or appended `desc.md`, but never restores `nebulous.component.toml`. Because `read_component_manifest` (`ingestion/mod.rs:540`) reads on-disk `nebulous.component.toml` ahead of `project.toml`, subsequent reads observe the updated `dependencies[*].current_version` and a rolling-update entry carrying a dangling `tracked_item_id`, diverging from `project.toml` and the rolled-back item. Sibling callers of `write_component_manifest` share the underlying partial-write gap in `ingestion/mod.rs:634-638`.
   - **Secondary (`crates/backend_core/src/mcp/mod.rs:2070`):** When rollback also fails, the combined error is constructed as `TrackerError::ValidationError`, misclassifying an I/O or persistence failure as a client validation error.

3. **`crates/backend_core/src/storage/atomic.rs:184-197` & `crates/backend_core/src/workflow/assist.rs:916`** (`old bug`, widened reach) — **`is_temp_atomic_path` matches non-hidden and empty-name `*.tmp.<digits>.<digits>` files**
   - **Trigger:** A dirty or untracked workspace file whose basename matches `<name>.tmp.<digits>.<digits>` without a leading dot (e.g., `src/report.tmp.2026.01`, `data.tmp.1.2`) or `.tmp.<digits>.<digits>` (empty `<name>`).
   - **Effect:** `create_unique_temp_file` (`atomic.rs:210`) always emits `.<file_name>.tmp.<pid>.<seq>`, but `is_temp_atomic_path` does not check `basename.starts_with('.')` or a non-empty `<file_name>` (`prefix.len() > ".tmp".len() + 1`). Both `infer_scope_from_git_dirty_files` (`assist.rs:916`, newly wired in this phase) and `git_sync` staging (`git_sync/mod.rs:625`) silently ignore such files.
   - **Sibling:** `crates/backend_core/src/watcher/mod.rs:371-376` (`is_atomic_temp_file`) still uses `name.contains(".tmp.")` (limited to `.tracker/` item directories).

4. **`crates/backend_core/src/git_sync/mod.rs:2214-2219`** (`old bug`) — **`git_commit_documented` `else` branch bypasses `advance_head_cas` on concurrent branch switch**
   - **Trigger:** `git_commit_documented` runs with `auto_append_to_desc == false` or `item_id == None`, and `HEAD` is concurrently switched to another branch pointing at the same `parent_commit` (e.g., `git checkout -b other`) between lines 2076 and 2216.
   - **Effect:** Unlike the `auto_append_to_desc` branch (line 2195), line 2216 calls `repo.commit(Some("HEAD"), ...)` directly. libgit2 only verifies that `HEAD` peels to `parent_commit`, not that `HEAD`'s symbolic target still equals `initial_head_symbolic`, so the commit silently advances the newly checked-out branch instead of rejecting the concurrent switch. Sibling `stage_and_commit_tracker` (`git_sync/mod.rs:951-954`) has the same behavior.

5. **`crates/backend_core/tests/credential_hygiene.rs:821-899`** (`test defect`) — **`tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping` mutates the host OS keyring when one is available**
   - **Trigger:** Running `cargo test` on a host with an active OS keyring (macOS Keychain, Linux Secret Service, Windows Credential Manager).
   - **Effect:** The test isolates `NEBULOUS_CONFIG_DIR` with `ConfigDirEnvGuard` but does not set `NEBULOUS_DISABLE_KEYRING=1` (checked by `SecureStorage::with_config_dir` at `crates/backend_core/src/crypto/mod.rs:358`), so `TrackerStorage::import_ssh_keypair_with_policy` writes and deletes `ssh_priv:testuser/policy_storage` and `ssh_pub:testuser/policy_storage` in the real host OS keyring instead of staying isolated to the tempdir vault.

### Not checked
- Windows-specific rename/locking behavior and macOS/Windows native OS keyring runtime paths (verified on Linux only).
- Live network Git remotes (all fetch/auth tests run against loopback mocks).
- UI/TUI layout (no CLI or TUI source files were modified in this phase).

<!-- SEALED: Independent pass locked -->

## Contract pass

Reviewed against `STEPPED_IMPLEMENTATION_PLAN.md` (Phase 37: `STEP 55A`–`STEP 55F`, `TASK-0184`–`TASK-0189`) and `.tracker/` (`BUG-0040`, `BUG-0041`, `BUG-0042`, `BUG-0043`, `BUG-0046`, `BUG-0047`, `BUG-0054`).

### Step compliance & deviations
- **STEP 55A** (`TASK-0184`, advances `BUG-0040`, `BUG-0046`): All contract items, tests, and scope locks met. Zero deviations.
- **STEP 55B** (`TASK-0185`, advances `BUG-0042`): Public policy variants and delegation met as specified. Scope lock respected. Test isolation missed `NEBULOUS_DISABLE_KEYRING=1` (Finding 5).
- **STEP 55C** (`TASK-0186`, advances `BUG-0047`): `is_temp_atomic_path` moved verbatim to `storage::atomic` and wired into `workflow::assist`, with regression test. Pre-existing matcher looseness preserved per plan wording (Finding 3).
- **STEP 55D** (`TASK-0187`, advances `BUG-0041`): `advance_head_cas`, `rollback_documented_fix`, and all three tests implemented as specified. `FORBIDDEN_SCOPE` prohibited touching the `else` branch / `stage_and_commit_tracker` (Finding 4).
- **STEP 55E** (`TASK-0188`, advances `BUG-0043`): Implemented verbatim per plan (`head_after != head_before` in `lifecycle.rs` only), fixing the `sync_user_index_paths` rollback bug while introducing the concurrent external `HEAD` move defect (Finding 1).
- **STEP 55F** (`TASK-0189`, advances `BUG-0054`): Single-write manifest update, `CreatedItem` / `AppendedDesc` rollback, and both `mcp_protocol.rs` tests implemented as specified. Underlying partial-write gap in `write_component_manifest` (`ingestion/mod.rs`, outside `ALLOWED_FILES`) remains unaddressed and combined rollback failures are wrapped as `ValidationError` (Finding 2).
- **Deferrals / Amendments / Unrequested changes:** None (`0` deferrals, `0` amendments, all touched code files strictly within step `ALLOWED_FILES`).

### Finding origins & filed items
| # | Class | Origin | Severity | Filed ID |
| :-: | :--- | :--- | :---: | :--- |
| 1 | `new defect` | `plan` (STEP 55E `head_after != head_before` design + `lifecycle.rs`-only scope lock) | `medium` | `BUG-0061` (`pending`) |
| 2 | `new defect` / `old bug` | `pre-existing` (`write_component_manifest` partial write) + `plan` (STEP 55F scope) + `coder` (`ValidationError` wrap) | `medium` | `BUG-0062` (`pending`) |
| 3 | `old bug` | `pre-existing` + `plan` (STEP 55C requested exact predicate verbatim) | `low` | `BUG-0063` (`pending`) |
| 4 | `old bug` | `pre-existing` (excluded by STEP 55D `FORBIDDEN_SCOPE`) | `low` | `BUG-0064` (`pending`) |
| 5 | `test defect` | `plan` + `coder` (STEP 55B omitted `NEBULOUS_DISABLE_KEYRING=1`) | `low` | `BUG-0065` (`pending`) |

### `Advances:` items ready to close (pending user approval)
- `BUG-0040`, `BUG-0046` (STEP 55A)
- `BUG-0042` (STEP 55B)
- `BUG-0047` (STEP 55C)
- `BUG-0041` (STEP 55D)
- `BUG-0043` (STEP 55E; concurrent-move defect tracked separately in `BUG-0061`)
- `BUG-0054` (STEP 55F; partial `write_component_manifest` gap + error variant tracked separately in `BUG-0062`)

## Handoff

- **Verdict:** PASS WITH FINDINGS (Phase 37 `STEP 55A`–`55F` complete; 0 deferrals, 0 amendments; all gates green).
- **Medium (plan next):**
  - `BUG-0061` (`backend_core`): `close_item_and_commit` must know whether `git_commit_documented` actually advanced `HEAD` instead of comparing `head_before != head_after` (breaks rollback on concurrent external `HEAD` move).
  - `BUG-0062` (`backend_core`): Roll back `nebulous.component.toml` when `write_project` fails inside `write_component_manifest`, and stop wrapping combined rollback failures as `ValidationError` in `mcp/mod.rs:2070`.
- **Low (backlog / opportunistic):**
  - `BUG-0063` (`backend_core`): Require leading `.` and non-empty `<name>` in `is_temp_atomic_path` (`storage/atomic.rs:184`).
  - `BUG-0064` (`backend_core`): Use `advance_head_cas` in `git_commit_documented`'s `else` branch and `stage_and_commit_tracker`.
  - `BUG-0065` (`backend_core`): Set `NEBULOUS_DISABLE_KEYRING=1` in `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping`.
- **Deferred steps to re-split:** None.
- **Decisions for user:** Confirm closing all 7 `Advances:` bugs (`BUG-0040`, `BUG-0041`, `BUG-0042`, `BUG-0043`, `BUG-0046`, `BUG-0047`, `BUG-0054`) and whether to bundle `BUG-0061`–`BUG-0065` into a quick hardening phase or park the low items.
