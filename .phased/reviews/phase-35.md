# Phase 35 review

Range: `8d629caea0964134cfacbba94e3d3068dfd63c56..275083e911921b93ebb206925dbe62b0aae8ae51`

## Independent pass

### What was traced
- Read full diffs for every changed non-tracker file: `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs`, `.github/workflows/release.yml`, `mcpb/manifest.json`, `server.json`, `CHANGELOG.md`, `README.md`, and `docs/USAGE.md`.
- Compared modified paths against launch (`8d629caea0964134cfacbba94e3d3068dfd63c56`) and traced sibling handlers (`prepare_documented_commit`, `rollback_to_pinned_release`, `McpServer::discover` / `resolve_active_storage`, TUI key bindings in `state.rs`, `render_frame` minimum viewport bounds).
- Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bash scripts/check-neutral.sh`, `jq` / YAML validation, `ldd target/debug/neb`, and a local smoke run of `neb init --root ... --no-ingest --no-register` + `neb mcp --root ...` `initialize`.
- Verified upstream `modelcontextprotocol/registry@v1.8.8` (`cmd/publisher/commands/{validate,publish}.go`, `internal/validators/registries/mcpb.go`, `internal/api/handlers/v0/auth/github_oidc.go`, `pkg/model/constants.go`, `.goreleaser.yaml`, `.github/workflows/release.yml`) and pinned Action commit SHAs (`actions/setup-node@v4.4.0`, `sigstore/cosign-installer@v4.1.2`).
- Checked changed files for sensitive data (none found; `testuser@example.com` used in tests, `TheInfoMoose` is the public GitHub repository owner).

### Findings

1. **`crates/backend_core/src/mcp/mod.rs:2492-2507`** (`old bug`)
   - **Trigger:** Calling MCP `git_commit_documented` with `dry_run: true` (or omitted) and arguments that fail `prepare_documented_commit` validation other than empty `summary` or missing `item_id` — e.g., `tracker_only: true` with non-empty `paths`, `tracker_only: false` with empty `paths`, unsafe/nonexistent `paths` (`..`, `.git`, missing files), or `[git.commit_policy]` violations (`require_item_id`, `require_scope`, `min_summary_length`).
   - **Effect:** `dry_run: true` returns `isError: false` with a `"would"` preview (such as `"commit .tracker/ plus 0 listed path(s)..."`), whereas `dry_run: false` rejects the exact same call inside `prepare_documented_commit` (`crates/backend_core/src/git_sync/mod.rs:1915-2029`), which is already read-only.
   - **Class:** `old bug`

2. **`crates/backend_core/src/mcp/mod.rs:152-194`** (`old bug`)
   - **Trigger:** Starting `neb mcp --root <dir>` (including via `mcpb/manifest.json`, which launches `server/neb mcp --root "${user_config.root}"`) with a directory that has no `.tracker/` workspace, while `~/.config/nebulous/projects.toml` has an active project (or CWD has a `.tracker/`).
   - **Effect:** `McpServer::discover(Some(explicit))` sets `self.storage = None` and discards the explicit `--root` path when `TrackerStorage::discover(explicit)` fails. On the first tool call, `resolve_active_storage()` silently falls back to the global registry's `active_project` (or CWD), causing reads and writes to target a different repository instead of returning `TrackerRootNotFound`.
   - **Class:** `old bug`

No `regression`, `new defect`, or `test defect` findings were identified in the Phase 35 diff.

### What was not checked
- Live execution of `npx --yes @anthropic-ai/mcpb@2.1.2 pack` (offline sandbox; `@anthropic-ai/mcpb@2.1.2` CLI behavior and ZIP executable-bit preservation were not run locally).
- Live execution of `.github/workflows/release.yml` on GitHub Actions (`publish`, `mcp-registry` environment approval, live `cosign verify-blob`, `mcp-publisher login github-oidc`, and `mcp-publisher publish` against `registry.modelcontextprotocol.io`).
- `cargo deny check advisories bans licenses sources` (not run locally in offline sandbox).
- TUI color/style cell attributes (`style_alert()` / `style_dim()`) in rendered terminal buffers (verified in code; `render_to_string` tests verify plain text only).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step contract verification
- **STEP 53A (`TASK-0173`, `5adab3e`)**: Met. `tool_git_commit_documented` validates explicit `item_id` via `non_empty` + `storage.load_item_detail_by_id` in `if parsed.dry_run`, with no writes or commits. Regression test `git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id` covers omitted `dry_run`, explicit `dry_run: true`, and valid `item_id` with `HEAD` unchanged.
- **STEP 53B (`TASK-0174`, `c6d72ed`)**: Met. `format_stage_key_hint` applied across all four render sites (`render_details_pane`, `build_default_footer_line`, `build_status_footer_line`, `render_move_modal`); `build_default_footer_line` computes widths dynamically; `build_status_footer_line` preserves `STATUS:`, `style_alert()` / `[REQUIRED FIELD LOCK]`, whole-entry hints, and unclipped `[q] Quit` down to 64 cols (and degrades gracefully `< 22`). Test `tui_status_footer_keeps_quit_unclipped_and_stage_hints_are_dynamic` covers all 3 required cases.
- **STEP 53C (`TASK-0175`, `b3b12de`)**: Met. `mcpb/manifest.json` and `server.json` match every required key, value, indentation, trailing newline, length limit, and `scripts/check-neutral.sh` check.
- **STEP 53D (`TASK-0176`, `ea92717`)**: Met. `.github/workflows/release.yml` inserts the 3 exact steps (`actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020`, `@anthropic-ai/mcpb@2.1.2 pack`, smoke test), uploads `dist/*.mcpb` and `dist/server.json` in `release-dist`, and attaches `dist/*.mcpb` (without `server.json`) to the GitHub Release.
- **STEP 53E (`TASK-0177`, `ba2c7c8`)**: Met. `publish-registry` job added with `needs: publish`, `environment: mcp-registry`, `permissions: {contents: read, id-token: write}`, `MCP_PUBLISHER_VERSION: v1.8.8`, all 7 steps in exact order, SHA-pinned actions, and cosign verification.
- **STEP 53F (`TASK-0178`, `dee3e9f`)**: Met. `CHANGELOG.md` (`## [Unreleased]` updated; `## [0.1.0] - 2026-11-18` and below byte-for-byte unchanged), `README.md` steps 4–5, and `docs/USAGE.md` `#### MCP bundle (\`.mcpb\`)` before `#### Protocol versions` all verified; `scripts/bump-version.sh --dry-run 0.2.0` passes and `Cargo.toml` stays `0.1.0`.
- **Deviations / Deferrals / Amendments**: None. All 6 steps passed without deferral or amendment; no unrequested file changes outside `ALLOWED_FILES`.

### Independent finding origins & filed items
1. `crates/backend_core/src/mcp/mod.rs:2492-2507` (`old bug`) — **Origin:** `pre-existing` -> filed as **`BUG-0059`** (`pending`, `low`, `backend_core`). `STEP 53A` scoped only to explicit `item_id` validation.
2. `crates/backend_core/src/mcp/mod.rs:152-194` (`old bug`) — **Origin:** `pre-existing` -> filed as **`BUG-0060`** (`pending`, `medium`, `backend_core`). Surfaced by `mcpb/manifest.json` invoking `neb mcp --root "${user_config.root}"`.

### Advances items ready to close (pending user approval)
- `BUG-0057` (`STEP 53A`), `BUG-0058` (`STEP 53B`), `BUG-0028` (`STEP 53B` closed the final hardcoded `[1/2/3]` TUI hints; verified no remaining hardcoded `CANONICAL_PHASES` stage restrictions), `TASK-0103` (`STEP 53C`), `TASK-0104` (`STEP 53D`), `TASK-0105` (`STEP 53E`), `TASK-0106` (`STEP 53F`).
- Remaining open release-verification tasks: `TASK-0107` and `TASK-0108` (post-tag live checks for `v0.2.0`).

## Handoff
- **Verdict:** PASS (all 6 contracts `STEP 53A`–`53F` met; 0 regressions, 0 new defects, 0 test defects, 0 deferrals/amendments).
- **New pending items:**
  - `medium`: `BUG-0060` — `neb mcp --root <dir>` silently falls back to global `active_project`/CWD when explicit root lacks `.tracker/` (cross-repo hazard for `.mcpb` users).
  - `low`: `BUG-0059` — MCP `git_commit_documented` `dry_run: true` skips remaining read-only `prepare_documented_commit` checks.
- **Deferred steps to re-split:** None.
- **Ready to close on approval:** `BUG-0057`, `BUG-0058`, `BUG-0028`, `TASK-0103`, `TASK-0104`, `TASK-0105`, `TASK-0106`.
- **User decisions:**
  1. Fix `BUG-0060` before cutting `v0.2.0` (recommended before publishing `.mcpb` to the MCP Registry) or cut `v0.2.0` now.
  2. For `v0.2.0` live release (`TASK-0107`, `TASK-0108`), ensure the GitHub `mcp-registry` environment exists with required reviewer approval before pushing tag `v0.2.0`.
