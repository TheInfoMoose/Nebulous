# Phase 34 review

Range: `a7087eebf1554d2d92e5a8626b4e829bc31e370d..2b391cd7bfc476cc21f02509a038c75800c10c5e`

## Independent pass

### Findings

1. **`crates/backend_core/src/mcp/mod.rs:2492-2504`** (`old bug`)
   - **Trigger:** Calling MCP `git_commit_documented` with `dry_run: true` (the default) and a nonexistent explicit `item_id` (e.g. `"BUG-9999"`).
   - **Effect:** The `dry_run` branch returns a successful preview (`dry_run: true`) without checking whether `item_id` exists, whereas `dry_run: false` calls `storage.git_commit_documented(...)` and rejects the missing item. Sibling of the `rollback_to_pinned_release` dry-run validation fix.

2. **`crates/nebulous_cli/src/tui/render.rs:665-678`** (`old bug`)
   - **Trigger:** Rendering the TUI footer at 64–120 columns (or any width `< 89 + msg.width()`) while `app.status_message` is `Some(...)`.
   - **Effect:** `render_footer_bar` appends an unadapted 80-column hint suffix (`"  │  [1/2/3] Stage [b] Bug [f] Feat [t] Task [s] Start [d] Done [m] Move [q] Quit"`) after `" STATUS: {msg}"`, clipping `[q] Quit` and trailing hints whenever a status message is shown. Sibling of the default-footer responsive width fix.

3. **`crates/nebulous_cli/src/tui/render.rs:571,587,675`** (`old bug`)
   - **Trigger:** Opening the TUI on a project with a custom number of stages (e.g. 2 stages or 4 stages instead of 3).
   - **Effect:** Both `DEFAULT_FOOTER_FULL`/`DEFAULT_FOOTER_COMPACT` and the `status_message` footer branch hardcode `[1/2/3]`, contradicting the dynamic stage key hint used in `MoveModal` (which advertises `[1/2]` on a 2-stage project).

### What was traced
- All 12 changed code/script/doc files in `a7087eebf1554d2d92e5a8626b4e829bc31e370d..2b391cd7bfc476cc21f02509a038c75800c10c5e` read in full.
- `build_default_footer_line` column width arithmetic verified across `0..=135` columns (exact thresholds: 131 for full, 118 for compact, 8 for bare `[q] Quit`, 64–117 whole-entry packing with trailing `[q] Quit`).
- `rollback_to_pinned_release` (`dry_run: true` and `dry_run: false`) and CLI sibling `ComponentCommand::Rollback` traced for manifest immutability and explicit `item_id` validation.
- `TrackerError::UnsupportedSchema` display message and all call sites checked.
- `scripts/check-neutral.sh` executed (`OK`, 0 allowlisted files).
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` executed (all green).
- Sensitive data scan across all changed files: none found.

### What was not checked
- Interactive live terminal rendering / resize events in a real PTY (verified via ratatui `render_to_string` buffer tests and width math only).
- Untracked workspace files outside git history (`.agents/`, `mcpb/`, `server.json`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step audit
- **STEP 52A** (`858beb8`, `BUG-0055`): All `Contract & Behavior`, `Must still work`, `SCOPE_LOCK`, and test requirements met. `build_default_footer_line` handles `>= 131`, `118..=130`, and `64..=117` cleanly without mid-word truncation; `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint` strengthened and `tui_default_footer_fits_120_and_64_cols_without_clipping_quit` added.
- **STEP 52B** (`494b9d3`, `BUG-0056`): All requirements met. `tool_rollback_to_pinned_release` validates explicit `item_id` via `storage.load_item_detail_by_id` in the `dry_run: true` branch without acquiring a write lock or mutating disk; `rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id` covers omitted `dry_run`, explicit `dry_run: true` with missing ID, and `dry_run: true` with valid ID.
- **STEP 52C** (`954686b`, `TASK-0109` part 1): All requirements met. `mcp/mod.rs` schemas neutralized, `default_rolling_dep_kind()` changed to `"cargo"`, `component.rs` and `watcher/mod.rs` comments neutralized, all Suite-3 tool names/schemas preserved non-breaking, and `record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral` added.
- **STEP 52D** (`cb061fc`, `TASK-0109` part 2): All requirements met. `TrackerError::UnsupportedSchema` decoupled from `neb`, `unsupported_schema_display_mentions_nebulous_not_cli_binary` added, and `storage_integration.rs` / `workflow_integration.rs` fixtures neutralized without weakening assertions.
- **STEP 52E** (`11a2060`, `TASK-0109` part 3): All requirements met. `args.rs` help example and `cli_integration.rs` fixtures neutralized; zero forbidden tokens in `crates/nebulous_cli/`.
- **STEP 52F** (`bb8f67a`, `TASK-0109` part 4): All requirements met. `README.md` and `docs/USAGE.md` neutralized (`docs/USAGE.md` inspected in post-seal diff), `scripts/check-neutral.sh` expanded with empty `ALLOWLIST`, and `bash -n`, `check-neutral.sh`, and `bump-version.sh --dry-run 0.2.0` all exit 0.

### Unmet items, unrequested changes, deferrals, and amendments
- **Unmet contract items:** None.
- **Unrequested changes / validator slips:** None.
- **Deferrals:** None.
- **Amendments:** None.

### Origin assignment for independent findings
1. `crates/backend_core/src/mcp/mod.rs:2492-2504` (`git_commit_documented` `dry_run: true` skips explicit `item_id` validation) — origin: **`pre-existing`** → filed as `BUG-0057` (`pending`, `low`).
2. `crates/nebulous_cli/src/tui/render.rs:665-678` (`render_footer_bar` `status_message` branch clips `[q] Quit` at 64–120 cols) — origin: **`pre-existing`** → filed as `BUG-0058` (`pending`, `low`).
3. `crates/nebulous_cli/src/tui/render.rs:571,587,675` (hardcoded `[1/2/3]` in footer) — origin: **`pre-existing`** → already tracked by open `BUG-0028` (no duplicate filed).

## Handoff

- **Verdict:** PASS (0 regressions, 0 new defects, 0 deferrals, 0 amendments; all 6 steps `52A–52F` met contract and gates).
- **New pending items:**
  - Low: `BUG-0057` (`backend_core`: MCP `git_commit_documented` `dry_run: true` skips explicit `item_id` validation — sibling of `BUG-0056`).
  - Low: `BUG-0058` (`nebulous_cli`: TUI `render_footer_bar` `status_message` branch clips `[q] Quit` at 64–120 cols — sibling of `BUG-0055`).
- **Existing item coverage:** Independent finding #3 (hardcoded `[1/2/3]` in footer) is already tracked under open `BUG-0028`.
- **Deferred steps to re-split:** None.
- **Ready to close on user `approved`:**
  - `BUG-0055` (fixed by `STEP 52A`)
  - `BUG-0056` (fixed by `STEP 52B`)
  - `TASK-0109` (non-breaking `AUD-11` cleanup completed by `STEP 52C–52F`; confirm close vs. keep open for breaking `OsImage`/`KernelModule` enum or dev-script separation).
- **Decisions for user:** Confirm whether `TASK-0109` should close now or stay open for breaking enum/script follow-up.
