# Phase 42 review

Range: `c8ff90a500be0ae89b1e931b9c62ecf1d2c20f79..5eb492f621b7b4cab986981f0643126c8aaef619`

## Independent pass

### What was traced
- Read every diff hunk across all 14 changed code, test, and user-facing documentation files:
  - `crates/backend_core/src/lib.rs`, `crates/backend_core/src/workflow/mod.rs`, `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/src/mcp/mod.rs`
  - `crates/backend_core/tests/workflow_integration.rs`, `crates/backend_core/tests/mcp_protocol.rs`
  - `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/lib.rs`, `crates/nebulous_cli/tests/cli_integration.rs`
  - `CHANGELOG.md`, `README.md`, `docs/ARCHITECTURE.md`, `docs/USAGE.md`
- Traced `TrackerStorage::set_active_phase_with_options`, `set_active_phase`, `ensure_canonical_phase_if_missing`, `with_write_lock` reentrancy, `write_phase` / `storage::compat::unknown_keys` clearing of `end_date = None`, and `move_item_to_phase`.
- Traced `neb stage`, `neb phase use`, and `neb move` argument parsing, JSON/text output compatibility, and error paths.
- Traced MCP tool definitions, `input_schema` validation, `deny_unknown_fields`, `orrery` handling, `dry_run: true` defaults vs live writes, and error handling across `list_stages`, `set_active_stage`, and `move_item_stage`.
- Verified static gates and full workspace test suite: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all exit `0`.
- Checked changed files for sensitive data (none introduced).

### Findings

1. **`crates/backend_core/src/mcp/mod.rs:1784-1791`** — `new defect`
   - **Trigger:** Calling MCP `move_item_stage` with `dry_run: true` (the default) when `.tracker/phases/<target_stage>/phase.toml` exists on disk but is a symlink, contains invalid TOML, or declares an unsupported `schema_version` (`> 1`).
   - **Effect:** `tool_move_item_stage` checks only `storage.phase_toml_path(&resolved_target)?.is_file()` (which follows symlinks and skips TOML/schema validation) and returns a successful `dry_run: true` preview (`would_move: true`), whereas executing the same call with `dry_run: false` fails inside `TrackerStorage::move_item_to_phase` on `self.read_phase(&resolved_target_phase)?`. By contrast, sibling `tool_set_active_stage` (`crates/backend_core/src/mcp/mod.rs:1699-1701`) calls `storage.read_phase(&resolved)?` during `dry_run: true`.

### Not checked
- Did not perform live manual TUI rendering or external MCP client (Claude Code / Orrery live binary) integration testing beyond the automated `cargo test --workspace` suite.
- Did not inspect `STEPPED_IMPLEMENTATION_PLAN.md`, `.tracker/`, `.phased/`, `.orrery/` logs, or `.rocket/` prior to sealing this section.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step contract compliance
- **STEP 60A (`TASK-0213`, commit `72c7a60`, advances `FEAT-0009`, `FEAT-0008`):** Met in full. `ActivePhaseChange` (`Debug, Clone, PartialEq`), `TrackerStorage::set_active_phase_with_options`, `set_active_phase` delegation, re-exports in `workflow/mod.rs` and `lib.rs`, and both `workflow_integration.rs` tests match the contract.
- **STEP 60B (`TASK-0214`, commit `db82007`, advances `FEAT-0009`):** Met in full. `--complete-previous` on `Commands::Stage` and `PhaseCommand::Use`, list-mode rejection without mutating `.tracker/`, additive `previous_phase`/`completed_previous_phase` fields on `PhaseMutationOutputJson` (omitted on `neb phase add`), text output, and both unit/CLI integration tests match the contract.
- **STEP 60C (`TASK-0215`, commit `74fda93`, advances `FEAT-0008`):** Met in full against the written step contract (`list_stages`, `set_active_stage`, `move_item_stage`, `24 -> 27` tools, `deny_unknown_fields`, `orrery` acceptance, JSON Schema 2020-12 compliance, `dry_run: true` defaults, and all protocol/stdio tests).
  - **Finding 1 origin:** `plan`. `STEP 60C` explicitly specified `storage.phase_toml_path(&resolved_target)?.is_file() || canonical_phase_title(&resolved_target).is_some()`, which omits `storage.read_phase(&resolved_target)?` validation during `dry_run: true`. Finding 1 stands without downgrade.
- **STEP 60D (`TASK-0216`, commit `06ec90c`):** Met in full. `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, and `CHANGELOG.md` `[Unreleased]` updated accurately; released changelog sections untouched; `bash scripts/check-neutral.sh` exits `0` (`0` allowlisted files).
- **Out-of-scope note:** `.rocket/components/backend_core.md:7` still reads `24-tool JSON-RPC 2.0 stdio MCP server` (outside `STEP 60D` `ALLOWED_FILES`; non-blocking doc drift).

### Deferrals & amendments
- `.phased/deferred/60A.md`, `60B.md`, `60C.md`: `STEP 60A` initially deferred because the original contract derived `Eq` on `ActivePhaseChange` (blocked by `f64` in `MetricsConfig::target_daily_hours`), cascading `PRE_GATE` failures to `60B` and `60C`. Resolved via restage commit `24fdd3e` (`Restaged: 1`), after which all four steps (`60A`–`60D`) passed and committed cleanly. Zero steps remain deferred; no amendments exist.

### Nebulous lifecycle stage check
- `neb stage --json`: `active_phase = "production"` (`pre_production`: `in_progress`, `0/0`; `production`: `in_progress`, `263/278`; `post_production`: `in_progress`, `10/13`; `backlog`: `planned`, `0/2`). Matches plan header `**Nebulous stage:** production`.
- `v0.2.0` is already tagged, Phase 42 completed the two remaining `production` features (`FEAT-0008`, `FEAT-0009`), and `### Future phases` lists only release verification (`v0.2.0`) and parked maintenance/refactor tasks. Transitioning `production -> post_production` (with `--complete-previous`) is now an option if no further `v0.3.0` features are planned in `production`.

### Rocket Bench hierarchy check
- `.rocket/` was untouched in Phase 42. `rktb --path /srv/devshare/Nebulous audit --strict` exited `0` (`No audit findings.`, zero `[ERROR]`, zero `[WARN] HierarchyDrift`).

### `Advances:` items proposed to close
- `FEAT-0008` (`production` / `backend_core`, `pending`): implemented and verified by `STEP 60A`, `STEP 60C`, `STEP 60D`.
- `FEAT-0009` (`production` / `nebulous_cli`, `pending`): implemented and verified by `STEP 60A`, `STEP 60B`, `STEP 60D`.

## Pre-filing Triage

### F1 — `move_item_stage` `dry_run: true` skips `read_phase` validation on existing target `phase.toml`
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `backend_core` — `crates/backend_core/src/mcp/mod.rs:1784-1791`
- **Impact:** Concrete edge-case divergence between `dry_run: true` and `dry_run: false`: if `.tracker/phases/<target_stage>/phase.toml` is a symlink, corrupt TOML, or unsupported `schema_version > 1`, `move_item_stage(dry_run: true)` returns `Ok(would_move: true)` while `dry_run: false` fails in `move_item_to_phase -> read_phase`. No impact on valid `.tracker/` workspaces.
- **Fix sketch:** Call `storage.read_phase(&resolved_target)?;` when `storage.phase_toml_path(&resolved_target)?.is_file()` in `tool_move_item_stage` (matching `tool_set_active_stage:1699-1701`), and add a regression test in `crates/backend_core/tests/mcp_protocol.rs` (2 files).
- **Recommended disposition:** `[backlog]` — low-severity corrupt/symlink edge case; does not block `FEAT-0008` closure or normal operation.

## Handoff

- **Verdict:** PASS (`STEP 60A`–`STEP 60D` verified; `cargo fmt`, `clippy -D warnings`, `cargo test --workspace`, `scripts/check-neutral.sh`, and `rktb audit --strict` green).
- **Active Nebulous stage:** `production` (no stage transition executed; `v0.2.0` already tagged).
- **Closed items:** `FEAT-0008` (`74fda93`), `FEAT-0009` (`db82007`); `.rocket/` synced via `rktb pull`.
- **Filed items (`next-phase`):** none.
- **Filed items (`backlog`):**
  - `BUG-0069` (`low`, `backend_core`, `pending`): validate existing target `phase.toml` via `read_phase` during MCP `move_item_stage` `dry_run: true` (`crates/backend_core/src/mcp/mod.rs:1784-1791`).
- **Deferred steps to re-split:** none (earlier `60A`–`60C` deferrals resolved via restage `24fdd3e`).
- **Decisions for operator:**
  - Decide whether to advance `production -> post_production` (`neb stage post_production --complete-previous`) for post-`v0.2.0` verification/maintenance or stay in `production` for a `v0.3.0` feature phase (also optionally update `.rocket/components/backend_core.md:7` from `24-tool` to `27-tool`).
