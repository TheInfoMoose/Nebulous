# Phase 31 review

Range: `ad3f813b596f8c06e47797f542b05d32bf468cb4..2d8c9930203253834a5255638db7682702c092a5`

## Independent pass

1. **`crates/backend_core/src/mcp/mod.rs:2835-2845` (`mcp_auth_request`)** — `new defect` (sibling `old bug` at `crates/backend_core/src/git_sync/mod.rs:1739-1749`)
   - **Trigger:** Call `git_fetch`, `git_pull`, `git_push`, or `git_sync` (including `dry_run: true`) with a valid vault account name in `auth_override` (e.g., `"docs"`, `"src"`, `"scripts"`, `"work"`) when a file or directory with the same name exists in the MCP server's current working directory.
   - **Effect:** `Path::new(raw).exists()` checks the process CWD and falsely rejects the valid vault account with `ValidationError("auth_override '<account>' is a filesystem path; key files are never imported, use a bound vault account name")`. It also calls `Path::new(raw).exists()` before `validate_credential_account_name(raw)`, and acts as a CWD file-existence oracle for names that pass character validation.

2. **`crates/backend_core/src/mcp/mod.rs:1900-1964` (`tool_record_rolling_update`)** — `old bug`
   - **Trigger:** Call `record_rolling_update` with a `dependency_name` not yet present on the component manifest, `create_tracking_item: true`, and an invalid `phase_id` or `scope_id` so `storage.create_item(...)` fails.
   - **Effect:** `storage.write_component_manifest(&manifest)` persists the new dependency to `nebulous.component.toml` and `.tracker/project.toml` before `storage.create_item(...)` runs. On error, the manifest remains mutated with the new dependency even though the call failed and no rolling update entry was recorded.

### What was traced
- All 8 changed code files in `ad3f813b596f8c06e47797f542b05d32bf468cb4..HEAD`: `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs`, and the 5 test files (`git_safety.rs`, `mcp_orrery_context.rs`, `mcp_protocol.rs`, `workflow_integration.rs`, `cli_integration.rs`).
- Cross-checked all 24 MCP tool `input_schema` properties against their `Args` structs under `#[serde(deny_unknown_fields)]` (0 mismatches).
- Checked `rollback_merge_checkout` workdir + index restoration, `switch_project` session vs persisted state, `read_next_jsonrpc_message` EOF framing, `item_id_from_orrery_step` disambiguation, `workspace_relative_path` path-leak siblings, phase alias resolution across MCP tools, `handle_component` `pin` validation/locking, and sensitive data across all diffs.

### What was not checked
- Did not execute `cargo test` / `cargo clippy` (static code and diff inspection only).
- No UI/TUI/GUI files were modified in this range, so layout checks were not applicable.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance (49A–49E)
- **STEP 49A (`BUG-0044`)**: Met all `Contract & Behavior`, `Must still work`, and `Tests`. `rollback_merge_checkout` scopes `CheckoutBuilder` with `disable_pathspec_match(true)` and explicit `.path(...)` entries for merge-touched and reconciled derived index paths.
- **STEP 49B (`BUG-0021`)**: Met all `Contract & Behavior`, `Must still work`, and `Tests`. `read_next_jsonrpc_message` tracks `saw_header_terminator` and catches `UnexpectedEof` in `read_exact`, returning `IncomingFrame::Rejected { framed: true }`.
- **STEP 49C (`BUG-0021`, `BUG-0045`)**: Met all `Contract & Behavior`, `Must still work`, and `Tests`. All 24 MCP tools enforce `#[serde(deny_unknown_fields)]` with `_orrery`/`orrery`, strict enum validation, `resolve_phase_alias`, and active-phase disambiguation in `item_id_from_orrery_step`.
- **STEP 49D (`BUG-0034`, `BUG-0021`)**: Met all `Contract & Behavior`, `Must still work`, and `Tests`. Multi-write component RMW paths in MCP and CLI `ComponentCommand::Pin` validate upfront and serialize under `storage.with_write_lock`.
- **STEP 49E (`BUG-0021`)**: Met all `Contract & Behavior`, `Must still work`, and `Tests`. `create_item` and `upsert_component_manifest` return workspace-relative POSIX paths, `git_fetch` defaults `dry_run: true`, and `switch_project` defaults `persist: false`.

### Unrequested changes & deviations
- In STEP 49E, the coder also added `validate_credential_account_name` + `Path::new(raw).exists()` to `mcp_auth_request` (`crates/backend_core/src/mcp/mod.rs:2832-2846`) to keep `credential_hygiene.rs` passing after `git_fetch` switched to `dry_run: true`. While needed for `Must still work`, it copied the CWD `Path::new(raw).exists()` defect from `git_sync/mod.rs:1739` into `mcp/mod.rs:2835`.

### Deferrals & amendments
- None for Phase 31.

### Finding origins
1. **`crates/backend_core/src/mcp/mod.rs:2835-2845` (`BUG-0048`)** — origin: `coder` (copied from `pre-existing` sibling `crates/backend_core/src/git_sync/mod.rs:1739-1749` during STEP 49E).
2. **`crates/backend_core/src/mcp/mod.rs:1900-1964` (`BUG-0049`)** — origin: `pre-existing` (predated STEP 49D; STEP 49D wrapped the existing sequence in `with_write_lock` without reordering `write_component_manifest` after `create_item`).

### `Advances:` items ready to close (pending user approval)
- `BUG-0021`, `BUG-0034`, `BUG-0044`, `BUG-0045`

## Handoff

- **Verdict:** Pass with minor follow-ups (all 5 steps 49A–49E met contract; 0 regressions; 2 minor findings filed as pending).
- **Filed items (by priority):**
  - `BUG-0048` (`medium`, `pending`, `backend_core`): `mcp_auth_request` and `resolve_credential_account` reject valid vault accounts matching CWD paths (`mcp/mod.rs:2835`, `git_sync/mod.rs:1739`).
  - `BUG-0049` (`low`, `pending`, `backend_core`): MCP `record_rolling_update` persists new dependency before `create_item` succeeds (`mcp/mod.rs:1900-1964`).
- **Deferred steps to re-split:** None.
- **`Advances:` items ready to close:** `BUG-0021`, `BUG-0034`, `BUG-0044`, `BUG-0045`.
- **Decisions for user:** Confirm closing `BUG-0021`, `BUG-0034`, `BUG-0044`, `BUG-0045` and committing `.phased/reviews/phase-31.md` + `.tracker/`.
