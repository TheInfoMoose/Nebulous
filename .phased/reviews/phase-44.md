# Phase 44 review

Range: `a8ad3d9a4eb742a5b6c75af3b2a9c5ecfd84dc0f..732bc20364c32ac339e8f6e7792b7083a80ca513`

## Independent pass

Changed non-tracker files reviewed in full: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `README.md`, `docs/ARCHITECTURE.md`, `docs/USAGE.md`, `.rocket/components/docs.md`.

Verified clean against code and tooling:
- `Cargo.toml` and `Cargo.lock` bumped cleanly to `0.2.1`; `scripts/release-check.sh v0.2.1` and `scripts/check-neutral.sh` both pass.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all exit `0`.
- `neb mcp --root .` JSON-RPC 2.0 `initialize` smoke test documented in `README.md` and `docs/USAGE.md` returns `protocolVersion: "2025-11-25"` and `serverInfo.version: "0.2.1"` with exit `0`.
- Every `CHANGELOG.md` `[0.2.1]` entry matches `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.github/workflows/security.yml`, `.github/workflows/release.yml`, `scripts/bump-version.sh`, and `crates/nebulous_cli/Cargo.toml`.
- All 27 MCP tool names and suite counts in `docs/USAGE.md` match `McpServer::tools_list()` (`crates/backend_core/src/mcp/mod.rs:573-947`); CLI commands, flags, aliases, and examples in `README.md` and `docs/USAGE.md` match `crates/nebulous_cli/src/args.rs` and `scripts/install.sh`.
- All `docs/ARCHITECTURE.md` edits (`error`, `SecureStorage` without `O_NOFOLLOW`, `compat` schema versions, `set_active_phase_with_options`/`ActivePhaseChange`/`close_item_reporting`, `is_atomic_temp_file`, `CreateModalState`/`CloseModalState`/`MoveModalState`/`ActiveModal`) match the implementation.
- No sensitive data (internal paths, private IPs, credentials, emails) found in any changed file.

### Findings

1. **`docs/USAGE.md:647,671` (and `crates/backend_core/src/mcp/mod.rs:752,1842-1886`, `crates/backend_core/src/ingestion/mod.rs:517`)** — `new defect` (doc table) / `old bug` (MCP handler & schema)
   - **Trigger:** Calling the `ingest_project_directory` MCP tool with its default `dry_run: true` (either with no write flags or with `write_manifests`/`promote_all`/`promote_phase_id` set).
   - **Effect:** `docs/USAGE.md:647` states that tools marked `dry_run: true` "preview changes without writing to `.tracker/` or contacting Git remotes until called with `dry_run: false`", and line 671 lists `ingest_project_directory` as `dry_run: true`. In reality, `tool_ingest_project_directory` (`crates/backend_core/src/mcp/mod.rs:1842-1886`) always invokes `storage.ingest_project_directory(opts)`, which unconditionally writes `[components]` to `.tracker/project.toml` (`crates/backend_core/src/ingestion/mod.rs:517`). Under `dry_run: true`, only `nebulous.component.toml` writes and scope promotions are suppressed. (`crates/backend_core/src/mcp/mod.rs:752` has the same pre-existing discrepancy: `"A scan with no write flags never writes."`)

2. **`README.md:273` and `docs/USAGE.md:533`** — `new defect` (extended `old bug`)
   - **Trigger:** Pressing `h` / `l` or `←` / `→` while a TUI modal (`Create`, `Close`, or `Move`) is open.
   - **Effect:** Both docs state that `` `Tab` / `Shift+Tab`, `h` / `l`, or `←` / `→` `` "Cycle pane focus (`Scopes` / `Items` / `Details`) or modal fields". In `crates/nebulous_cli/src/tui/state.rs:988-1209`, only `Tab` / `Shift+Tab` (and `↑` / `↓`) cycle modal fields; `←` / `→` cycle selector values (`Severity`, `Stage`, `Scope`, `Mode`), and `h` / `l` insert characters into text inputs (or select High/Low severity). Phase 44 added `or ← / →` to the pre-existing `h / l` phrasing, extending the modal-field inaccuracy to arrow keys.

3. **`docs/ARCHITECTURE.md:75`** — `old bug`
   - **Trigger:** Checking which MCP tools resolve `orrery.step_title` to an item ID.
   - **Effect:** Line 75 claims "Orrery step-context (`orrery.step_title`) resolution on `plan_import`, `update_item_status`, and `close_item_with_fix`." In `crates/backend_core/src/mcp/mod.rs:799,1013-1014,1443-1497,3198-3221`, only `update_item_status` and `close_item_with_fix` resolve `orrery.step_title`; `plan_import` accepts and ignores the `orrery` object like every other tool.

### Not checked
- Live GitHub Actions execution (`ci.yml`, `security.yml`, `release.yml`), live `.mcpb` packing, and MCP Registry publishing (offline sandbox).
- Live `cargo deny` advisory DB fetch (offline sandbox).
- Interactive TTY rendering on physical terminal emulators (covered only by headless `ratatui` tests in `cargo test --workspace`).
- Unstaged/untracked working-tree files outside `a8ad3d9a..HEAD`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification
- **STEP 62A (`TASK-0221`, `fb5f22a`) — `README.md`:** All `.phased/interfaces/phase-44.md` §1/§2 requirements met (canonical `TheInfoMoose/Nebulous` CI/Security/Release badges, `docs/` + `CHANGELOG.md` navigation index, single-unit bash blocks verified with zero multi-command blocks, explicit starting points/`$PATH`/post-install & MCP `initialize` validation steps, unmistakable placeholders, TUI key updates). *Gap:* Finding #2 (`README.md:273` extended the pre-existing `... or modal fields` wording to `←`/`→`).
- **STEP 62B (`TASK-0222`, `966227b`) — `docs/USAGE.md`:** All §1/§3 requirements met (zero `Retro Amber` / palette-headline framing, single-unit bash blocks verified with zero multi-command blocks, starting points/transitions/validation steps, explicit placeholders, all live CLI flags, TUI key table updated, complete 27-tool MCP reference across all 4 suites + preserved subsections). *Gaps:* Finding #1 (`docs/USAGE.md:647,671` states `dry_run: true` tools never write to `.tracker/` and classifies `ingest_project_directory` under `dry_run: true`, contradicting `mcp/mod.rs:1886` / `ingestion/mod.rs:517`) and Finding #2 (`docs/USAGE.md:533` same modal-field inaccuracy).
- **STEP 62C (`TASK-0223`, `3fe9920`) — `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `.rocket/components/docs.md`:** All §4.1–§4.3 requirements met (all 6 `docs/ARCHITECTURE.md` parity fixes applied cleanly, `.rocket/components/docs.md` line 5 updated, `CHANGELOG.md` `[Unreleased]` backfilled with all post-`v0.2.0` security fixes and Phase 43 hardening while preserving `[0.2.0]`/`[0.1.0]`). *Pre-existing note:* Finding #3 (`docs/ARCHITECTURE.md:75`, untouched by Phase 44).
- **STEP 62D (`TASK-0224`, `0cfc7d4`) — `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`:** All §5 requirements met (`Cargo.toml` and only `backend_core`/`nebulous_cli` in `Cargo.lock` bumped to `0.2.1`, `CHANGELOG.md` stamped `## [0.2.1] - 2026-12-28` under empty `## [Unreleased]`, `mcpb/manifest.json` and `server.json` preserved at `"0.0.0"`, `scripts/release-check.sh v0.2.1`, `scripts/check-neutral.sh`, `Base gate`, and offline `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` all exit `0`).
- **Deferrals & amendments:** None. All 4 steps (`STEP 62A`–`STEP 62D`) passed first try and closed `TASK-0221`–`TASK-0224`.
- **Uncommitted phase deliverables:** None. (`git status --short` shows only unrelated workspace/harness files outside Phase 44 `ALLOWED_FILES`.)

### Nebulous lifecycle stage check
- `neb stage --json`: `active_phase = "post_production"` (`in_progress`, 17/20 completed; `production` is `completed`; `backlog` is `planned`).
- Plan header `**Nebulous stage:** post_production` and `### Future phases` (`Post-Phase 44 [USER] Release & Verification (v0.2.1)` stays in `post_production`; return to `production` only when opening a new minor/major feature cycle such as `v0.3.0`).
- Latest git tag: `v0.2.0` (`v0.2.1` prepared for user PR merge + tag).
- **Result:** Aligned. No lifecycle stage transition is needed.

### Rocket Bench hierarchy check
- `.rocket/components/docs.md` changed in `STEP 62C`.
- `rktb --path /srv/devshare/Nebulous audit --strict` exited `0` (`No audit findings.` — zero `[ERROR]`, zero `[WARN] HierarchyDrift`).
- `rktb --path /srv/devshare/Nebulous pull` will run post-approval to sync `.rocket/components/docs.toml` step counts.

### Origin mapping (Independent pass findings)
1. **Finding #1 (`docs/USAGE.md:647,671` + `crates/backend_core/src/mcp/mod.rs:752,1842-1886`):** `coder` + `plan` (new doc overstatement in §3.5 table/intro) backed by `pre-existing` MCP handler/schema bug.
2. **Finding #2 (`README.md:273`, `docs/USAGE.md:533`):** `plan` + `coder` (extended pre-existing modal-field wording when adding `←`/`→`).
3. **Finding #3 (`docs/ARCHITECTURE.md:75`):** `pre-existing` (untouched line; outside §4.1's 6 targeted parity items).

## Finding Triage Cards

### Card 1 — MCP `ingest_project_directory` writes `.tracker/project.toml` under `dry_run: true` (contradicts `docs/USAGE.md` & tool schema)
- **Class:** `new defect` (`docs/USAGE.md:647,671`) / `old bug` (`crates/backend_core/src/mcp/mod.rs:752,1842-1886`)
- **Origin:** `coder` / `plan` (docs) + `pre-existing` (MCP handler & schema)
- **Location:** `.rocket/` components `backend_core` (`crates/backend_core/src/mcp/mod.rs:752,1842-1886`, `crates/backend_core/src/ingestion/mod.rs:517`) and `docs` (`docs/USAGE.md:647,671`)
- **Impact:** Runtime (medium) — calling `ingest_project_directory` with default `dry_run: true` unexpectedly writes `[components]` to `.tracker/project.toml` despite both `docs/USAGE.md:647,671` and `mcp/mod.rs:752` claiming no writes occur under `dry_run: true` / plain scan.
- **Fix sketch:** Add a `dry_run` / read-only mode to `IngestionOptions` (skipping `write_project` when `parsed.dry_run` is `true` in `tool_ingest_project_directory`) with a regression test asserting `.tracker/project.toml` is byte-identical on `dry_run: true`, or explicitly document `.tracker/project.toml` writes in `docs/USAGE.md` and `mcp/mod.rs`. Blast radius: 2–3 files (`ingestion/mod.rs`, `mcp/mod.rs`, `tests/mcp_protocol.rs`, optionally `docs/USAGE.md`).
- **Recommended disposition:** `[backlog]` (severity `medium`) — pre-existing MCP behavior; does not block cutting `v0.2.1` now and pairs cleanly with existing `backlog` item `BUG-0069` (MCP `dry_run` edge case).

### Card 2 — TUI keybinding docs claim `h / l` and `← / →` cycle modal fields
- **Class:** `new defect` (extended `old bug`)
- **Origin:** `plan` + `coder`
- **Location:** `.rocket/` component `docs` (`README.md:273`, `docs/USAGE.md:533`; code ref `crates/nebulous_cli/src/tui/state.rs:861-866,988-1209`)
- **Impact:** Runtime UX/docs (low) — inside TUI modals, `Tab`/`Shift+Tab` (and `↑`/`↓`) cycle fields, `←`/`→` cycle selector values (`Severity`/`Stage`/`Scope`/`Mode`), and `h`/`l` type literal text characters (or set High/Low severity).
- **Fix sketch:** Split pane focus (`Tab` / `Shift+Tab`, `h` / `l`, or `←` / `→`) from modal field cycling (`Tab` / `Shift+Tab` or `↑` / `↓`; `←` / `→` for selector values) in `README.md:273` and `docs/USAGE.md:533`. Blast radius: 2 doc files (`README.md`, `docs/USAGE.md`).
- **Recommended disposition:** `[backlog]` (severity `low`) — minor wording inaccuracy; not worth delaying `v0.2.1`.

### Card 3 — `docs/ARCHITECTURE.md` lists `plan_import` as resolving `orrery.step_title`
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/` component `docs` (`docs/ARCHITECTURE.md:75`; code ref `crates/backend_core/src/mcp/mod.rs:799,1013-1014,1443-1497,3198-3221`)
- **Impact:** Docs accuracy (low) — `plan_import` accepts and ignores `orrery` like all other non-step-resolving tools; only `update_item_status` and `close_item_with_fix` resolve `orrery.step_title` (already accurate in `docs/USAGE.md:719-723`).
- **Fix sketch:** Remove `plan_import` from the `orrery.step_title` resolution list at `docs/ARCHITECTURE.md:75` (noting all tools accept/ignore `orrery`). Blast radius: 1 line (`docs/ARCHITECTURE.md:75`).
- **Recommended disposition:** `[backlog]` (severity `low`) — pre-existing low-severity drift; group with Card 2 in a future docs maintenance pass.

## Handoff

- **Verdict:** PASS WITH MINOR FINDINGS (`STEP 62A`–`62D` / `TASK-0221`–`0224` all closed; `0.2.1` stamped and verified).
- **Nebulous stage:** `post_production` (no stage transition executed; stay in `post_production` through `v0.2.1` release and patch follow-ups; return to `production` only for a new minor/major feature cycle).
- **Filed `next-phase` items:** None.
- **Filed `backlog` items (all `pending`):**
  - `BUG-0070` (`medium`, `backend_core`): MCP `ingest_project_directory` writes `.tracker/project.toml` under `dry_run: true` (contradicts `docs/USAGE.md:647,671` and `mcp/mod.rs:752`).
  - `BUG-0071` (`low`, `docs`): TUI keybinding docs (`README.md:273`, `docs/USAGE.md:533`) claim `h`/`l` and `←`/`→` cycle modal fields.
  - `BUG-0072` (`low`, `docs`): `docs/ARCHITECTURE.md:75` lists `plan_import` as resolving `orrery.step_title`.
- **Deferred steps to re-split:** None.
- **Rocket Bench sync:** `rktb pull` synced `.rocket/components/docs.toml` (`STEPS-docs` -> 11 completed); `rktb audit --strict` reports zero findings.
- **Next user action:** Execute Post-Phase 44 `[USER]` Release & Verification (`v0.2.1` PR merge to `main`, CI/security check, tag `v0.2.1`, inspect `.mcpb` `TASK-0107`, approve `publish-registry`, verify MCP Registry `TASK-0108`).
