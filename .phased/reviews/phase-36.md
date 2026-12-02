# Phase 36 review

Range: `0216b8a3b49071bdbfe642ec53a92f8faefa5407..69a6259e253e4ddbb89230a244da47df032c282c`

## Independent pass

Findings: none.

### What was traced
- **`crates/backend_core/src/mcp/mod.rs` (`McpServer::discover`, `resolve_active_storage`, `tool_switch_project`, `handle_resources_list`, `handle_resources_read`):**
  - Traced `explicit_root: Option<PathBuf>` across every constructor (`new`, `from_storage`, `discover`), every writer of `self.storage`, and all MCP tool/resource handlers (`list_items`, `list_projects`, `switch_project`, `resources/list`, `resources/read`, and `neb mcp --root` in `crates/nebulous_cli/src/commands/mod.rs:27`).
  - Confirmed `McpServer::discover(Some(explicit))` preserves `explicit_root` and re-checks `TrackerStorage::discover(explicit_root)?` in `resolve_active_storage()` without falling back to `projects.toml` (`active_project`) or `CWD`; symlink `.tracker/` errors propagate instead of falling back; late initialization under `explicit_root` resolves cleanly on subsequent calls; `McpServer::discover(None)` and `McpServer::new(None)` fallback order is unchanged; explicit `switch_project` (`dry_run: false`) still binds `self.storage = Some(...)`, which takes precedence on subsequent calls.
- **`crates/backend_core/src/mcp/mod.rs` (`tool_git_commit_documented`) & `crates/backend_core/src/git_sync/mod.rs` (`validate_documented_commit` / `prepare_documented_commit`):**
  - Verified `dry_run: true` builds `DocumentedCommitInput` identically to the non-dry-run path and runs `storage.validate_documented_commit(&input)?` before `storage.git_status()?`, enforcing path safety/existence, `tracker_only` vs `paths` rules, explicit `item_id` lookup, and `[git.commit_policy]` (`require_item_id`, `require_scope`, `require_summary`, `min_summary_length`) without touching the git index or object database.
  - Checked sibling `dry_run` handlers in `crates/backend_core/src/mcp/mod.rs` (`tool_rollback_to_pinned_release`, `tool_git_sync`, etc.).
- **`crates/backend_core/tests/mcp_protocol.rs`:**
  - Audited both new tests (`mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd`, `git_commit_documented_dry_run_enforces_prepare_validation`). Confirmed they exercise the real JSON-RPC `handle_raw_message` path, test both `dry_run: true` and omitted `dry_run` defaults, assert `HEAD` invariance, verify no item leakage from active registry or CWD, and include positive controls proving failures are due to the tested constraints rather than test plumbing. No existing tests or assertions were weakened or removed.
- **`crates/backend_core/tests/credential_hygiene.rs` & `crates/backend_core/tests/storage_integration.rs`:**
  - Verified `u32::try_from(i64::from(cred.credtype()))` handles both `u32` (Unix) and `i32` (Windows MSVC) `git_credential_t` bitmasks without narrowing or clippy lints; grepped the workspace and found no other `.credtype()` callers.
  - Verified moving `credential_accounts_for_root_in`, `RegisteredProject`, and `GLOBAL_PROJECTS_FILE_NAME` inside `#[cfg(unix)]` in `read_only_registry_lookup_succeeds_without_creating_lock_file` eliminates non-Unix unused-import warnings without affecting Unix assertions; checked sibling `#[cfg(unix)]` test blocks across `crates/`.
- **`Cargo.lock` & `CHANGELOG.md`:**
  - Verified `curve25519-dalek` is cleanly updated from `5.0.0` to `5.1.0` with a single lockfile entry (`backend_core -> ssh-key -> ed25519-dalek -> curve25519-dalek`).
  - Checked all changed files for sensitive data (only reserved placeholders `testuser`, `testuser@example.com`, `example.com`).
- **Verification commands executed:**
  - `cargo fmt --all -- --check` — passed (exit 0).
  - `cargo clippy --workspace --all-targets -- -D warnings` — passed (exit 0).
  - `cargo test --workspace` — passed (exit 0; all unit and integration suites green).

### What was not checked
- Compilation and clippy on an actual Windows target (`x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu`); cross-platform fixes were verified statically and via Linux gates.
- Live `cargo audit` advisory database scan (`cargo-audit` is not installed in `PATH` and sandbox has no network access).
- TUI layout (no UI code changed in this range).

<!-- SEALED: Independent pass locked -->

## Contract pass

- **Step contract compliance (`STEP 54A`–`54E`):** All 5 steps met every `Contract & Behavior`, `Must still work`, `Tests`, and `[SCOPE_LOCK]` requirement:
  - `STEP 54A` (`1da3022`, `TASK-0179`): `Cargo.lock` only; `curve25519-dalek` updated `5.0.0 -> 5.1.0`; `deny.toml` untouched; `cargo deny --offline check advisories bans licenses sources` exits 0 (`advisories ok, bans ok, licenses ok, sources ok`).
  - `STEP 54B` (`049a269`, `TASK-0180`): `storage_integration.rs` and `credential_hygiene.rs` only; Unix imports scoped inside `#[cfg(unix)]`; `cred.credtype()` converted via `u32::try_from(i64::from(...))` without `#[allow(...)]`.
  - `STEP 54C` (`fe4564c`, `TASK-0181`, advances `BUG-0060`): `mcp/mod.rs` and `mcp_protocol.rs` only; `explicit_root` preserved and enforced in `resolve_active_storage()`; all 6 regression assertions present and passing.
  - `STEP 54D` (`5f9ebcb`, `TASK-0182`, advances `BUG-0059`): `mcp/mod.rs` and `mcp_protocol.rs` only; `tool_git_commit_documented` `dry_run: true` calls `validate_documented_commit(&input)?`; all 6 regression cases (both `dry_run: true` and omitted) present and passing.
  - `STEP 54E` (`15ab7c7`, `TASK-0183`): `CHANGELOG.md` only; `## [Unreleased]` records `BUG-0060`, `BUG-0059`, and `RUSTSEC-2026-0620`; `## [0.1.0]` and below unchanged; `scripts/check-neutral.sh` and `scripts/bump-version.sh --dry-run 0.2.0` exit 0.
- **Unrequested changes / validator deviations:** None.
- **Deferrals / amendments:** None (`.phased/deferred/` has no Phase 36 entries; `.phased/amendments/` absent).
- **Independent findings origin:** None (zero findings).
- **New tracker items filed:** None.
- **`Advances:` items ready to close on approval:** `BUG-0060` (medium, `backend_core`, fixed in `fe4564c`), `BUG-0059` (low, `backend_core`, fixed in `5f9ebcb`).

## Handoff

- **Verdict:** PASS — Phase 36 is clean (5/5 steps landed on scope, zero findings, zero deferrals/amendments).
- **New items filed:** none.
- **Ready to close on approval:** `BUG-0060` (`fe4564c`, medium), `BUG-0059` (`5f9ebcb`, low).
- **Deferred steps to re-split:** none.
- **Unverified locally:** Windows CI target clippy/test execution for `STEP 54B` (confirm on GitHub Actions CI matrix after push) and online advisory DB refresh for `cargo deny` (offline cache passed).
- **Remaining open/pending backlog:** `TASK-0107`, `TASK-0108` (post-tag `.mcpb` / MCP Registry checks); `TASK-0110`, `TASK-0111`, `TASK-0113`, `TASK-0116` (open audit items); `TASK-0122` (high pending); 7 low pending bugs (`BUG-0040`–`BUG-0043`, `BUG-0046`, `BUG-0047`, `BUG-0054`) and 3 low pending tasks (`TASK-0085`, `TASK-0086`, `TASK-0094`).
- **User decision:** Ready to push and verify the Linux/macOS/Windows CI matrix before cutting `v0.2.0`, or plan another backlog phase first.
