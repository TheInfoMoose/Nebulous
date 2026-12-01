# Phase 33 review

Range: `815762426ff3aae16e4859b627fc9c8d380ff41d..c55dc27c2470fc5f800f2b49df743b5f646ecea7`

## Independent pass

Traced all 16 modified files in range (`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `CHANGELOG.md`, `README.md`, `docs/ARCHITECTURE.md`, `docs/USAGE.md`, `deny.toml`, `scripts/bump-version.sh`, `scripts/install.sh`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/tui/mod.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs`). Verified `bash -n scripts/bump-version.sh scripts/install.sh`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo deny check licenses sources bans`, and `cargo test --locked --workspace` (all pass). Checked for sensitive data in diffs (none found).

### Findings

1. **`crates/nebulous_cli/src/tui/render.rs:607-608` (`regression`)**
   - **Trigger:** Render the default TUI footer (`status_message == None`, not in filter mode) at terminal widths `120..=130` (and `112..=119` for `[/] Filter`).
   - **Effect:** Inserting `[r] Reload ` (+11 columns) before `[/] Filter [q] Quit` grew the default footer line from exactly 120 columns to 131 columns. At `<base>`, a standard 120-column terminal displayed the entire legend through `[q] Quit`; at `HEAD`, widths `120..=130` clip the right tail (`120` truncates after `[/] Filte`, hiding `[q] Quit` completely; `120..=122` also clip `Filter`).
   - **Related test defect (`crates/nebulous_cli/tests/cli_integration.rs:3823-3828`, `test defect`):** `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint` renders at `120x24` and checks only `footer_line.contains("[r]") && footer_line.contains("Reload")`, so the clipped `[q] Quit` at `120x24` went undetected.

2. **`crates/backend_core/src/mcp/mod.rs:2205-2239` (`old bug`)**
   - **Trigger:** Call MCP `rollback_to_pinned_release` with `dry_run: true` (the default) and an explicit nonexistent `item_id` (e.g., `"BUG-9999"`).
   - **Effect:** The `dry_run: false` path now validates an explicit `item_id` via `storage.load_item_detail_by_id(item_id)?` before mutating `nebulous.component.toml`, returning `isError: true` for missing items. The sibling `dry_run: true` branch does not validate `parsed.item_id`, so a dry-run preview returns `Ok` with `"would_record_regression_on": "BUG-9999"` even though executing with `dry_run: false` will fail.

### Not checked
- GitHub Actions workflow execution on remote runners (including verifying the pinned 40-character action commit SHAs resolve to their commented tags and running `cargo deny check advisories` against the live RustSec advisory DB; sandbox has no network access).
- Live interactive terminal rendering (`run_tui` raw mode) and macOS/BSD execution of `scripts/install.sh` (checked statically and via `bash -n` on Linux).
- Untracked workspace files present at review time (`.agents/`, `mcpb/`, `server.json`), which are outside `815762426ff3aae16e4859b627fc9c8d380ff41d..HEAD`.

<!-- SEALED: Independent pass locked -->

## Contract pass

Reviewed `STEP 51A`–`STEP 51F` in `STEPPED_IMPLEMENTATION_PLAN.md`, `.phased/deferred/51C.md`, `git log --oneline 8157624..HEAD`, and `neb list --json`.

### Step-by-step contract verification
- **STEP 51A (`TASK-0160`, `c7a15b1`):** All 4 contract items met (`PanicHookGuard::drop` unwind guard, `render_stage_and_timer_bar` `tight` fallback, `render_move_modal` dynamic hints, footer `[r] Reload`).
  - Finding 1 (`render.rs:607-608` footer clipping at `120..=130` cols + `cli_integration.rs:3823-3828` test gap) — **Origin: `plan` + `coder`**. The plan requested inserting `[r] Reload ` without a width budget or compact fallback, and its test spec checked only `[r]` and `Reload` at `120x24`. Finding is retained as `regression` (not withdrawn or downgraded) and filed as `BUG-0055`.
- **STEP 51B (`TASK-0161`, `eb8d308`):** Both CLI and MCP rollback contracts met (`with_write_lock` + pre-validation via `load_item_detail_by_id` before `rollback_component_to_pinned`, error propagation for explicit `item_id`, read-only `dry_run: true`).
  - Finding 2 (`crates/backend_core/src/mcp/mod.rs:2205-2239` `dry_run: true` missing `item_id` validation) — **Origin: `pre-existing`**. Filed as `BUG-0056`.
- **STEP 51C (`TASK-0162`, deferred `01a2859`, restaged `5e201e9`, landed `901021b`):** All CI/release SHA pinning, `permissions: contents: read`, `--locked`, `cargo deny check advisories bans licenses sources`, explicit `docs/USAGE.md docs/ARCHITECTURE.md` packaging, and `deny.toml` comment updates met.
  - **Deferral / restage:** Deferred once because offline `cargo deny` without `--target` failed in the sandbox; restaged with `--target x86_64-unknown-linux-gnu` in `POST_GATE` and completed cleanly. Recommend **ratify** restage and close `TASK-0166`.
- **STEP 51D (`TASK-0163`, `ffc83e7`):** `scripts/bump-version.sh` stages candidate files and runs `release-check.sh --root` before mutating repo files; `scripts/install.sh` fixes `--prefix /` (`BINDIR="/bin"`) and skips build when `NEBULOUS_BIN_DIR` is set. All contract items met.
- **STEP 51E (`TASK-0164`, `c429c1b`):** `args.rs`, `README.md`, and `CHANGELOG.md` updates all met; `scripts/check-neutral.sh` and `scripts/bump-version.sh --dry-run 0.2.0` pass.
- **STEP 51F (`TASK-0165`, `d88ac03`):** `docs/USAGE.md` and `docs/ARCHITECTURE.md` updates all met. Coder correctly matched actual `args.rs` subcommands (`neb phase list|add|use`, `neb scope list|add`) rather than the plan's imprecise `create`/`set-active` wording.
- **Amendments:** None in `.phased/amendments/`. No unrequested code changes outside `ALLOWED_FILES`.

## Handoff

- **Verdict:** PASS with 1 medium UI regression (`BUG-0055`) and 1 low pre-existing sibling bug (`BUG-0056`).
- **Completed:** All 6 Phase 33 steps (`STEP 51A`–`51F`, `TASK-0160`–`0165`) landed and passed gates; `STEP 51C` was deferred once and completed after 1 restage (`5e201e9` → `901021b`).
- **Pending items filed (by priority):**
  - `medium`: `BUG-0055` (`nebulous_cli`) — TUI default footer grew from 120 to 131 cols after adding `[r] Reload`, clipping `[q] Quit` at `120..=130` cols (and test omits `[q]` check).
  - `low`: `BUG-0056` (`backend_core`) — MCP `rollback_to_pinned_release` `dry_run: true` does not validate explicit `item_id`.
- **Deferred steps to re-split:** None (all 6 steps closed).
- **Ready to close on user `approved`:** `BUG-0050`, `BUG-0051`, `BUG-0052`, `BUG-0053`, `TASK-0112`, `TASK-0114`, `TASK-0166`.
- **Decisions for user:**
  1. Approve closing `BUG-0050`, `BUG-0051`, `BUG-0052`, `BUG-0053`, `TASK-0112`, `TASK-0114`, and `TASK-0166`.
  2. Decide whether to fix `BUG-0055` (compact/priority-trimmed footer at `<=120` cols) in the next phase alongside remaining backlog (`TASK-0109`–`0113`, `TASK-0116`, `BUG-0028`).
