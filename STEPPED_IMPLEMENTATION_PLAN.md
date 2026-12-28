# Nebulous Project Plan

Nebulous is a Git-backed, CLI/TUI-first and MCP-enabled project, bug, and task tracker (`crates/backend_core` + `crates/nebulous_cli`). Completed Phases 1–24 and partial Phase 25 (`STEP 43A–43B`) history is archived in [archive/STEPPED_IMPLEMENTATION_PLAN_phases_1_24.md](archive/STEPPED_IMPLEMENTATION_PLAN_phases_1_24.md).

---

## Step Execution Roadmap

**Workflow:** phased

**Nebulous stage:** `post_production`

**Base gate:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`

**Forbidden paths:** `/srv/devshare/NovOS`

**Planning files:** `docs/codebase-audit-report.md`, `archive/STEPPED_IMPLEMENTATION_PLAN_phases_1_24.md`

**How to read this:** work goes strictly top to bottom through **Up Next**, one step at a time. The **#** column is the only order. Step IDs are kept because commits and notes cite them. A step whose "Waits on" names an Open Question or a **[USER]** action doesn't start until that's resolved. `neb plan import` reads the **Up Next** and **Completed** tables, so keep their columns as they are.

**Who runs what (phased workflow):**
- **`Neon High` (`gemini-4-neon-high`, fresh session each) for `/project-plan`, `/phase-plan`, `/phase-review`, `/phase-issue`:** direction, contract steps (no pre-written code), independent blind code-first phase review, and mid-phase unblocking (`Carbon Medium`/`Carbon High` flagged only for complex steps, architectural escalations, or `--profile high-assurance`).
- **Orrery TUI / `phased-conductor`:** `Hydrogen` performs mechanical intra-phase step dispatch and checklist validation; `Neon Medium` implements routine `/goal` steps (escalating to `Neon High` via `--high` on `/boost` or Strike-1 retry). Hooks gate, commit, and defer. Nothing failing is committed.
- **`Neon`** never commits, never edits this file or the forbidden paths, and files bugs and scope lapses as **pending** neb items.
- **Repeated failures** or a scope lapse defer the step. A step whose PRE_GATE then fails is deferred without running. Too many deferrals (`max(2, ceil(steps/3))`) stop the phase.

**Phase goal (Phase 44):** Align `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `.rocket/components/docs.md`, and `CHANGELOG.md` with documentation standards (`documentation-policy.md`) and live workspace parity, backfill `CHANGELOG.md` `[Unreleased]` with post-`v0.2.0` security fixes (`RUSTSEC-2026-0706`, `pin-project-lite`, `deny.toml`) and Phase 43 changes, and bump the workspace to `0.2.1` verified by `scripts/release-check.sh v0.2.1`, `Base gate`, and `cargo deny` (`STEP 62A`–`STEP 62D`).

**Side findings, bugs and scope lapses** become **pending neb items**, reviewed once at phase end. Every Up Next row has a neb task (`source_ref` = step ID); commits start with `[<TASK-ID>](<scope>)`.

**Regression aversion policy (2026-11-25):** Every bug fix must ship with a dedicated regression test proving the failure before/after. Routine and high-risk work are split across separate phases; breaking API/protocol changes and large structural refactors stay out of bug-fix phases.

### Up Next

| # | Step | Command | Scope | Target Files | Waits on |
| :---: | :--- | :---: | :--- | :--- | :--- |
| 1 | **STEP 62A** | `/goal` | Align `README.md` with documentation standards (canonical `TheInfoMoose` CI/Security/Release badges, `docs/` + `CHANGELOG.md` navigation index, explicit starting points/`$PATH`/validation steps, single-unit code blocks, TUI key parity) | `README.md` | — |
| 2 | **STEP 62B** | `/goal` | Align `docs/USAGE.md` with documentation standards & live parity (remove palette-as-headline framing, single-unit blocks, transitions/validation steps, explicit placeholders, full CLI flags, TUI keys, and 27-tool MCP reference) | `docs/USAGE.md` | — |
| 3 | **STEP 62C** | `/goal` | Reconcile `docs/ARCHITECTURE.md` & `.rocket/components/docs.md` code parity and backfill `CHANGELOG.md` `[Unreleased]` with post-`v0.2.0` security fixes (`RUSTSEC-2026-0706`) and Phase 43 hardening | `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `.rocket/components/docs.md` | — |
| 4 | **STEP 62D** | `/goal` | Bump workspace to `0.2.1` via `scripts/bump-version.sh 0.2.1` and verify `scripts/release-check.sh v0.2.1`, `Base gate`, `--locked` checks, neutrality, and `cargo deny` | `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` | `STEP 62A, STEP 62B, STEP 62C` |

### Completed

Rows 1–12 are recorded from git history; their `POST_GATE`s weren't re-run when this table was added.

| Step ID | Status | Command | Scope | Target Files |
| :--- | :---: | :---: | :--- | :--- |
| **STEP 1–7** | **COMPLETED** (`513a0ab`, `97e6c36`) | — | Archive COSMIC GUI, 3-stage lifecycle, assist, CLI shortcuts, amber TUI, watcher, CI | `archive/`, `crates/backend_core/`, `crates/nebulous_cli/`, `.github/workflows/ci.yml` |
| **STEP 8** | **COMPLETED** (`c21238c`) | — | Supply-chain remediation, advisory gate | `Cargo.toml`, `Cargo.lock`, `deny.toml` |
| **STEP 9** | **COMPLETED** (`ccd2032`) | — | Release workflow ships `neb` only | `.github/workflows/release.yml` |
| **STEP 10** | **COMPLETED** (`0d44ea7`) | — | Git operation safety | `crates/backend_core/src/git_sync/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/src/mcp/mod.rs` |
| **STEP 11** | **COMPLETED** (`5917e22`) | — | Credential hygiene | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/crypto/mod.rs`, `crates/nebulous_cli/src/args.rs` |
| **STEP 12** | **COMPLETED** (`75d3815`) | — | Path containment, identifier allow-list, durable atomic writes | `crates/backend_core/src/storage/`, `crates/backend_core/src/ingestion/mod.rs` |
| **STEP 13A** | **COMPLETED** (`51d7dbc`) | `/boost` | `with_write_lock`: reentrant fd-lock on `.tracker/.lock`, timeout (Gemini; validate-step PASS) | `crates/backend_core/Cargo.toml`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/error.rs`, `Cargo.lock` |
| **STEP 13B** | **COMPLETED** (`ef0bb57`) | `/goal` | Lock every lifecycle + timer mutation; new item dir fails on AlreadyExists (Gemini; validate-step PASS) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/src/workflow/timer.rs`, `crates/backend_core/src/storage/mod.rs` |
| **STEP 13C** | **COMPLETED** (`f06eafa`) | `/goal` | Lock reconcile + ID allocation; concurrency test (Gemini; validate-step PASS) | `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/src/storage/id.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 15A** | **COMPLETED** (`c35acb7`) | `/goal` | `storage/compat.rs`: schema check, unknown-key merge, stamp, migrate hook (Gemini; validate-step PASS) | `crates/backend_core/src/storage/compat.rs` (NEW), `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/error.rs` |
| **STEP 15B** | **COMPLETED** (`6535c47`) | `/boost` | Versioned reads/writes for all 4 tiers; per-type item schema; toml `preserve_order` (Gemini; validate-step PASS; merge defect fixed by 15E) | `Cargo.toml`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/models/item.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 15E** | **COMPLETED** (`1357aba`) | `/boost` | Fix 15B: merge only truly unknown keys (Gemini; validate-step PASS) | `crates/backend_core/src/storage/compat.rs`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 15C** | **COMPLETED** (`13a8a1e`) | `/goal` | Reconcile skips too-new items and reports them (Gemini; validate-step PASS) | `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 15D** | **COMPLETED** (`fb2966d`) | `/goal` | `project add` scaffolds the 3 canonical stages; `--no-use` (Gemini; validate-step PASS) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 25A** | **COMPLETED** (`80ea914`) | `/goal` | Release module skeleton: exit codes, JSON envelope (Gemini; validate-step PASS) | `crates/backend_core/src/release/mod.rs` (NEW), `crates/backend_core/src/lib.rs` |
| **STEP 25B** | **COMPLETED** (`5014dd4`) | `/goal` | Debian version ordering + dpkg-verified case table (Gemini; validate-step PASS; 75 cases re-checked with dpkg) | `crates/backend_core/src/release/debver.rs` (NEW), `crates/backend_core/src/release/testdata/debver_cases.txt` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25C** | **COMPLETED** (`b2ffedd`) | `/goal` | ReleasePaths + config.toml, unrelaxable forward-only policy and agent markers (Gemini; validate-step PASS) | `crates/backend_core/src/release/config.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25D** | **COMPLETED** (`6529c58`) | `/goal` | User-only gate: tty, agent markers, confirmation word (Gemini + 1 correction for a spec defect: env::var → var_os; validate-step PASS) | `crates/backend_core/src/release/gate.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25E** | **COMPLETED** (`faca60f`) | `/goal` | dpkg status / os-release parsers, inventory types (Gemini; validate-step PASS) | `crates/backend_core/src/release/inventory.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25F** | **COMPLETED** (`d5d3d82`) | `/goal` | Extracted-root helpers: confined symlink resolution, sha256, workspace crate versions, custom binary scan (Gemini; validate-step PASS) | `crates/backend_core/src/release/rootfs.rs` (NEW), `crates/backend_core/src/release/mod.rs`, `crates/backend_core/Cargo.toml` |
| **STEP 25G** | **COMPLETED** (`8a614c8`) | `/goal` | `inventory_from_root`: os-release, dpkg, live-boot + COSMIC synthetic packages, Calamares, boot (Gemini; validate-step PASS) | `crates/backend_core/src/release/rootfs.rs`, `crates/backend_core/Cargo.toml` |
| **STEP 25H** | **COMPLETED** (`1f9358e`) | `/boost` | `extract_iso_inventory`: unprivileged xorriso + unsquashfs into a self-deleting temp dir; tempfile moved to [dependencies] (Gemini; validate-step PASS; ignored round-trip test also passed) | `crates/backend_core/src/release/iso.rs` (NEW), `crates/backend_core/src/release/mod.rs`, `crates/backend_core/Cargo.toml` |
| **STEP 25I** | **COMPLETED** (`49e6b28`) | `/goal` | Golden v2 model (`Golden`, `GoldenComponent`, `Origin`), v1/v2 reader, deterministic atomic writer returning sha256 (Gemini; validate-step PASS) | `crates/backend_core/src/release/golden.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 27A** | **COMPLETED** (`1edb895`) | `/goal` | `InstalledPackage.depends` + `parse_depends` from dpkg `Depends:`, for kernel-line membership (Gemini; validate-step PASS) | `crates/backend_core/src/release/inventory.rs`, `crates/backend_core/src/release/rootfs.rs` |
| **STEP 25J** | **COMPLETED** (`aa89910`) | `/boost` | `group_components` (kernel lines via Depends, source grouping), ABI rename, placeholder-aware `find_match`, `binary_changes` (Gemini; validate-step PASS) | `crates/backend_core/src/release/component.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25K** | **COMPLETED** (`fd2dae3`) | `/boost` | `approvals.toml` read/append with version-scoped `covers`; `evaluate_against_golden` by component, custom binaries, Calamares (Gemini; validate-step PASS) | `crates/backend_core/src/release/approvals.rs` (NEW), `crates/backend_core/src/release/variance.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25L** | **COMPLETED** (`d9b164b`) | `/boost` | `manifest.toml` model + reader; `verify_repo_invariants`: custom tools, Calamares, workspace crate versions, stage-script tokens (Gemini; validate-step PASS) | `crates/backend_core/src/release/manifest.rs` (NEW), `crates/backend_core/src/release/repo_invariants.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 27B** | **COMPLETED** (`1c49362`) | `/goal` | `evaluate_against_manifest` (os-release, packages, custom binaries + flags, Calamares), `evaluate_variance` (manifest + optional golden), shared live-binary index (Gemini; validate-step PASS) | `crates/backend_core/src/release/variance.rs` |
| **STEP 25M** | **COMPLETED** (`77030e5`) | `/goal` | Loop-state item model, Python-compatible error/diff fingerprints, `record_attempt` (warn + 3-strike lock), `guardrail_state`, `unlock`; diagnostics preserved (Gemini; validate-step PASS) | `crates/backend_core/src/release/loopstate.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25N** | **COMPLETED** (`7afc457`) | `/goal` | `Phase`, failure ledger with component-class-only `record_failure`; release record model, reader, no-overwrite writer, listing, snapshot/cache lookups (Gemini; validate-step PASS) | `crates/backend_core/src/release/ledger.rs` (NEW), `crates/backend_core/src/release/records.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 27C** | **COMPLETED** (`7fdba6c`) | `/boost` | Holds: one per component at golden (highest blocked version), all-last-good, pins-from-release, hold-file render (Gemini; validate-step PASS) | `crates/backend_core/src/release/holds.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25O** | **COMPLETED** (`81b283e`) | `/boost` | Candidate model, `build_candidate` (changed set, held_version_present, holds in force), `record_phase` order + identity checks, flake guard (Gemini; validate-step PASS; identity rule fixed by 27E) | `crates/backend_core/src/release/candidate.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 27D** | **COMPLETED** (`3216ebf`) | `/boost` | `IsoIdentity` (extra live layers, production squashfs sha256), `extract_iso`, `read_test_overlay_manifest` (Gemini; validate-step PASS incl. ignored round-trips) | `crates/backend_core/src/release/iso.rs` |
| **STEP 27E** | **COMPLETED** (`d359c70`) | `/boost` | Fix 25O: `build_candidate` refuses test ISOs, stores `squashfs_sha256`; VM phases tie through the overlay claim + guest measurement; `parse_verdict_overlay` (Gemini; validate-step PASS) | `crates/backend_core/src/release/candidate.rs` |
| **STEP 25P** | **COMPLETED** (`a5aa9a4`) | `/boost` | Promote: `prepare_promote` (production ISO, identity, phases, bisect, variance; golden, record, cleared holds) + `commit_promote` (record → golden → remove candidate, rollback) (Gemini; validate-step PASS) | `crates/backend_core/src/release/promote.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25Q** | **COMPLETED** (`49b8a90`) | `/boost` | Bisect: `bisect.toml` model + I/O, `start_bisect`, `next_round` (test set + hold file), `record_round` (literal halving, culprit, interaction, cap); ledger entries returned (Gemini; validate-step PASS) | `crates/backend_core/src/release/bisect.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25R** | **COMPLETED** (`34ae5d1`) | `/boost` | Import from .nebulous: `plan_import` (validate sources, golden v1 → v2 placeholders, config.toml from `[guardrails]`, verbatim manifest/approvals/items, Conflict if any destination exists) + `commit_import` (new files only, remove on failure); `config.rs` gains `pub validate_config` + `render_config` (Gemini; validate-step PASS) | `crates/backend_core/src/release/import.rs` (NEW), `crates/backend_core/src/release/mod.rs`, `crates/backend_core/src/release/config.rs` |
| **STEP 25S** | **COMPLETED** (`3cb452c`) | `/boost` | Status summary (`read_status`, `status_json`, `render_status_text`, §4.8 keys) + built-in self-test runner (14 §2.9 cases, embedded dpkg table, panic-safe) (Gemini; validate-step PASS) | `crates/backend_core/src/release/status.rs` (NEW), `crates/backend_core/src/release/selftest.rs` (NEW), `crates/backend_core/src/release/mod.rs` |
| **STEP 25T** | **COMPLETED** (`ef8b77b`) | `/goal` | `ReleaseCommand` (17 subcommands) + `BisectCommand` + `StageArg`/`PhaseArg`/`ResultArg`/`HoldFormat` with `From` into backend types; parse/refusal tests (Gemini; validate-step PASS) | `crates/nebulous_cli/src/args.rs` |
| **STEP 25U** | **COMPLETED** (`d147bf6`) | `/boost` | `neb release` plumbing (`ReleaseCtx`, `ReleaseRun`, `render`, `from_error`) + baseline handlers: self-test, status, holds, pins-from-release, extract-golden (refuses a test ISO), verify-variance, record-attempt, check-guardrail (Gemini; POST_GATE PASS; validate-step flagged the plan hash because Phase 11 was added mid-run by the user + another agent, accepted) | `crates/nebulous_cli/src/commands/release/mod.rs` (NEW), `crates/nebulous_cli/src/commands/release/baseline.rs` (NEW), `crates/nebulous_cli/src/commands/mod.rs` |
| **STEP 29B** | **COMPLETED** (`0f341ed`) | `/goal` | Remove the release CLI: `args.rs` + `commands/mod.rs` restored to `fb2966d`, `commands/release/` deleted (Gemini; validate-step PASS) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/commands/release/` (DEL) |
| **STEP 29C** | **COMPLETED** (`370c66f`) | `/goal` | Remove the release engine: `backend_core/src/release/` deleted (24 files); `lib.rs`, `backend_core/Cargo.toml`, `Cargo.lock` restored to `fb2966d`, so `crates/`, `Cargo.toml`, `Cargo.lock` equal `fb2966d` (Gemini; validate-step PASS) | `crates/backend_core/src/release/` (DEL), `crates/backend_core/src/lib.rs`, `crates/backend_core/Cargo.toml`, `Cargo.lock` |
| **STEP 29D** | **COMPLETED** (`41b48d2`) | `/goal` | Neutrality ratchet: `scripts/check-neutral.sh` (exact-count allowlist, 9 files / 182 lines) + CI step after checkout (Gemini; validate-step PASS) | `scripts/check-neutral.sh` (NEW), `.github/workflows/ci.yml` |
| **STEP 29E** | **COMPLETED** (`17e3e4d`) | `/goal` | Docs scrub: README + USAGE use a neutral "Orbit" example; both leave the allowlist; missing argument files fail (Gemini; validate-step PASS) | `README.md`, `docs/USAGE.md`, `scripts/check-neutral.sh` |
| **STEP 29F** | **COMPLETED** (`ec1a3d5`) | `/goal` | Backend source strings neutral: vault fixtures, MCP Suite 3 comments + tool descriptions, component doc comments; tool names/schemas/defaults unchanged (Gemini; validate-step PASS) | `crates/backend_core/src/lib.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/src/models/component.rs`, `scripts/check-neutral.sh` |
| **STEP 29G** | **COMPLETED** (`c68bf2a`) | `/goal` | Ingestion kernel heuristic drops `xanmod`; storage test data neutral via fixed sed script (sha256-pinned) (Gemini; validate-step PASS) | `crates/backend_core/src/ingestion/mod.rs`, `crates/backend_core/tests/storage_integration.rs`, `scripts/check-neutral.sh` |
| **STEP 29H** | **COMPLETED** (`55f72c7`) | `/goal` | CLI strings and test data neutral via fixed sed script (sha256-pinned); check-neutral allowlist empty (Gemini; validate-step PASS) | `crates/nebulous_cli/src/lib.rs`, `crates/nebulous_cli/tests/cli_integration.rs`, `scripts/check-neutral.sh` |
| **STEP 26A** | **COMPLETED** (`8c8d113`) | `/goal` | `IdScheme` setting (`[project] id_scheme`, default sequential, not serialized when sequential) + `format_hash_id` / `is_hash_item_id` / `HASH_ID_HEX_LEN` (Gemini; validate-step PASS) | `crates/backend_core/src/models/project.rs`, `crates/backend_core/src/models/item.rs`, `crates/backend_core/src/storage/mod.rs` |
| **STEP 26B** | **COMPLETED** (`ce5ef72`) | `/boost` | `allocate_next_id` hash branch + `allocate_hash_id` (OsRng, redraw all-digit/taken, 16-attempt cap; counters untouched) (Gemini; validate-step PASS) | `crates/backend_core/src/storage/id.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 26C** | **COMPLETED** (`5f84a65`) | `/goal` | `ItemStub.created_at` (default empty, not serialized when empty) + `chronological_cmp` (instant rank, then same-type number, then ID); id tie-break not total with hash + 5-digit IDs, fixed in 26D (Gemini; validate-step PASS) | `crates/backend_core/src/models/scope.rs`, `crates/backend_core/src/models/item.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 26D** | **COMPLETED** (`fad0602`) | `/goal` | Total-order `IdRank` tie-break in `chronological_cmp`; reconcile + lifecycle sort stubs with it, own comparators removed (Gemini; validate-step PASS) | `crates/backend_core/src/models/scope.rs`, `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 26E** | **COMPLETED** (`81954bd`) | `/goal` | `ReconcileReport.duplicate_ids` (all phases/scopes, parsed manifests only); `neb sync-index` warns in text + JSON (Gemini; validate-step PASS) | `crates/backend_core/src/storage/reconcile.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 26F** | **COMPLETED** (`bf5eff1`) | `/goal` | `git_pull_with_report` / `git_sync_with_report` (+ `GitPullOutcome` / `GitSyncOutcome`; old signatures kept as wrappers); `neb git pull` / `neb sync` warn + JSON `duplicate_ids`; shared `duplicate_id_warnings` (Gemini; validate-step PASS) | `crates/backend_core/src/git_sync/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 26G** | **COMPLETED** (`bfd515f`) | `/goal` | MCP `git_pull` / `git_sync` results gain `duplicate_ids` (via 26F `*_with_report`; `[]` for commit_only); descriptions get one sentence (Gemini; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 23A** | **COMPLETED** (`72aa885`) | `/goal` | Kind-aware helpers: `ItemType::{ALL, ordinal, from_prefix, label}`, `ProjectCounters::{get, get_mut, merge_max}`, `ScopeItems::{iter, count, insert, remove_id}`; `id_rank` uses `ordinal` (Gemini; validate-step PASS) | `crates/backend_core/src/models/item.rs`, `crates/backend_core/src/models/project.rs`, `crates/backend_core/src/models/scope.rs` |
| **STEP 23B** | **COMPLETED** (`6c5f2ec`) | `/goal` | Storage ID parsing, counter max/allocation and stub bucketing use the 23A helpers; reconcile sorts via `insert`; no behaviour change, tests unmodified (Gemini; validate-step PASS) | `crates/backend_core/src/storage/id.rs`, `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/src/storage/mod.rs` |
| **STEP 23C** | **COMPLETED** (`fe56597`) | `/goal` | Lifecycle, assist and metrics stub walks use `ScopeItems::iter`; `sync_parent_indexes_for_item` is `remove_id` + `insert`; bug-first ranking unchanged; tests unmodified (Gemini; validate-step PASS) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/src/workflow/metrics.rs` |
| **STEP 26H** | **COMPLETED** (`666ae5d`) | `/goal` | `cmp_item_ids` (IdRank total order) in scope.rs; assist's non-total `compare_item_ids` removed, 4 What's Next tie-breaks use it; exhaustive totality test (Gemini; validate-step PASS) | `crates/backend_core/src/models/scope.rs`, `crates/backend_core/src/workflow/assist.rs` |
| **STEP 23D** | **COMPLETED** (`16305dd`) | `/goal` | MCP + CLI scope listing `bugs_count` / `features_count` use `ScopeItems::count`; no output change (Gemini; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs` |
| **STEP 23E** | **COMPLETED** (`b5ff0a4`) | `/goal` | TUI scope totals, open counts and listing use `ScopeItems::iter`; capture title uses `ItemType::label`; crate-wide per-kind grep clean outside models (Gemini; validate-step PASS) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/render.rs` |
| **STEP 23F** | **COMPLETED** (`ab356f0`) | `/boost` | `ItemType::Task` (`TASK-XXXX`, schema v2, MAX 2), `task` counter (skipped when 0), `tasks` scope list; `is_hash_item_id` accepts TASK; storage_integration 6 approved line edits (Gemini; validate-step PASS) | `crates/backend_core/src/models/item.rs`, `crates/backend_core/src/models/project.rs`, `crates/backend_core/src/models/scope.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 23G** | **COMPLETED** (`54f351f`) | `/goal` | Storage integration tests: tasks allocate TASK-0001 alongside bugs/features, reconcile restores the task counter, concurrent mixed-type creators get 150 unique IDs; additions-only (Gemini; validate-step PASS) | `crates/backend_core/tests/storage_integration.rs` |
| **STEP 23H** | **COMPLETED** (`09ceebf`) | `/goal` | `neb task` (alias `chore`), TASKS column + `tasks_count` in scope list, TASK-XXXX in ID doc examples; CLI test incl. approved `tasks_count` assertion and stricter gate (Gemini; validate-step PASS) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 23I** | **COMPLETED** (`0f454ee`) | `/goal` | TUI `t` opens task capture (NEW TASK CAPTURE); footer + 3 empty-state hints list `[t]`; approved headless TUI test and stricter gate (Gemini; validate-step PASS) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 23J** | **COMPLETED** (`d00798c`) | `/goal` | MCP `create_item` / `list_items` text names `task`; `list_crate_boundaries` gains `tasks_count`; TASK-0001 in ID examples and commit-policy error; approved MCP test and stricter gate (Gemini; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 23K** | **COMPLETED** (`5090aef`) | `/goal` | `ItemMetadata::new` (default status/severity, both timestamps); `create_item` uses `..ItemMetadata::new`; 2 inline tests; approved stricter gate (Gemini; validate-step PASS) | `crates/backend_core/src/models/item.rs`, `crates/backend_core/src/workflow/lifecycle.rs` |
| **STEP 23L** | **COMPLETED** (`b376420`) | `/goal` | The five integration-test `ItemMetadata` literals use `..ItemMetadata::new`, keeping only non-default fields; values unchanged (Gemini; validate-step PASS) | `crates/backend_core/tests/storage_integration.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 24A** | **COMPLETED** (`b505013`) | `/goal` | `ItemMetadata.source_ref: Option<String>` (skipped when None), `new()` sets None; 2 inline TOML tests; approved stricter gate (Gemini; validate-step PASS) | `crates/backend_core/src/models/item.rs` |
| **STEP 24B** | **COMPLETED** (`6355a69`) | `/goal` | Pure `planning::parse_roadmap` → `PlanStep`; approved gap picks G1–G8 (header-name columns, `\|` escapes, strict row/heading errors); 6 inline tests; stricter gate. Validator swapped to the hybrid-workflow skill copy mid-step (user-confirmed) (Gemini; diff + gate PASS) | `crates/backend_core/src/planning/mod.rs`, `crates/backend_core/src/lib.rs` |
| **STEP 24G** | **COMPLETED** (`2b8954d`) | `/goal` | CLI, TUI and 2 MCP `CreateItemInput` literals use `..CreateItemInput::new`; no behaviour change (Gemini; validate-step PASS) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/tui/state.rs`, `crates/backend_core/src/mcp/mod.rs` |
| **STEP 24H** | **COMPLETED** (`ca8ae95`) | `/goal` | `CreateItemInput.source_ref` + `with_source_ref`; `create_item` writes it in the same `item.toml` write; bug/feature helpers use `..CreateItemInput::new` (Gemini; validate-step PASS) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 24C** | **COMPLETED** (`ffffbf0`) | `/boost` | `planning::import_plan` upserts tasks by `source_ref` (atomic via 24H); D1–D8 as approved; dry run takes no lock; Gemini-added input pre-check kept (user, 2026-11-14) (Gemini; validate-step PASS) | `crates/backend_core/src/planning/import.rs`, `crates/backend_core/src/planning/mod.rs`, `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/tests/plan_import.rs` |
| **STEP 24D** | **COMPLETED** (`13d314d`) | `/goal` | `neb plan import <PATH> [--phase] [--write]` (dry run default); CREATE/RETITLE/CLOSE lines, UNCHANGED count, footer; `--json` ImportReport; G1–G6 + stricter gate approved (Gemini; validate-step PASS) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 24F** | **COMPLETED** (`094182e`) | `/goal` | MCP `plan_import {path, phase?, dry_run = true}` (path contained to project root, unknown args rejected); 4 MCP tests; G1–G4 + stricter gate approved (Gemini; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/plan_import.rs` |
| **STEP 24E** | **COMPLETED** (`495c5de`) | `/goal` | USAGE: `neb task`/`chore` + type guidance, §6 Plan Import, §7 Item IDs, `t` key row, MCP `plan_import`; README Quick Start lines (Gemini; 1 correction: output-order wording; validate-step PASS) | `docs/USAGE.md`, `README.md` |
| **[USER] SEED** | **COMPLETED** (2026-11-15) | — | Seeded both trackers with `neb plan import --write`: Nebulous 83 tasks (8 open, 75 closed, TASK-0001…0083); NovOS 64 (14 open, 50 closed, hash IDs). Re-runs report UNCHANGED (user) | `.tracker/` (Nebulous), `.tracker/` (NovOS) |
| **STEP 14A** | **COMPLETED** (`dd4ce08`) | `/goal` | One `tool_handler` name→fn table for `call_tool` and `is_known_tool`; duplicate list removed; 2 inline tests (Gemini; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs` |
| **STEP 14B** | **COMPLETED** (`ba47e0f`) | `/goal` | MCP stdio framing capped at 8 MiB, `Content-Length` in any header position, bad frames → `-32600` and keep serving; 5 tests in new `mcp_protocol.rs` (Gemini; strike 1 corrected; validate-step PASS) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` (NEW) |
| **STEP 14C** | **COMPLETED** (`04a206b`) | `/goal` | JSON-RPC: id-less requests get no reply and aren't run; `parse_request` keeps a string/number `id` on `-32600`, requires `jsonrpc` `"2.0"`; 7 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 14D** | **COMPLETED** (`d8236bc`) | `/goal` | `initialize` negotiates `protocolVersion` from `SUPPORTED_MCP_PROTOCOL_VERSIONS`; unknown or missing → `2025-06-18` (new default); 3 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 14E** | **COMPLETED** (`d4d7815`) | `/goal` | `tools/call` result is only `content` + `structuredContent` + `isError` (success and error); 20 CLI reads moved to `structuredContent`, key sets pinned (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 14F** | **COMPLETED** (`38744c8`) | `/goal` | `list_projects` read-only (no auto-register on an empty registry); dead `register_in_registry` removed; 2 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 14G** | **COMPLETED** (`7300eb5`) | `/boost` | `dry_run` (default true) on `git_pull` / `git_push` / `git_sync`; 1 new test, existing MCP git test opts out (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 14H** | **COMPLETED** (`6dea9ee`) | `/boost` | `dry_run` (default true) on `rollback_to_pinned_release`, writing `ingest_project_directory`, `switch_project`; 3 new tests, existing CLI MCP tests opt out (Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 14I** | **COMPLETED** (`2aa4867`) | `/goal` | Bounded agent context: `desc.md` 16 KiB, scope description / fix summaries 1 KiB, fenced untrusted text, control chars stripped; 3 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/agent_context/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 16A** | **COMPLETED** (`bdaf510`) | `/goal` | Write-lock-scoped `project.toml` cache; `create_item` ≤2 disk reads; 3 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/storage/mod.rs` |
| **STEP 16B** | **COMPLETED** (`dd16e2a`) | `/goal` | One index load per What's Next (`infer_scope_with_index`); `scan_max_counters` scans each phase once; 2 tests. Spec item 3 dropped (my spec error, Gemini halted correctly); passed on correction | `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/src/storage/id.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 17A** | **COMPLETED** (`e04c79b`) | `/boost` | Watcher: rescan/Other/errors trigger full reconcile; reconcile errors surfaced; join worker on drop; 2 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/tests/watcher_integration.rs` (NEW) |
| **STEP 17B** | **COMPLETED** (`2391979`) | `/goal` | Reconcile skips + reports malformed `item.toml` (`skipped_malformed`); 1 test (Gemini; validate-step PASS first try) | `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 17C** | **COMPLETED** (`7970fdc`) | `/goal` | Watcher echo suppression by content hash (1000ms window removed); 1 test (Gemini; validate-step PASS first try) | `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/tests/watcher_integration.rs` |
| **STEP 17D** | **COMPLETED** (`05710ad`) | `/goal` | TUI live reload via `TrackerWatcher`; reconcile errors in status bar; wall-clock timer minutes; 1 test (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/tui/mod.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 18A** | **COMPLETED** (`0c57ef6`) | `/goal` | Idempotent timer stop (`effort.last_timer_session`) + parent index sync on stop; 2 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/models/item.rs`, `crates/backend_core/src/workflow/timer.rs`, `crates/backend_core/src/workflow/lifecycle.rs`, tests |
| **STEP 18B** | **COMPLETED** (`7b66f0e`) | `/goal` | Corrupt `.timer.toml` quarantined to `.bak` and read as no timer; orphan stop quarantines + returns NotFound; 2 tests (Gemini; validate-step PASS first try) | `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/workflow/timer.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 18C** | **COMPLETED** (`e2be59f`) | `/goal` | `metrics.max_session_minutes` (default 480, 0 = off) caps one stop; `capped_from` in result + JSON; CLI warning; 1 test (Gemini; validate-step PASS first try) | `crates/backend_core/src/models/project.rs`, `crates/backend_core/src/workflow/timer.rs`, `crates/nebulous_cli/src/commands/mod.rs`, tests |
| **STEP 19A** | **COMPLETED** (`aa28130`) | `/boost` | `resolve_start_target` + `start_work_item(.., cwd)` → `StartedWork { .., stopped_previous }`; CLI/TUI report switched timer; 1 new test (Gemini; validate-step PASS first try) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/tui/state.rs`, tests |
| **STEP 19B** | **COMPLETED** (`1e3b561`) | `/goal` | `neb start --dry-run` (text + JSON, no lock/writes); start/move/done zero-ID help reworded; 2 tests (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/lib.rs`, tests |
| **STEP 19C** | **COMPLETED** (`ff88902`) | `/goal` | Recurring + stagnant recommendations filtered to `active_phase_id`; 1 test (Gemini; validate-step PASS first try) | `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 21A** | **COMPLETED** (`e58462d`) | `/goal` | `restore_terminal()` shared by cleanup guard + panic hook set in `run_tui` (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/tui/mod.rs` |
| **STEP 21B** | **COMPLETED** (`a269355`) | `/goal` | `TuiApp.index` + `rebuild_view()`; filter keys rebuild in memory; `r` reloads; 1 test (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 21C** | **COMPLETED** (`b24312b`) | `/goal` | `clipboard::copy_text` (arboard + wayland-data-control → OSC 52 on stderr tty), `osc52_sequence`; 1 test (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/clipboard.rs` (NEW), `crates/nebulous_cli/src/lib.rs`, `crates/nebulous_cli/Cargo.toml`, `Cargo.lock` |
| **STEP 21D** | **COMPLETED** (`7dce91c`) | `/goal` | `try_copy_to_clipboard`, `action_start_work`, `action_copy_context` use `copy_text`; TUI status reports System / OSC 52 / unavailable (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/tui/state.rs` |
| **STEP 21E** | **COMPLETED** (`c892d32`) | `/goal` | `CreateModalState.confirm_new_scope`; unknown scope needs second Enter, scope edits reset it; 1 new test + palette test gets 2nd Enter (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 21F** | **COMPLETED** (`0470d3c`) | `/goal` | All 4 TUI `set_active_phase` calls removed (switch_stage, create, move, jump-to-next; last one implied by POST_GATE, not listed in item 2); 1 test (Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 22A** | **COMPLETED** (`f4abeb8`) | `/goal` | Removed non-auth fetch/push/pull_repo, DocumentedCommit aliases, `with_include_workspace`, `export_bounded_prompt`; Mcp arm → `unreachable!` (Gemini; validate-step PASS first try) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/agent_context/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs` |
| **STEP 22B** | **COMPLETED** (`d9da615`) | `/goal` | README zero-ID + dry-run + Linux-only binaries; USAGE key table + timer cap/quarantine; ARCHITECTURE watcher (Gemini; validate-step PASS first try) | `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md` |
| **STEP 22C** | **COMPLETED** (`27740ca`) | `/goal` | `realpath -m` probe, `${SUDO}` on install/rm, refuse build under sudo (Gemini; validate-step PASS first try; ~/.local regression parked) | `scripts/install.sh` |
| **STEP 30A** | **COMPLETED** (`65bf216`) | `/goal` | `StartedWork` re-exported in `workflow/mod.rs` and crate root (Parked 5; Gemini; validate-step PASS first try) | `crates/backend_core/src/workflow/mod.rs`, `crates/backend_core/src/lib.rs` |
| **STEP 30B** | **COMPLETED** (`83ecf69`) | `/goal` | Mcp arm returns `ValidationError`; 1 test (Parked 6; Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/lib.rs` |
| **STEP 30C** | **COMPLETED** (`82f68ee`) | `/goal` | `nearest_existing_dir` sudo check; README `--system` without sudo; ARCHITECTURE drops `export_bounded_prompt` (Parked 7–9; Gemini; validate-step PASS first try) | `scripts/install.sh`, `README.md`, `docs/ARCHITECTURE.md` |
| **STEP 31A** | **COMPLETED** (`7b53d27`) | `/goal` | All 7 ingestion/component writers run inside `with_write_lock`; lock-wait test (audit 1; Gemini; validate-step PASS first try) | `crates/backend_core/src/ingestion/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 31B** | **COMPLETED** (`9b48550`) | `/goal` | `StatusChange`; `update_item_status_reporting` / `close_item_reporting` stop timers via `stop_timer` (cap applies, no inline add) (audit 2; Gemini; validate-step PASS first try) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 31C** | **COMPLETED** (`221e3e6`) | `/goal` | `StatusChange` re-exported; `quarantined_timer_path()` + test (audit 3; Gemini; validate-step PASS first try) | `crates/backend_core/src/workflow/mod.rs`, `crates/backend_core/src/lib.rs`, `crates/backend_core/src/storage/mod.rs` |
| **STEP 31D** | **COMPLETED** (`acb907c`) | `/goal` | `warn_if_capped` on status/close; `note_quarantined_timer` on next/start/timer status; TUI close cap note + quarantine banner (audit 2, 3; Gemini; validate-step PASS first try) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 32A** | **COMPLETED** (`4aa9a8d`) | `/goal` | `with_vault_lock` (fd-lock on `vault.lock`) replaces the in-process Mutex for the 4 vault fns + vault.key creation; lock-wait test (Parked 5; Gemini; validate-step PASS first try) | `crates/backend_core/src/crypto/mod.rs` |
| **STEP 32B** | **COMPLETED** (`9c9df31`) | `/goal` | MCP `update_item_status` / `close_item_with_fix` use `*_reporting` and add `stopped_timer` (item_id, logged_minutes, capped_from); 2 tests (Parked 8; Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 32C** | **COMPLETED** (`6ca51e5`) | `/goal` | Doc comments + ARCHITECTURE: Windows vault files rely on inherited `%APPDATA%` ACLs; `NEBULOUS_CONFIG_DIR` outside the profile isn't protected (docs only, documented gap) (Parked 4; Gemini; validate-step PASS first try) | `crates/backend_core/src/crypto/mod.rs`, `docs/ARCHITECTURE.md` |
| **STEP 32D** | **COMPLETED** (`02d3773`) | `/goal` | CI matrix ubuntu/macos/windows, `fail-fast: false`; neutrality, apt, cargo-deny, fmt Linux-only (Parked 3; Gemini; validate-step PASS first try) | `.github/workflows/ci.yml` |
| **[USER] CI** | **COMPLETED** (pushed by user 2026-11-16) | — | Matrix ran: macOS fails `storage_integration.rs:1894` (`/etc` → `/private/etc`); Windows log pasted was a duplicate of macOS; findings parked | — |
| **STEP 33A** | **COMPLETED** (`83ccde7`) | `/goal` | `UNSAFE_SYSTEM_DIRS` adds `/Applications`, `/private/etc`, `/private/var`, `/private/var/tmp`; 4 test asserts (Parked 1; Gemini; validate-step PASS first try) | `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 33B** | **COMPLETED** (`a5db7cb`) | `/goal` | CI test step `cargo test --workspace --no-fail-fast` (Parked 3; Gemini; validate-step PASS first try) | `.github/workflows/ci.yml` |
| **STEP 33C** | **COMPLETED** (`a240588`) | `/goal` | 12 tracker titles reworded neutrally (item.toml, desc.md, scope.toml identical); `.timer.toml.bak` ignored; `.tracker/` committed (195 files) by Claude (Parked 4; Gemini; validate-step PASS first try) | `.tracker/…/backend_core/`, `.gitignore` |
| **STEP 33D** | **COMPLETED** (`f59ac0f`) | `/boost` | `restrict_to_current_user` via `icacls /inheritance:r /grant:r`; files every save, dirs when created; Windows-only test; docs updated (Parked 5; Gemini; validate-step PASS first try; Windows code clippy-probed on Linux; PROVEN by Windows CI run 5: `windows_vault_file_acl_is_user_only` passed) | `crates/backend_core/src/crypto/mod.rs`, `docs/ARCHITECTURE.md` |
| **[USER] CI (Phase 15)** | **COMPLETED** (pushed by user 2026-11-16) | — | macOS: `/etc` fixed, `/home` now fails (autofs); Windows: clippy `result_large_err` blocks all tests; findings parked | — |
| **STEP 34A** | **COMPLETED** (`243defb`) | `/goal` | `TomlDeserialize.source: Box<toml::de::Error>` (From impl + registry.rs); message test (Parked 1; Gemini; validate-step PASS first try; Windows clippy effect unproven until CI) | `crates/backend_core/src/error.rs`, `crates/backend_core/src/models/registry.rs` |
| **STEP 34B** | **COMPLETED** (`ca09dd2`) | `/goal` | `lexical_project_root_candidate` split out; `UNSAFE_SYSTEM_DIRS` checked on lexical + canonical path; unit test (Parked 2; Gemini; validate-step PASS first try; macOS effect unproven until CI) | `crates/backend_core/src/storage/mod.rs` |
| **STEP 34C** | **COMPLETED** (`4a38df2`) | `/goal` | `authors.workspace = true` in both member crates (Parked 3; Gemini; validate-step PASS first try) | `crates/backend_core/Cargo.toml`, `crates/nebulous_cli/Cargo.toml` |
| **STEP 34D** | **COMPLETED** (`ebb8682`) | `/goal` | Config-dir tree lists `vault.key` and `vault.lock` (Parked 5; Gemini; validate-step PASS first try) | `docs/ARCHITECTURE.md` |
| **[USER] CI (Phase 16)** | **COMPLETED** (pushed by user 2026-11-16) | — | macOS: all passed (34B fixed `/home`). Windows: `result_large_err` gone (34A works); clippy now fails on 1 unused import from my 34B spec; finding parked | — |
| **STEP 35A** | **COMPLETED** (`59dfb46`) | `/goal` | Storage `mod tests` gated `#[cfg(all(test, unix))]`; per-test gate removed (Parked 1; Gemini; validate-step PASS first try; Windows clippy effect unproven until CI) | `crates/backend_core/src/storage/mod.rs` |
| **[USER] CI (Phase 17)** | **COMPLETED** (pushed by user 2026-11-16) | — | Windows: storage test-module error gone (35A works); clippy now stops at `path_containment.rs:9` unused `ComponentManifest`; finding parked | — |
| **STEP 36A** | **COMPLETED** (`b395ad8`) | `/goal` | `ComponentManifest` import moved into `#[cfg(unix)] mod unix` (Parked 1; Gemini; validate-step PASS first try; Windows clippy effect unproven until CI) | `crates/backend_core/tests/path_containment.rs` |
| **[USER] CI (Phase 18)** | **COMPLETED** (pushed by user 2026-11-16) | — | Windows: clippy passes; first test run; lib tests (incl. 33D ACL test) pass; `storage_integration` (Windows dirs, expected) and `workflow_integration` git test fail; findings parked | — |
| **STEP 37A** | **COMPLETED** (`1a7458b`) | `/goal` | `UNSAFE_WINDOWS_DIRS` + `is_windows_system_dir` (any drive, any case) on lexical + canonical path; portable unit test (Gemini; fmt/clippy/tests PASS; POST_GATE's cargo deny failed on RUSTSEC-2026-0543/0544 published after start, unrelated to the diff → 37D) | `crates/backend_core/src/storage/mod.rs` |
| **STEP 37D** | **COMPLETED** (`01954e1`) | `/goal` | libz-sys 1.1.31 → 1.1.33 (RUSTSEC-2026-0544); RUSTSEC-2026-0543 (chrono) ignored with dated reason until Phase 20 (user-approved workaround; Gemini; validate-step PASS first try) | `Cargo.lock`, `deny.toml` |
| **STEP 37B** | **COMPLETED** (`7111965`) | `/goal` | Unix path asserts + `/tmp` ingest in `#[cfg(unix)]`; `#[cfg(windows)]` loop over 6 system dirs; registry pruning → `#[cfg(unix)] fn test_registry_prunes_poisoned_unix_roots`; `testuser` (Gemini; fmt/clippy/tests/deny/neutral PASS; POST_GATE's `sed` range check was a Claude gate bug — ended at `^    };` and ran into the new test; re-checked with `^}`: 0 hits) | `crates/backend_core/tests/storage_integration.rs` |
| **STEP 37C** | **COMPLETED** (`bda0f69`) | `/goal` | `core.autocrlf=false` on `repo` and `cloned_repo` in `test_git_fetch_ahead_behind_and_workspace_dirty_tracking` (Gemini; validate-step PASS first try) | `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 37E** | **COMPLETED** (`4263657`) | `/goal` | `canonical_or_self`; `hash_index_files` walks the canonical dir; `is_own_index_echo` looks up canonical event paths; `#[cfg(all(test, unix))] mod echo_path_tests` (symlink both ways + changed content) (Gemini; validate-step PASS first try) | `crates/backend_core/src/watcher/mod.rs` |
| **[USER] CI (Phase 19)** | **COMPLETED** (2026-11-17) | — | Run 7: ubuntu, macOS and Windows all green (first fully green matrix) | — |
| **STEP 38A** | **COMPLETED** (`a25eefd`) | `/goal` | jiff 0.2.39 (`default-features = false`, `std`) in workspace + both crates; locked at 0.2.39; optional defmt/portable-atomic/jiff-static are lock-only (not built); side effect: `os_pipe` 1.2.3's windows-sys edge re-resolved 0.48 → 0.61.2 (already locked; Windows-only) (Gemini; validate-step PASS first try) | `Cargo.toml`, both crate `Cargo.toml`s, `Cargo.lock` |
| **STEP 38B** | **COMPLETED** (`e6e6f98`) | `/goal` | `models/time.rs`: jiff `parse_timestamp_utc` / `parse_date` (same parse order and error strings as the chrono versions) + `format_timestamp` (strftime, whole seconds) / `now_timestamp_string` / `today_date_string`, 5 unit tests; `models/mod.rs` gained only `pub mod time;` (Gemini; validate-step PASS first try) | `models/time.rs` (new), `models/mod.rs` |
| **STEP 38C** | **COMPLETED** (`21ddc27`) | `/goal` | lifecycle.rs (5 dates + `now_rfc3339` body), storage/mod.rs (1 + 1), git_sync/mod.rs (1 date) build now/today strings via `now_timestamp_string()` / `today_date_string()`; chrono imports gone from all three (Gemini; validate-step PASS first try) | `workflow/lifecycle.rs`, `storage/mod.rs`, `git_sync/mod.rs` |
| **STEP 38D** | **COMPLETED** (`f73986d`) | `/goal` | ingestion/mod.rs (3 timestamps), mcp/mod.rs (2 timestamps + 1 date) via the helpers; `tui_timer_renders_wall_clock_minutes` builds `started_at` with `format_timestamp(Timestamp::now() - SignedDuration::from_mins(7))`; no chrono in the three files (Gemini; validate-step PASS first try) | `ingestion/mod.rs`, `mcp/mod.rs`, `cli_integration.rs` |
| **STEP 38E** | **COMPLETED** (`4f39ec1`) | `/goal` | `PhaseMetadata::parsed_start_date` / `parsed_end_date` → `Option<jiff::civil::Date>`, `ProjectMetadata::parsed_created_at` → `jiff::Timestamp`, scope.rs `CreatedAtRank::Parsed(jiff::Timestamp)`; all via `models::time` (Gemini; validate-step PASS first try) | `models/phase.rs`, `models/project.rs`, `models/scope.rs` |
| **STEP 38F** | **COMPLETED** (`8dced6d`) | `/goal` | registry.rs `parsed_last_opened_at` → `jiff::Timestamp` + 2 now strings via `now_timestamp_string()`; component.rs `parsed_pinned_at` / `parsed_verified_at` / `parsed_recorded_at` → jiff `Timestamp`; both parse via `models::time`, no chrono (Gemini; validate-step PASS first try) | `models/registry.rs`, `models/component.rs` |
| **STEP 38G** | **COMPLETED** (`e0c9c67`) | `/boost` | item/timer models, workflow timer/metrics/assist, TUI render, lib.rs tests and workflow_integration.rs on `jiff::Timestamp` / `civil::Date` / `SignedDuration`; `duration_since(..).as_secs()` (`.max(0)` kept, `/ 86_400` truncates like `num_days`); test inputs/expectations unchanged; chrono left only in `models/mod.rs` (Gemini; validate-step PASS first try) | 8 files (see step) |
| **STEP 38H** | **COMPLETED** (`503c541`) | `/goal` | `models/mod.rs`: chrono import, `LOCAL_DATETIME_FORMATS` and the chrono parsers deleted; `pub use time::{parse_date, parse_timestamp_utc};`; unused `crate::error` import dropped; no chrono left in any .rs file (Gemini; validate-step PASS first try) | `models/mod.rs` |
| **STEP 38I** | **COMPLETED** (`b4fc26b`) | `/goal` | chrono removed from the 3 manifests; Cargo.lock only lost chrono + its iana-time-zone / windows-core subtree (102 deletions, no additions); deny.toml back to `ignore = []`; `cargo deny check advisories bans` passes with zero exceptions (Gemini; validate-step PASS first try) | `Cargo.toml`, both crate `Cargo.toml`s, `Cargo.lock`, `deny.toml` |
| **[USER] CI (Phase 20)** | **COMPLETED** (2026-11-17) | — | Pushed through `b4fc26b`: ubuntu, macOS and Windows all green; chrono gone, `cargo deny` passes with zero exceptions | — |
| **STEP 39A** | **COMPLETED** (`1e2b95e`) | `/goal` | Zero-ID error no longer runs What's Next; both messages point to `neb next`; test asserts `neb next` (Gemini; validate-step PASS first try) | `workflow/assist.rs`, `workflow_integration.rs` |
| **STEP 39B** | **COMPLETED** (`f08985a`) | `/goal` | `list_items` mentions tasks; `switch_project`, `ingest_project_directory`, `rollback_to_pinned_release` `dry_run` text describes each tool's own dry run; 3 `git_*` strings unchanged (Gemini; validate-step PASS first try) | `mcp/mod.rs` |
| **STEP 39C** | **COMPLETED** (`941b9c9`) | `/goal` | `CHANGELOG.md` (0.1.0 notes under `## [Unreleased]`, text exact to spec) + `scripts/release-check.sh` (tag = workspace version, dated non-empty section, prints trimmed body; exit 2 usage / 1 mismatch) (Gemini; validate-step PASS first try) | `CHANGELOG.md`, `scripts/release-check.sh` |
| **STEP 39D** | **COMPLETED** (`9a9f17b`) | `/goal` | `release.yml`: release guard right after checkout writes `dist/RELEASE_NOTES.md`; `neb --version` must equal the tag; CHANGELOG.md in the archive; publish uses `body_path` + `prerelease` for `v0.*` (Gemini; validate-step PASS first try) | `.github/workflows/release.yml` |
| **STEP 39E** | **COMPLETED** (`94b924f`) | `/goal` | `scripts/bump-version.sh [--dry-run] X.Y.Z` (both version strings, `cargo update --workspace`, fresh Unreleased + dated section, runs release-check, prints commit/tag/push; never runs them) + README "Releasing". First check FAILed on a Claude gate bug (locale-dependent `sort` in the file-list compare); gate fixed to `LC_ALL=C sort`, plan hash otherwise unchanged, re-check PASS. No executor strike. | `scripts/bump-version.sh`, `README.md` |
| **[USER] CI (Phase 21)** | **COMPLETED** (2026-11-18) | — | Pushed through `94b924f`: ubuntu, macOS and Windows all green (run 44315324411). The intermediate `9a9f17b` run failed on Windows only, in the watcher self-loop test (parked as a flake) | — |
| **[CLAUDE] AUDIT (Phase 21)** | **COMPLETED** (2026-11-18) | — | Orrery ↔ Nebulous audit: 2 blockers (A1 hook/gate args, A2 `git_commit_documented` commits without summary), 1 should-fix, 3 nice-to-have; see "Phase 21 audit report" | this file |
| **STEP 40A** | **COMPLETED** (`bc00dd3`) | `/goal` | MCP `git_commit_documented` rejects a missing/blank `summary` and takes `dry_run` (default true); real commits report `dry_run: false`; CLI MCP session test passes `dry_run: false`; new test covers bare Orrery payload, blank, dry run, real commit (Gemini; validate-step PASS first try) | `mcp/mod.rs`, `workflow_integration.rs`, `cli_integration.rs` |
| **STEP 40B** | **COMPLETED** (`2426306`) | `/goal` | Watcher self-loop assertion waits for 500 ms of quiet within 5 s instead of any event in 250 ms; gate ran the test 3× (Gemini; validate-step PASS first try) | `workflow_integration.rs` |
| **STEP 40C** | **COMPLETED** (`4da9cee`) | `/goal` | `release.yml` deny gate now `check advisories bans`, matching ci.yml (Gemini; validate-step PASS first try) | `.github/workflows/release.yml` |
| **[USER] CI (Phase 22)** | **COMPLETED** (2026-11-18) | — | Pushed through `4da9cee`: ubuntu, macOS and Windows all green (run 44367918082; macOS first went unrun for lack of a GitHub runner and passed on re-run). First green Windows run of 40B's watcher test | — |
| **[USER] ORRERY A1** | **COMPLETED** (Orrery `899bdea`, 2026-11-18) | — | Orrery Steps 89–92: configured `args` on hooks/gates merged with the reserved `orrery` object, CLI `--args`, live merged-args test, README; user's NEB-1 acceptance passed | Orrery repo |
| **[CLAUDE] LIVE (Phase 22)** | **COMPLETED** (2026-11-18) | — | Orrery hook args drive a real Nebulous write: `dry_run: false` committed `.tracker/` only; omitted → dry run; bare payload → "summary must not be empty". `v0.1.0` gate cleared; see "Phase 22 live check" | this file |
| **Release v0.1.0** | **RELEASED** (`520d576`, 2026-11-18) | — | `bump-version.sh 0.1.0` dated the CHANGELOG section; tag pushed. Release run 44386889068 green on first run (guard, `--version`, package, publish); GitHub pre-release with the changelog section as notes and 2 assets (`.tar.gz` 4,527,620 B + `.sha256`). CI run 44386889328 green on all three OSes. Asset check: `sha256sum -c` OK (`d4e85696…0543`), archive holds `neb`, README, LICENSE, CHANGELOG (byte-identical to the tag), install.sh, docs/; released `neb --version` = `neb 0.1.0`; released binary rejects Orrery's bare payload ("summary must not be empty", no commit) | `CHANGELOG.md` |
| **STEP 41A** | **COMPLETED** (`484058c`) | `/goal` | Plan import: Completed rows never create items; closed/merged items never retitled; 1 new test, 3→2 count asserts (BUG-0003 closed; Gemini; validate-step PASS first try) | `crates/backend_core/src/planning/import.rs`, `crates/backend_core/tests/plan_import.rs`, `crates/nebulous_cli/tests/cli_integration.rs`, `docs/USAGE.md` |
| **STEP 41B** | **COMPLETED** (`b601308`) | `/goal` | MCP `plan_import` accepts and ignores the reserved `orrery` object; other unknown args still rejected; schema lists `orrery`; 1 test (BUG-0001 closed; Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/plan_import.rs`, `docs/USAGE.md` |
| **STEP 41C** | **COMPLETED** (`6a0e7a6`) | `/goal` | MCP `update_item_status` / `close_item_with_fix`: `item_id` optional, resolved from `orrery.step_title` via `source_ref` (0 / >1 / unparseable → error); 8 tests (FEAT-0001 closed; side finding TASK-0093 pending; Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_orrery_context.rs` |
| **STEP 41D** | **COMPLETED** (`63feb6f`) | `/goal` | README says 24 MCP tools; USAGE: `--root` optional (cwd discovery first) and the Orrery step-context section (Gemini; validate-step PASS first try) | `README.md`, `docs/USAGE.md` |
| **[USER] INSTALL (Phase 23)** | **COMPLETED** (user, 2026-11-20) | — | `./scripts/install.sh --user` at `e6104af`; installed `neb` serves `update_item_status` required `["status"]`, `close_item_with_fix` `["summary"]`, `plan_import` lists `orrery` | — |
| **[CLAUDE] REGISTER** | **COMPLETED** (`922509b`) | — | `orrery mcp add-stdio --id neb --command neb --arg mcp`; `orrery mcp list` → `neb: 24 tools`; read-only `list_items` through Orrery `a4b6f7a`'s live client with merged `orrery` args passed (built from a `git archive` of Orrery HEAD, because Orrery's checkout had uncommitted non-compiling edits); `project.toml` unchanged, `.git/hooks` samples only. orrery-setup §5 and neb-tracking §6 corrected (no `neb project switch` needed) | `.orrery/mcp/servers.toml` |
| **[USER] CI (Phase 23)** | **COMPLETED** (pushed by user 2026-11-20) | — | Run 44663931999 (`e6104af`, through 41D) and 44664160960 (`922509b`) green on ubuntu/macOS/Windows | — |
| **[CLAUDE] LIVE (Phase 23)** | **COMPLETED** (2026-11-20) | — | All 5 runs passed; see "Phase 23 live check". Real `on_step_start` hook `neb:update_item_status {"status":"in_progress"}` flipped the step's task in ~1 s; cost one Haiku orchestrator turn ($0.0022 list) | this plan file |
| **STEP 42A** | **COMPLETED** (`625c573`) | `/goal` | MCP `2025-11-25` supported and default; guard test keeps every `inputSchema` an object schema with 2020-12 keywords (TASK-0084 closed; Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 42B** | **COMPLETED** (`a5fa574`) | `/goal` | MCP `git_fetch` `dry_run` (default false): status + `would` without contacting a remote, works with no `origin`; non-dry result unchanged; 1 test (BUG-0002 closed; Gemini; validate-step PASS first try) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 42C** | **COMPLETED** (`937b855`) | `/goal` | USAGE Part 3: `claude mcp add` (user/project scope), `agy mcp add` (global; `--root` to pin), protocol versions note (Gemini; validate-step PASS first try) | `docs/USAGE.md` |
| **[USER] INSTALL (Phase 24)** | **COMPLETED** (user, 2026-11-20) | — | `./scripts/install.sh --user` at `47ff52f`; installed `neb` answers `2025-11-25` and `git_fetch` has `dry_run` | — |
| **[USER] REGISTER** | **COMPLETED** (user, 2026-11-20) | — | `claude mcp add --scope user nebulous -- neb mcp` (✔ Connected) and `agy mcp add nebulous neb mcp` (enabled) | your client configs |
| **[USER] CI (Phase 24)** | **COMPLETED** (pushed by user 2026-11-20) | — | Run 44725634691 (`ef70c89`, 42A+42B) and 44726771948 (`47ff52f`, 42C) green on ubuntu/macOS/Windows | — |
| **[CLAUDE] LIVE (Phase 24)** | **COMPLETED** (2026-11-20) | — | 5/5 runs passed; see "Phase 24 live check". Side finding TASK-0100 pending (agy headless needs a `mcp(nebulous/<tool>)` allow rule) | this plan file |
| **STEP 43A** | **COMPLETED** (`2d340d8`) | `/goal` | `neb init` ignores the timer files (Gemini; validate-step PASS; Advances TASK-0088, closed) | `crates/backend_core/src/storage/mod.rs` |
| **STEP 43B** | **COMPLETED** (`bca1277`) | `/goal` | Docs list only tested MCP clients; agy headless allow rule (Gemini; validate-step PASS; Advances TASK-0095, TASK-0100, closed) | `README.md`, `docs/USAGE.md` |
| **STEP 44A** | **COMPLETED** (`ee1f2a6`) | `/goal` | Update `url` (`>= 2.5.9`) in `Cargo.lock` to resolve `RUSTSEC-2026-0592` (`BUG-0008` / `AUD-01`; `TASK-0117` closed) | `Cargo.lock` |
| **STEP 44B** | **COMPLETED** (`97a5781`) | `/goal` | Fix `scripts/phased-step.sh` `code_stamp()` under `set -euo pipefail`, portable `find`, and backtick stripping in `ALLOWED` (`BUG-0016` / `AUD-09`; `TASK-0118` closed) | `scripts/phased-step.sh`, `scripts/validate-step.sh` |
| **STEP 44C** | **COMPLETED** (`7c12853`) | `/goal` | Align `.orrery/skills/repo-rules.md` and `.gitignore` with phased workflow (applied host-side because Orrery masks `.orrery/`; `TASK-0115`, `TASK-0119` closed) | `.orrery/skills/repo-rules.md`, `.gitignore` |
| **STEP 44D** | **COMPLETED** (`c20aa19`) | `/goal` | Fix `docs/USAGE.md` removed `--all` examples on `neb git commit` and `neb sync` (`BUG-0017` / `AUD-10`; `TASK-0120` closed) | `docs/USAGE.md` |
| **STEP 44E** | **COMPLETED** (`2db073f`) | `/goal` | Replace `std::env::set_var`/`remove_var` in `storage_integration.rs` with `*_in`/`*_from`/`*_to` helpers (`TASK-0116` test-hazard slice / `AUD-33`; `TASK-0121` closed) | `crates/backend_core/tests/storage_integration.rs` |
| **STEP 45A** | **COMPLETED** (`d23d44e`) | `/goal` | Exclude planning, audit, and tracker prose in `scripts/check-neutral.sh` while keeping source, tests, scripts, and user docs enforced (`TASK-0123`; `TASK-0124` closed) | `scripts/check-neutral.sh` |
| **STEP 45B** | **COMPLETED** (`2bf9236`) | `/goal` | Fix `move_item_to_phase` to remove `TASK-*` stubs via `ScopeItems::remove_id` with regression test (`BUG-0012` / `AUD-05`; `TASK-0125` closed) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 45C** | **COMPLETED** (`4abb0e3`) | `/goal` | Canonicalize `HELD_WRITE_LOCKS` and `PROJECT_CACHE` keys to prevent same-thread 30s self-deadlock (`BUG-0013` / `AUD-06`; `TASK-0126` closed) | `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 45D** | **COMPLETED** (`f94325e`) | `/boost` | Reject symlinked `.tracker/` roots in `discover` and `guard_tracker_path` with Unix `O_NOFOLLOW` hardening and containment tests (`BUG-0010` / `AUD-03`; `TASK-0127` closed) | `crates/backend_core/Cargo.toml`, `Cargo.lock`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/tests/path_containment.rs` |
| **STEP 45E** | **COMPLETED** (`1002a15`) | `/boost` | Lock public `TrackerStorage` mutators, `read_active_timer` quarantine, `tool_pin_stable_release`, and `projects.toml` registry (`projects.lock`) (`BUG-0020` / `AUD-17`; `TASK-0128` closed) | `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/models/registry.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 45F** | **COMPLETED** (`17474a8`) | `/goal` | Add `AtomicBool` shutdown signal to `TrackerWatcher::drop` (including contended lock waits) and skip symlinks in `hash_index_files` (`BUG-0023` / `AUD-20`; `TASK-0129` closed) | `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/tests/watcher_integration.rs` |
| **STEP 46A** | **COMPLETED** (`68bbb7c`) | `/goal` | Fix read-only registry lookups (`projects.lock` shared/read-only open, per-path lock map, no prune write on read) (`BUG-0033`, `TASK-0130` closed) | `crates/backend_core/src/models/registry.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 46B** | **COMPLETED** (`da89c2f`) | `/boost` | Add mode-aware `atomic_write_bytes_with_mode` (`0o600`), propagate `ensure_secure_dir` errors, reject implicit `temp_dir()` vault fallback, and harden Windows replace/ACL handling (`BUG-0009` / `AUD-02`, `TASK-0131` closed) | `crates/backend_core/src/storage/atomic.rs`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/crypto/mod.rs` |
| **STEP 46C** | **COMPLETED** (`635e541`) | `/boost` | Fix `SecureStorage` keyring/vault split-brain and route `git_sync` PAT functions exclusively through `SecureStorage` (`BUG-0011` / `AUD-04`, `TASK-0132` closed) | `crates/backend_core/src/crypto/mod.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 46D** | **COMPLETED** (`c1be53e`) | `/boost` | Pin `libgit2` PAT credentials and disable cross-host redirects (`RemoteRedirect::None`) to the configured HTTPS remote host (`BUG-0019` / `AUD-14`; `TASK-0133` closed; follow-up `BUG-0035`/`BUG-0036` in `STEP 47A`) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 46E** | **COMPLETED** (`5c9a9b0`) | `/goal` | Sanitize all single-line untrusted fields and Unicode bidi format chars in `agent_context::synthesize_bounded_prompt` (`BUG-0018` / `AUD-12`, `TASK-0134` closed) | `crates/backend_core/src/agent_context/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 47A** | **COMPLETED** (`d4eae09`) | `/goal` | Fix `git_credential_for_remote` SSH fallback on non-HTTPS remotes and pin `push_repo_with_auth` to `remote.pushurl()` (`BUG-0035`, `BUG-0036`, `BUG-0019`; `TASK-0137` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 47B** | **COMPLETED** (`f84d167`) | `/goal` | Zeroize `GitAuthMaterial::pat` (`Option<Zeroizing<String>>`) and guard SSH passphrase stripping in `KeyPairManager` (`TASK-0135`, `TASK-0136`, `TASK-0110`; `TASK-0138` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/crypto/keys.rs`, `crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 47C** | **COMPLETED** (`4104180`) | `/goal` | Fix Phase 28 test defects: seed global vault PAT and test `set_permissions` failure (`BUG-0037`, `BUG-0038`; `TASK-0139` closed) | `crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/src/crypto/mod.rs` |
| **STEP 47D** | **COMPLETED** (`f7d61d8`) | `/boost` | Propagate merge-reconcile errors, block `git_push` on `duplicate_ids`, and fix `git_commit_documented` pre-amend window, reachable fix SHA, and `.git/index` stat metadata (`BUG-0014` / `AUD-07`; `TASK-0140` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/git_safety.rs`, `crates/backend_core/tests/workflow_integration.rs`, `crates/nebulous_cli/tests/done_commit_safety.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 47E** | **COMPLETED** (`0356f8e`) | `/goal` | Add opt-in `allow_empty_ok` (default `false`) to `DocumentedCommitInput`, `git_commit_documented`, and MCP `git_commit_documented` for idempotent Orrery reruns (`BUG-0004`; `TASK-0141` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 47F** | **COMPLETED** (`b365ef8`) | `/boost` | Move `neb done -c` close+commit+rollback into `backend_core` under one `with_write_lock` and surface rollback failures (`BUG-0015` / `AUD-08`; `TASK-0142` closed) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/tests/done_commit_safety.rs` |
| **STEP 48A** | **COMPLETED** (`92557d9`) | `/goal` | Roll back working tree checkout in `pull_repo_with_auth` when post-merge `reconcile_indexes`, private staging, or commit fails (`BUG-0039`; `TASK-0143` closed; follow-up `BUG-0044`) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/git_safety.rs` |
| **STEP 48B** | **COMPLETED** (`a01f76f`) | `/boost` | Skip-and-report bad `phase.toml`/`scope.toml`/`item.toml` in `reconcile_indexes` and `compute_metrics_at`, and guard non-finite pace metrics (`BUG-0024` / `AUD-21`; `TASK-0144` closed) | `crates/backend_core/src/storage/reconcile.rs`, `crates/backend_core/src/workflow/metrics.rs`, `crates/backend_core/tests/storage_integration.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 48C** | **COMPLETED** (`69d7289`) | `/boost` | Fix `compat::unknown_keys` default-field re-injection, enforce per-tier `MAX_*_SCHEMA_VERSION` without downgrading on write, and remove uncalled `compat::migrate` (`BUG-0025` / `AUD-22`; `TASK-0145` closed) | `crates/backend_core/src/storage/compat.rs`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/tests/storage_integration.rs` |
| **STEP 48D** | **COMPLETED** (`673d5b4`) | `/goal` | Harden `parse_roadmap` code-fence/escape handling, scope `import_plan` `source_ref` per phase, and skip malformed `item.toml` in `source_ref` scans (`BUG-0026` / `AUD-23`, `TASK-0093`; `TASK-0146` closed; follow-up `BUG-0045`) | `crates/backend_core/src/planning/mod.rs`, `crates/backend_core/src/planning/import.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/plan_import.rs` |
| **STEP 48E** | **COMPLETED** (`690183c`) | `/goal` | Share `TrackerIndex` in `predict_defaults`, saturate timer elapsed minutes, remove duplicate timer call in `start_work_item`, and fix `count_phase_items`/`suggest_next_stage` (`BUG-0030` / `AUD-27`; `TASK-0147` closed) | `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/src/models/timer.rs`, `crates/backend_core/src/workflow/timer.rs`, `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 48F** | **COMPLETED** (`e0b84c0`) | `/goal` | Share path normalization in `registry.rs`/`storage/mod.rs`, narrow `is_temp_atomic_path`, skip auth retry doubling in `fetch_repo_with_auth`, fix `ingestion` symlink/parse/`ensure_items_dir` hygiene, and remove legacy `.gitignore` entry (`BUG-0032` / `AUD-32`; `TASK-0148` closed; follow-ups `BUG-0046`/`BUG-0047`) | `crates/backend_core/src/models/registry.rs`, `crates/backend_core/src/storage/mod.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/ingestion/mod.rs`, `.gitignore`, `crates/backend_core/tests/storage_integration.rs`, `crates/backend_core/tests/git_safety.rs` |
| **STEP 49A** | **COMPLETED** (`ee271f1`) | `/goal` | Scope `rollback_merge_checkout` to merge-touched and reconciled derived paths so unrelated unstaged tracked-file edits are preserved (`BUG-0044`; `TASK-0149` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/git_safety.rs` |
| **STEP 49B** | **COMPLETED** (`2f22a68`) | `/goal` | Handle EOF before header terminator and truncated message bodies in `read_next_jsonrpc_message` so `serve_io` emits `-32600` instead of crashing (`BUG-0021` / `AUD-18`; `TASK-0150` closed) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 49C** | **COMPLETED** (`58ab13d`) | `/boost` | Enforce `deny_unknown_fields` (preserving `orrery`), strict enum validation, `resolve_phase_alias`, and active-phase `item_id_from_orrery_step` disambiguation across all 24 MCP tools (`BUG-0021` / `AUD-18`, `BUG-0045`; `TASK-0151` closed) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/backend_core/tests/mcp_orrery_context.rs` |
| **STEP 49D** | **COMPLETED** (`4d284ba`) | `/boost` | Lock multi-write component RMW paths under `with_write_lock` in MCP and CLI (`ComponentCommand::Pin`) (`BUG-0034`, `BUG-0021` / `AUD-18`; `TASK-0152` closed; follow-up `BUG-0049`) | `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 49E** | **COMPLETED** (`c2ee3e2`) | `/goal` | Return workspace-relative paths from `create_item`/`upsert_component_manifest`, align `git_fetch` `dry_run` default to `true`, and isolate `switch_project` to session by default (`BUG-0021` / `AUD-18`; `TASK-0153` closed; follow-up `BUG-0048`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 50A** | **COMPLETED** (`06f5321`) | `/goal` | Remove CWD `Path::exists()` probe in `mcp_auth_request`/`select_credential_account` (`BUG-0048`) and defer `write_component_manifest` until after `create_item` in `tool_record_rolling_update` (`BUG-0049`; `TASK-0154` closed; pre-existing follow-up `BUG-0054`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 50B** | **COMPLETED** (`c543756`) | `/goal` | Bound `arboard` clipboard calls in `clipboard.rs` with a worker-thread timeout and OSC 52 fallback (`BUG-0022` / `AUD-19`; `TASK-0155` closed) | `crates/nebulous_cli/src/clipboard.rs` |
| **STEP 50C** | **COMPLETED** (`c4a5661`) | `/goal` | Fix CLI correctness and error-swallowing bugs in `handle_sync`, `handle_start`, `handle_move`, `handle_sync_index`, `handle_init`, and `ComponentCommand::Rollback` (`BUG-0027` / `AUD-24`; `TASK-0156` closed; follow-up `BUG-0051`) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 50D** | **COMPLETED** (`975812c`) | `/goal` | Fix CLI hygiene: zeroize `NEB_GIT_PAT`, suppress `--json` stderr timer notes + add to `TimerCommand::Start`/`Stop`, case-insensitive timer IDs, strict `ComponentCommand::Init --type`, Linux-gated Wayland feature, and `main.rs` JSON escaping (`BUG-0031` / `AUD-31`; `TASK-0157` closed) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/main.rs`, `crates/nebulous_cli/Cargo.toml`, `Cargo.lock`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 50E** | **COMPLETED** (`fdf218c`) | `/goal` | Fix TUI `CreateModal` input UX: wrap multiline descriptions (`BUG-0005`), render fixed-position highlighted severity pills (`BUG-0006`), and support `Shift+Enter`/`Alt+Enter`/`Ctrl+J` line breaks in Description (`BUG-0007`; `TASK-0158` closed) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 50F** | **COMPLETED** (`7df45d0`) | `/boost` | Fix TUI performance, dynamic phases, error surfacing, panic-hook restoration, dynamic hash-ID column width, and `CloseModal` Unicode display-width truncation (`BUG-0028` / `AUD-25`, `BUG-0029` / `AUD-26`; `TASK-0159` closed; follow-ups `BUG-0050`, `BUG-0052`, `BUG-0053`) | `crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/src/tui/mod.rs`, `crates/nebulous_cli/Cargo.toml`, `Cargo.lock`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 51A** | **COMPLETED** (`c7a15b1`) | `/goal` | Fix TUI `PanicHookGuard::drop` unwind abort (`BUG-0050`), stage/timer bar `tight` fallback (`BUG-0052`), `MoveModal` dynamic stage key hint (`BUG-0053`), and footer `[r] Reload` legend (`TASK-0114` TUI slice; `TASK-0160` closed; follow-up `BUG-0055`) | `crates/nebulous_cli/src/tui/mod.rs`, `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 51B** | **COMPLETED** (`eb8d308`) | `/goal` | Validate explicit `--item`/`item_id` before mutating `nebulous.component.toml` in CLI `ComponentCommand::Rollback` and propagate explicit `item_id` errors in MCP `tool_rollback_to_pinned_release` (`BUG-0051`; `TASK-0161` closed; pre-existing follow-up `BUG-0056`) | `crates/nebulous_cli/src/commands/mod.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/nebulous_cli/tests/cli_integration.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 51C** | **COMPLETED** (`901021b`) | `/goal` | Harden CI/release workflows and `deny.toml`: SHA-pin GitHub Actions, `permissions: contents: read`, `--locked`, `cargo deny check advisories bans licenses sources`, explicit docs packaging (`TASK-0112` part 1 / `AUD-16`; deferred once `01a2859`, restaged `5e201e9`; `TASK-0162` closed) | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `deny.toml` |
| **STEP 51D** | **COMPLETED** (`ffc83e7`) | `/goal` | Harden `scripts/bump-version.sh` (`release-check.sh --root` pre-validation) and `scripts/install.sh` (`--prefix /` and `NEBULOUS_BIN_DIR` build skip) (`TASK-0112` part 2 / `AUD-16`; `TASK-0163` closed) | `scripts/bump-version.sh`, `scripts/install.sh` |
| **STEP 51E** | **COMPLETED** (`c429c1b`) | `/goal` | Reconcile `args.rs` `List --type` help (`task`/`chore`), `README.md` (viewed-stage `1/2/3`, `t`/`r`, `TASK-XXXX`, `id_scheme`), and `CHANGELOG.md` `[Unreleased]` entries (`TASK-0114` part 1 / `AUD-29`; `TASK-0164` closed) | `crates/nebulous_cli/src/args.rs`, `README.md`, `CHANGELOG.md` |
| **STEP 51F** | **COMPLETED** (`d88ac03`) | `/goal` | Reconcile `docs/USAGE.md` (missing core CLI commands, `neb task` scope inference, `New Task` modal) and `docs/ARCHITECTURE.md` (`planning`, `storage::compat`, `clipboard`, `TASK-0001`, `id_scheme`, `.lock`/`.gitignore`/`.timer.toml.bak`) (`TASK-0114` part 2 / `AUD-29`; `TASK-0165` closed) | `docs/USAGE.md`, `docs/ARCHITECTURE.md` |
| **STEP 52A** | **COMPLETED** (`858beb8`) | `/goal` | Fix TUI default footer width regression (`BUG-0055`) so `[q] Quit`, `[/] Filter`, `[r] Reload`, and `[t] Task` fit cleanly at `120` cols and `[q] Quit` stays unclipped down to `64` cols (`TASK-0167` closed; pre-existing follow-up `BUG-0058`) | `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 52B** | **COMPLETED** (`494b9d3`) | `/goal` | Validate explicit `item_id` in MCP `rollback_to_pinned_release` `dry_run: true` path (`BUG-0056`; `TASK-0168` closed; pre-existing follow-up `BUG-0057`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 52C** | **COMPLETED** (`954686b`) | `/goal` | Neutralize `backend_core` source strings and `default_rolling_dep_kind` (`"cargo"`), keeping Suite-3 MCP tool names/schemas non-breaking (`TASK-0109` part 1 / `AUD-11`; `TASK-0169` closed) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/src/models/component.rs`, `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 52D** | **COMPLETED** (`cb061fc`) | `/goal` | Decouple `TrackerError::UnsupportedSchema` from the `neb` binary name and neutralize OS/ISO/GUI tokens in `backend_core` integration test fixtures (`TASK-0109` part 2 / `AUD-11`; `TASK-0170` closed) | `crates/backend_core/src/error.rs`, `crates/backend_core/tests/storage_integration.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 52E** | **COMPLETED** (`11a2060`) | `/goal` | Neutralize OS/ISO/GUI tokens in CLI `args.rs` help examples and `cli_integration.rs` test fixtures (`TASK-0109` part 3 / `AUD-11`; `TASK-0171` closed) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 52F** | **COMPLETED** (`bb8f67a`) | `/goal` | Neutralize `README.md` and `docs/USAGE.md` OS/ISO examples and expand `scripts/check-neutral.sh` ratchet (`TASK-0109` part 4 / `AUD-11`; `TASK-0172` closed) | `README.md`, `docs/USAGE.md`, `scripts/check-neutral.sh` |
| **STEP 53A** | **COMPLETED** (`5adab3e`) | `/goal` | Validate explicit `item_id` in MCP `git_commit_documented` `dry_run: true` path (`BUG-0057`; `TASK-0173` closed; pre-existing follow-up `BUG-0059`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 53B** | **COMPLETED** (`c6d72ed`) | `/goal` | Make TUI `render_footer_bar` `status_message` branch responsive at `64..=120` cols (`BUG-0058`) and replace hardcoded `[1/2/3]` hints with dynamic stage-key hints (`BUG-0028`; `TASK-0174` closed) | `crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 53C** | **COMPLETED** (`b3b12de`) | `/goal` | Add `mcpb/manifest.json` and `server.json` templates for `v0.2.0` `.mcpb` packaging and MCP Registry (`TASK-0103` / deferred `STEP 43C`; `TASK-0175` closed; pre-existing follow-up `BUG-0060`) | `mcpb/manifest.json` (NEW), `server.json` (NEW) |
| **STEP 53D** | **COMPLETED** (`ea92717`) | `/goal` | Update `.github/workflows/release.yml` to pack, hash, and smoke-test `.mcpb` and attach it to GitHub Releases (`TASK-0104` / deferred `STEP 43D`; `TASK-0176` closed) | `.github/workflows/release.yml` |
| **STEP 53E** | **COMPLETED** (`ba2c7c8`) | `/goal` | Add `publish-registry` job behind `mcp-registry` approval with cosign-verified `mcp-publisher` in `.github/workflows/release.yml` (`TASK-0105` / deferred `STEP 43E`; `TASK-0177` closed) | `.github/workflows/release.yml` |
| **STEP 53F** | **COMPLETED** (`dee3e9f`) | `/goal` | Update `CHANGELOG.md`, `README.md`, and `docs/USAGE.md` for Phase 34–35 changes and `v0.2.0` `.mcpb`/MCP Registry release (`TASK-0106` / deferred `STEP 43F`; `TASK-0178` closed) | `CHANGELOG.md`, `README.md`, `docs/USAGE.md` |
| **STEP 54A** | **COMPLETED** (`1da3022`) | `/goal` | Update `curve25519-dalek` (`>= 5.1.0`) in `Cargo.lock` to clear `RUSTSEC-2026-0620` CI `cargo deny` failure (`TASK-0179` closed) | `Cargo.lock` |
| **STEP 54B** | **COMPLETED** (`049a269`) | `/goal` | Fix Windows CI `cargo clippy --all-targets -- -D warnings` errors in `storage_integration.rs` and `credential_hygiene.rs` (`TASK-0180` closed) | `crates/backend_core/tests/storage_integration.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 54C** | **COMPLETED** (`fe4564c`) | `/goal` | Preserve explicit `--root` in `McpServer::discover` so `resolve_active_storage` never falls back to global `active_project` or CWD (`BUG-0060` closed; `TASK-0181` closed) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 54D** | **COMPLETED** (`5f9ebcb`) | `/goal` | Route MCP `git_commit_documented` `dry_run: true` through `validate_documented_commit` (`BUG-0059` closed; `TASK-0182` closed) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 54E** | **COMPLETED** (`15ab7c7`) | `/goal` | Update `CHANGELOG.md` `[Unreleased]` for Phase 36 MCP fixes (`BUG-0060`, `BUG-0059`) and `curve25519-dalek` security update (`TASK-0183` closed) | `CHANGELOG.md` |
| **STEP 55A** | **COMPLETED** (`861aef3`) | `/goal` | Synchronize `NEBULOUS_CONFIG_DIR` test access in `credential_hygiene.rs` (`BUG-0040` closed) and tighten `fetch_repo_with_auth_does_not_double_retry_auth_failure` to `observed == 1` (`BUG-0046` closed; `TASK-0184` closed) | `crates/backend_core/tests/credential_hygiene.rs`, `crates/backend_core/tests/git_safety.rs` |
| **STEP 55B** | **COMPLETED** (`5117f84`) | `/goal` | Add `allow_strip_passphrase` policy variants to `KeyPairManager::import_ssh_key_file` and `TrackerStorage::import_ssh_keypair` (`BUG-0042` closed; `TASK-0185` closed; follow-up `BUG-0065`) | `crates/backend_core/src/crypto/keys.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 55C** | **COMPLETED** (`b131250`) | `/goal` | Share `storage::atomic::is_temp_atomic_path` between `git_sync` and `workflow::assist::infer_scope_from_git_dirty_files` (`BUG-0047` closed; `TASK-0186` closed; follow-up `BUG-0063`) | `crates/backend_core/src/storage/atomic.rs`, `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/workflow/assist.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 55D** | **COMPLETED** (`f8f5412`) | `/goal` | Add `HEAD` CAS protection and surface doc-rollback errors in `git_commit_documented` (`BUG-0041` closed; `TASK-0187` closed; follow-up `BUG-0064`) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/tests/git_safety.rs` |
| **STEP 55E** | **COMPLETED** (`6403e2b`) | `/goal` | Skip `.tracker/` rollback in `close_item_and_commit` when `HEAD` already advanced before a post-commit error (`BUG-0043` closed; `TASK-0188` closed; follow-up `BUG-0061`) | `crates/backend_core/src/workflow/lifecycle.rs` |
| **STEP 55F** | **COMPLETED** (`07de7af`) | `/goal` | Make MCP `tool_record_rolling_update` write component manifest once and roll back created/edited tracking items on manifest write failure (`BUG-0054` closed; `TASK-0189` closed; follow-up `BUG-0062`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 56A** | **COMPLETED** (`5561d40`) | `/goal` | Isolate `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping` from the host OS keyring via `NEBULOUS_DISABLE_KEYRING=1` (`BUG-0065` closed; `TASK-0190` closed; follow-up `TASK-0196`) | `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 56B** | **COMPLETED** (`f3c3cd9`) | `/goal` | Tighten `storage::atomic::is_temp_atomic_path` to require leading `.` and non-empty `<name>` and reuse it in `watcher::mod` (`BUG-0063` closed; `TASK-0191` closed) | `crates/backend_core/src/storage/atomic.rs`, `crates/backend_core/src/watcher/mod.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 56C** | **COMPLETED** (`96b58bf`) | `/goal` | Route `git_commit_documented`'s `else` branch and `stage_and_commit_tracker` through `advance_head_cas` (`BUG-0064` closed; `TASK-0192` closed; follow-up `BUG-0066`) | `crates/backend_core/src/git_sync/mod.rs` |
| **STEP 56D** | **COMPLETED** (`f504eaf`) | `/goal` | Report actual `HEAD` advancement from `git_commit_documented` and fix `close_item_and_commit` rollback on concurrent external `HEAD` move (`BUG-0061` closed; `TASK-0193` closed) | `crates/backend_core/src/git_sync/mod.rs`, `crates/backend_core/src/workflow/lifecycle.rs` |
| **STEP 56E** | **COMPLETED** (`61132e7`) | `/goal` | Roll back `nebulous.component.toml` when `write_project` fails in `write_component_manifest`, and preserve a persistence error variant on MCP rolling-update rollback failure (`BUG-0062` closed; `TASK-0194` closed; follow-up `BUG-0067`) | `crates/backend_core/src/ingestion/mod.rs`, `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs` |
| **STEP 56F** | **COMPLETED** (`d58577f`) | `/goal` | Update `CHANGELOG.md` `[Unreleased]` for Phase 37–38 hardening fixes (`TASK-0195` closed) | `CHANGELOG.md` |
| **STEP 57A** | **COMPLETED** (`d646f71`) | `/goal` | Strengthen `config_dir_env_guard_set_vault_only_restores_disable_keyring` against pre-set `NEBULOUS_DISABLE_KEYRING=1` (`TASK-0196` closed; `TASK-0197` closed) | `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 57B** | **COMPLETED** (`de57d3b`) | `/goal` | Route `pull_repo_with_auth` normal-merge commit path through `advance_head_cas` (`BUG-0066` closed; `TASK-0198` closed; backlog follow-up `BUG-0068`) | `crates/backend_core/src/git_sync/mod.rs` |
| **STEP 57C** | **COMPLETED** (`f5c7f31`) | `/goal` | Roll back written `nebulous.component.toml` files in `ingest_project_directory` when a later manifest write or `write_project` fails (`BUG-0067` closed; `TASK-0199` closed) | `crates/backend_core/src/ingestion/mod.rs` |
| **STEP 57D** | **COMPLETED** (`a355888`) | `/goal` | Update `CHANGELOG.md` `[Unreleased]` for Phase 39 hardening fixes (`TASK-0200` closed) | `CHANGELOG.md` |
| **STEP 58A** | **COMPLETED** (`00f9027`) | `/goal` | Fix Windows CI `core.autocrlf` failure in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` and add `core.autocrlf = "true"` regression test (`TASK-0201` closed) | `crates/backend_core/src/git_sync/mod.rs` |
| **STEP 59A** | **COMPLETED** (`70d2569`) | `/goal` | Update yanked `serde` (`1.0.229` -> `>= 1.0.230`) in `Cargo.lock` and prune unused licenses in `deny.toml` (`TASK-0202` closed) | `Cargo.lock`, `deny.toml` |
| **STEP 59B** | **COMPLETED** (`d8cbb6c`) | `/goal` | Upgrade workspace `thiserror` `1.0` -> `2` and add explicit `.display()` formatting on `TrackerError` `PathBuf` variants (`TASK-0203` closed) | `Cargo.toml`, `Cargo.lock`, `crates/backend_core/src/error.rs` |
| **STEP 59C** | **COMPLETED** (`2a43eb0`) | `/goal` | Align `backend_core` RustCrypto (`aes-gcm 0.11`, `sha2 0.11`) with `ssh-key` to eliminate 14 crypto duplicates (`TASK-0204` closed; advances `TASK-0111`) | `crates/backend_core/Cargo.toml`, `Cargo.lock`, `crates/backend_core/src/crypto/mod.rs` |
| **STEP 59D** | **COMPLETED** (`d2e506e`) | `/boost` | Replace `rand = "0.8"` (`OsRng`) with `getrandom = "0.4"` across `backend_core` to eliminate `getrandom`/`rand_core` duplicates and unused `rand` crates (`TASK-0205` closed; advances `TASK-0111`) | `crates/backend_core/Cargo.toml`, `Cargo.lock`, `crates/backend_core/src/crypto/mod.rs`, `crates/backend_core/src/crypto/keys.rs`, `crates/backend_core/src/storage/id.rs`, `crates/backend_core/tests/credential_hygiene.rs` |
| **STEP 59E** | **COMPLETED** (`13a10fb`) | `/goal` | Upgrade `notify` `6` -> `8` and disable unused `arboard` `image-data` feature to remove `bitflags`/`mio`/`miniz_oxide` duplicates and `windows-sys 0.48.0` (`TASK-0206` closed) | `crates/backend_core/Cargo.toml`, `crates/nebulous_cli/Cargo.toml`, `Cargo.lock`, `crates/backend_core/src/watcher/mod.rs` |
| **STEP 59F** | **COMPLETED** (`818b511`) | `/goal` | Sync `CHANGELOG.md` `[Unreleased]` for Phase 41 supply-chain remediation and run full `--locked` + `cargo deny` gate (`TASK-0207` closed) | `CHANGELOG.md` |
| **STEP 60A** | **COMPLETED** (`72c7a60`) | `/goal` | Add `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options` (`complete_previous`) in `backend_core` (`TASK-0213` closed; `FEAT-0009`/`FEAT-0008` closed) | `crates/backend_core/src/workflow/lifecycle.rs`, `crates/backend_core/src/workflow/mod.rs`, `crates/backend_core/src/lib.rs`, `crates/backend_core/tests/workflow_integration.rs` |
| **STEP 60B** | **COMPLETED** (`db82007`) | `/goal` | Add `--complete-previous` flag to `neb stage` and `neb phase use` in `nebulous_cli` (`TASK-0214` closed; `FEAT-0009` closed) | `crates/nebulous_cli/src/args.rs`, `crates/nebulous_cli/src/commands/mod.rs`, `crates/nebulous_cli/src/lib.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 60C** | **COMPLETED** (`74fda93`) | `/boost` | Expose `list_stages`, `set_active_stage`, and `move_item_stage` MCP tools in `McpServer` (`24 -> 27` tools; `TASK-0215` closed; `FEAT-0008` closed; backlog follow-up `BUG-0069`) | `crates/backend_core/src/mcp/mod.rs`, `crates/backend_core/tests/mcp_protocol.rs`, `crates/nebulous_cli/tests/cli_integration.rs` |
| **STEP 60D** | **COMPLETED** (`06ec90c`) | `/goal` | Document `--complete-previous` and the 3 lifecycle stage MCP tools in `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, and `CHANGELOG.md` (`TASK-0216` closed) | `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md` |
| **STEP 61A** | **COMPLETED** (`901be33`) | `/goal` | Harden `deny.toml` for transitive RUSTSEC coverage (`unmaintained = "all"`, `unsound = "all"`) and verify zero `license-not-encountered` warnings (`TASK-0217` closed; `TASK-0212` closed) | `deny.toml` |
| **STEP 61B** | **COMPLETED** (`87b4067`) | `/goal` | Update `.github/workflows/release.yml` (`prerelease: ${{ contains(github.ref_name, '-') }}`, add `scripts/check-neutral.sh`) and verify `ci.yml`/`security.yml`/`release.yml` parity (`TASK-0218` closed; backlog follow-up `TASK-0220`) | `.github/workflows/release.yml` |
| **STEP 61C** | **COMPLETED** (`30c85f7`) | `/goal` | Reconcile `.rocket/components/scripts.toml`, `.rocket/components/scripts.md`, and `.rocket/components/backend_core.md` and verify `rktb audit --strict` (`TASK-0219` closed) | `.rocket/components/scripts.toml`, `.rocket/components/scripts.md`, `.rocket/components/backend_core.md` |


### Future phases

Outlines only (goal, target Nebulous stage, stage transitions, done criteria, and step titles). `/phase-plan` writes the contract step blocks just before each phase starts.

- **Post-Phase 44 `[USER]` Release & Verification (`v0.2.1`, `Nebulous stage: post_production`):**
  - Push release commit/PR to `main` and confirm `ci.yml` (Linux/macOS/Windows) and `security.yml` pass.
  - Ensure protected GitHub environment `mcp-registry` with required reviewer is configured.
  - Tag `v0.2.1` on the merged `main` commit and push `v0.2.1`.
  - Confirm GitHub Release `v0.2.1` publishes as **non-prerelease** (`prerelease: false`, marked `Latest`) with `.tar.gz`, `.sha256`, and `nebulous-mcp-v0.2.1-linux-x86_64.mcpb`.
  - Inspect the released `.mcpb` (`TASK-0107`), approve `publish-registry`, and verify the live MCP Registry listing for `io.github.TheInfoMoose/nebulous` at `0.2.1` (`TASK-0108`).
  - **Stage transition rule (future):** Stay in `post_production` for patch/hardening follow-ups; return to `production` (`neb stage production`) only when opening a new minor/major feature cycle (e.g., `v0.3.0`).

- **Future maintenance phases (as prioritized after `v0.2.1`):**
  - `backlog` items (`BUG-0068` fast-forward `advance_head_cas` + checkout rollback, `BUG-0069` MCP `move_item_stage` `dry_run` `read_phase` validation, `TASK-0220` SemVer `-` pre-release support in `release-check.sh`/`bump-version.sh` + `publish-registry` guard).
  - Parked upgrades & refactors (`TASK-0111` `ssh-key` `0.7.0` stable once published, `TASK-0085` `jiff` 1.0, `TASK-0086` stagnant pending warnings, `TASK-0094` MCP `2026-07-28` `server/discover`, `TASK-0110` KDF migration, `TASK-0113` `commands/mod.rs` split, `TASK-0116` `lib.rs` wildcard re-exports).

### Open Questions

**Recorded decisions (2026-11-25, user):**
- **Workflow adoption:** Adopted `**Workflow:** phased`, archived Phases 1–24 step blocks to `archive/STEPPED_IMPLEMENTATION_PLAN_phases_1_24.md`, and scheduled `.orrery/`/phased alignment + `AUD-09`/`BUG-0016` first in Phase 26.
- **Priority & Phase 25:** Priority shifted to audit bug fixes and regression aversion; remaining Phase 25 (`STEP 43C–43F` + `v0.2.0` MCP Registry release) is deferred to Phase 35.
- **Refactor boundary:** Bug fixes, security/stability hardening, and regression tests run first; pure structural refactors (`AUD-28` `commands/mod.rs` split, `AUD-15` `ssh-key` RC, `AUD-33` `lib.rs` wildcard re-exports) stay parked.
- **Scope lapse (`AUD-11`):** Deferred to isolated Phase 34 so bug-fix phases remain strictly non-breaking and regression-averse.

**Recorded decisions (2026-11-26, user):**
- **Phase 28 scope:** Fold `BUG-0033` (Phase 27 read-only registry regression) into Phase 28 alongside the 5 Security Hardening steps (6 steps total); defer `BUG-0034` (sibling component RMW write locks) to Phase 30/31.
- **`AUD-13` / `TASK-0110` KDF migration:** Keep `NEBULOUS_VAULT_MASTER_KEY` KDF migration parked; Phase 28 executes only the non-breaking zeroize + SSH passphrase guard slice.

**Recorded decisions (2026-11-27, user):**
- **Phase 29 scope:** Combined 6-step Phase 29 folding Phase 28 fallout (`BUG-0035`/`BUG-0036`, re-split `STEP 46F` as `STEP 47B`, and test defects `BUG-0037`/`BUG-0038`) ahead of Git Sync & Documented Commit Atomicity (`BUG-0014`, `BUG-0004`, `BUG-0015`).

**Recorded decisions (2026-11-28, user):**
- **Phase 30 scope:** Fold medium-severity Phase 29 follow-up `BUG-0039` (`pull_repo_with_auth` dirty workdir rollback on reconcile failure) into Phase 30 alongside the 5 planned Core Resilience steps (`BUG-0024`, `BUG-0025`, `BUG-0026`+`TASK-0093`, `BUG-0030`, `BUG-0032`); keep low-severity Phase 29 follow-ups `BUG-0040`–`BUG-0043` parked.
- **Phase 31 scope:** Fold both medium-severity Phase 30 follow-ups (`BUG-0044` scoped merge rollback + `BUG-0045` MCP active-phase `orrery` step disambiguation) into Phase 31 alongside MCP Protocol & Tool Contract Hardening (`BUG-0021`, `BUG-0034`); keep low-severity Phase 30 follow-ups `BUG-0046`/`BUG-0047` parked.

**Recorded decisions (2026-11-30, user):**
- **Phase 32 scope:** Fold both Phase 31 review follow-ups (`BUG-0048` medium + `BUG-0049` low) into `STEP 50A` alongside the 5 planned Phase 32 CLI & TUI stability steps (`STEP 50B`–`STEP 50F`, 6 steps total); keep older low-severity items (`BUG-0040`–`BUG-0043`, `BUG-0046`, `BUG-0047`) parked.
- **Phase 33 scope:** Combined 6-step Phase 33 (`STEP 51A`–`STEP 51F`) resolving Phase 32 review follow-ups (`BUG-0050` high, `BUG-0051` medium, `BUG-0052` low, `BUG-0053` low) alongside planned Phase 33 CI/release/scripts hardening (`TASK-0112` / `AUD-16`) and documentation/help parity (`TASK-0114` / `AUD-29`); keep `BUG-0054` (low) and older low-severity items parked.

**Recorded decisions (2026-12-01, user):**
- **Phase 34 scope & `AUD-11` / `TASK-0109` Suite-3 MCP tools:** Neutralize in place (non-breaking): keep the 4 Suite-3 MCP tools (`record_rolling_update`, `record_verification_run`, `pin_stable_release`, `rollback_to_pinned_release`), their JSON schemas, and `ComponentType` variants working with neutral wording and `"cargo"` default dependency kind; scrub leftover OS/ISO/GUI tokens (`orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, `build_iso.sh`, OS-builder prose) across source, tests, and docs; decouple `TrackerError::UnsupportedSchema` from `neb`; expand `scripts/check-neutral.sh` to guard against re-introduction.
- **Phase 33 review follow-ups:** Fold both `BUG-0055` (medium TUI 120-col footer regression) and `BUG-0056` (low MCP `rollback_to_pinned_release` `dry_run` explicit `item_id` validation) into Phase 34 (`STEP 52A`–`52B`); keep older low-severity items parked.

**Recorded decisions (2026-12-01, Phase 35, user):**
- **Phase 35 scope:** Combined 6-step Phase 35 (`STEP 53A`–`STEP 53F`) folding Phase 34 review follow-ups (`BUG-0057` MCP `git_commit_documented` `dry_run: true` explicit `item_id` validation, `BUG-0058` TUI `status_message` footer responsive clipping, and `BUG-0028` remaining hardcoded `[1/2/3]` hints) ahead of the 4 `v0.2.0` MCP Registry & `.mcpb` release steps (`TASK-0103`–`TASK-0106`, resuming deferred `STEP 43C`–`43F`).
- **Workspace hygiene before staging:** Remove the stale Nov 20 untracked `mcpb/manifest.json` and `server.json` before staging Phase 35 so `STEP 53C` creates and commits them cleanly through `phased-step.sh`.
- **Workflow action pinning:** Keep every GitHub Action in `.github/workflows/release.yml` pinned to a 40-char commit SHA (`actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0`, `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4`, `sigstore/cosign-installer@6f9f17788090df1f26f669e9d70d6ae9567deba6 # v4.1.2`).

**Recorded decisions (2026-12-01, Phase 36, user):**
- **Phase 36 scope:** Focused 5-step pre-`v0.2.0` phase (`STEP 54A`–`STEP 54E`) combining both active CI matrix blockers (`RUSTSEC-2026-0620` `curve25519-dalek 5.0.0 -> >= 5.1.0` on Ubuntu `cargo deny`, and Windows `cargo clippy --all-targets` failures in `storage_integration.rs` + `credential_hygiene.rs`) with both Phase 35 MCP review follow-ups (`BUG-0060` explicit `--root` fallback hazard for `.mcpb` and `BUG-0059` `git_commit_documented` `dry_run: true` validation) and `CHANGELOG.md` `[Unreleased]` sync; keep older low-severity parked items (`BUG-0040`–`BUG-0043`, `BUG-0046`, `BUG-0047`, `BUG-0054`) parked.

**Recorded decisions (2026-12-01, Phase 37, user):**
- **Phase 37 scope:** 6-step low-severity parked bug sweep (`STEP 55A`–`STEP 55F`) clearing all 7 remaining pending `backend_core` bugs (`BUG-0040`, `BUG-0041`, `BUG-0042`, `BUG-0043`, `BUG-0046`, `BUG-0047`, `BUG-0054`); keep parked tasks (`TASK-0085`, `TASK-0086`, `TASK-0094`, `TASK-0110` KDF migration, `TASK-0111`, `TASK-0113`, `TASK-0116`) parked.

**Recorded decisions (2026-12-02, Phase 38, user):**
- **Phase 38 scope:** 6-step hardening and changelog phase (`STEP 56A`–`STEP 56F`) resolving all 5 Phase 37 review follow-ups (`BUG-0061`–`BUG-0065`) and syncing `CHANGELOG.md` `[Unreleased]` ahead of `v0.2.0`; keep parked tasks (`TASK-0085`, `TASK-0086`, `TASK-0094`, `TASK-0110`, `TASK-0111`, `TASK-0113`, `TASK-0116`, `TASK-0122`) parked.

**Recorded decisions (2026-12-02, Phase 39, user):**
- **Phase 39 scope:** 4-step hardening and changelog phase (`STEP 57A`–`STEP 57D`) resolving all 3 Phase 38 review follow-ups (`TASK-0196`, `BUG-0066`, `BUG-0067`) and syncing `CHANGELOG.md` `[Unreleased]` ahead of `v0.2.0`; keep older parked tasks (`TASK-0085`, `TASK-0086`, `TASK-0094`, `TASK-0110`, `TASK-0111`, `TASK-0113`, `TASK-0116`, `TASK-0122`) parked.

**Recorded decisions (2026-12-03, Phase 40, user):**
- **Phase 40 scope:** Surgical 1-step pre-`v0.2.0` Windows CI blocker fix (`STEP 58A`) resolving `git_sync::tests::pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` (`crates/backend_core/src/git_sync/mod.rs:3435`) failing on `windows-latest` (GitHub Actions run `47119816173`) due to global `core.autocrlf=true`, while keeping `backlog` (`BUG-0068`) and older parked tasks parked until after `v0.2.0`. No `CHANGELOG.md` entry is needed because the fix is test-only.

**Recorded decisions (2026-12-14, Phase 41, user):**
- **Phase 41 scope:** 6-step post-`v0.2.0` supply-chain and RustSec remediation (`STEP 59A`–`STEP 59F`) resolving the yanked `serde 1.0.229` CI failure, removing unused `deny.toml` license allowances (`Unicode-DFS-2016`, `WTFPL`), and eliminating all 21 directly removable duplicate warnings and unused dependency artifacts (`thiserror 1`, `aes-gcm 0.10`/`sha2 0.10` dual RustCrypto stack, `rand 0.8` `OsRng` wrapper, `notify 6` legacy stack, and unused `arboard` `image-data` feature). The 13 remaining transitive duplicates (`syn`, `foldhash`, `hashbrown`, `windows-sys` `0.59`/`0.60`/`0.61`, `windows-targets`, and 8× `windows_*`) are verified necessary upstream dependencies of active features (`clap`, `ratatui`/`crossterm`, Linux Wayland clipboard via `arboard`/`wl-clipboard-rs`, `fd-lock`, and `keyring 3`) and are intentionally left visible without `[bans].skip` suppression. Advances `TASK-0111` (dual RustCrypto split resolved; `TASK-0111` remains open only for `ssh-key` `0.7.0-rc.11` -> stable `0.7.0`).

**Recorded decisions (2026-12-16, Phase 42, user):**
- **Phase 42 scope & lifecycle stage transition:** Transition active Nebulous stage `post_production -> production` to open the next feature cycle (`v0.3.0` work) implementing `FEAT-0008` (MCP `list_stages`, `set_active_stage`, `move_item_stage` tools with `dry_run: true` defaults on mutations) and `FEAT-0009` (`--complete-previous` on `neb stage` and `neb phase use` backed by `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options`), plus docs and `CHANGELOG.md` sync (`STEP 60A`–`STEP 60D`). Keep `backlog` items (`TASK-0212`, `BUG-0068`) and older parked maintenance/refactor tasks (`TASK-0085`, `TASK-0086`, `TASK-0094`, `TASK-0110`, `TASK-0111`, `TASK-0113`, `TASK-0116`) parked for later phases.

**Recorded decisions (2026-12-27, v0.2.1 roadmap, user):**
- **v0.2.1 non-prerelease roadmap (Options 1A, 2A, 3A):** Transition Nebulous stage `production -> post_production` (`neb stage post_production --complete-previous`) at Phase 43 staging; split work into Phase 43 (RUSTSEC transitive `deny.toml`, CI & `release.yml` non-prerelease SemVer hyphen fix + `check-neutral.sh`, `.rocket/` metadata sync, close stale `TASK-0212`) and Phase 44 (in-place `README.md`, `docs/USAGE.md`, and `docs/ARCHITECTURE.md` alignment with `documentation-policy.md`, `CHANGELOG.md` backfill for Dec 17/27 security fixes including `git2 0.22.0` / `RUSTSEC-2026-0706`, and `scripts/bump-version.sh 0.2.1`), followed by `[USER]` tag/push/MCP Registry verification (`TASK-0107`, `TASK-0108`). Keep `ssh-key 0.7.0-rc.11` unless `0.7.0` stable is published, and keep `backlog` (`BUG-0068`, `BUG-0069`) and parked tasks parked.

**Open before future phases:**
- None currently open before Phase 44 staging.

### Parked

Tracked in neb: `neb list --status pending`. Reviewed at phase end; only picked items become steps.

**Explicitly parked for regression aversion (2026-11-25):**
- `TASK-0113` (`AUD-28`): Split monolithic `commands/mod.rs` (3,146 LOC), reconcile overlapping `sync`/`stage` commands, and wire/drop hidden `--use` flag.
- `TASK-0111` (`AUD-15`): Pre-release `ssh-key 0.7.0-rc.11` dual RustCrypto stack (revisit when `ssh-key 0.7.0` is stable).
- `TASK-0116` (`AUD-33` API-surface slice): Replace wildcard `pub use <mod>::*;` re-exports in `crates/backend_core/src/lib.rs` (test-suite `env::set_var` hazards and missing regression tests are scheduled in Phases 26–30).
- `TASK-0085` (`jiff` 1.0), `TASK-0086` (pending items in stagnant warnings), `TASK-0094` (MCP `2026-07-28` `server/discover` handshake).

---

## Phase 26 Step Contracts

### STEP 44A: Update `url` (`>= 2.5.9`) in `Cargo.lock` (`RUSTSEC-2026-0592`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 44A: Update `url` in `Cargo.lock` to `>= 2.5.9` so `RUSTSEC-2026-0592` is resolved and `cargo deny` passes cleanly (`BUG-0008` / `AUD-01`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.lock
READ_ONLY_REFS:
  - deny.toml:1-42
  - Cargo.toml:1-60
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Cargo.toml, deny.toml, or any source file. Do not add advisory ignores to deny.toml. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Advance `url` in `Cargo.lock` from `2.5.8` to `>= 2.5.9` so `RUSTSEC-2026-0592` is eliminated and `cargo deny check advisories bans licenses sources` exits 0 with zero ignores.

Contract & Behavior:
  1. `Cargo.lock`: run `cargo update -p url` (and only `url`) so every `url` package entry in `Cargo.lock` has version `>= 2.5.9`. Do not bump unrelated dependencies.
  2. `deny.toml` remains unchanged (`ignore = []`).

Must still work:
  - Workspace formatting, clippy (`-D warnings`), and all unit/integration tests (`cargo test --workspace`).
  - `git2` remote URL parsing and credential hygiene tests.

Drops: none

Tests:
  - Lockfile check: parse `Cargo.lock` and verify every `url` package entry has semantic version `>= (2, 5, 9)` -> passes.
  - Advisory gate: `cargo deny check advisories bans licenses sources` -> exits 0 with zero advisories.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c 'import tomllib; pkgs=[p["version"] for p in tomllib.loads(open("Cargo.lock").read())["package"] if p["name"]=="url"]; assert pkgs and all(tuple(int(x) for x in v.split(".")) >= (2, 5, 9) for v in pkgs), pkgs' && cargo deny check advisories bans licenses sources

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 44B: Fix `scripts/phased-step.sh` `code_stamp()`, portable `find`, and `ALLOWED` backtick stripping

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 44B: Make `scripts/phased-step.sh` survive clean/`.tracker/`-only trees under `set -euo pipefail`, remove GNU-only `find -printf`, and strip Markdown backticks in `ALLOWED_FILES` extraction (`BUG-0016` / `AUD-09`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/phased-step.sh
  - scripts/validate-step.sh
READ_ONLY_REFS:
  - docs/codebase-audit-report.md:124-134 (AUD-09)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change step-block tag names, commit message format, or amendment rules. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure `scripts/phased-step.sh` never aborts on clean or `.tracker/`-only trees, runs portably on macOS/BSD `find`, and strips surrounding backticks from `ALLOWED_FILES` entries in both `scripts/phased-step.sh` and `scripts/validate-step.sh`.

Contract & Behavior:
  1. `scripts/phased-step.sh` (`code_stamp()`): under `set -euo pipefail`, must exit 0 and output a 64-char SHA-256 hex digest even when `fingerprint` produces zero non-`.tracker/` lines (empty output or `.tracker/`-only paths). Non-`.tracker/` lines must still be hashed identically.
  2. `scripts/phased-step.sh` (`tracker_items()`): replace GNU-only `find ... -printf '%h\n'` with a POSIX/BSD-portable implementation that emits the same sorted unique item IDs from `.tracker/phases/*/domains/*/items/*/item.toml`.
  3. `scripts/phased-step.sh` and `scripts/validate-step.sh` (`ALLOWED` extraction): strip leading/trailing backticks (`` ` ``) from each extracted path token so `` - `crates/foo.rs` `` resolves to `crates/foo.rs`, while leaving plain paths, globs, and `(NEW)` handling unchanged.

Must still work:
  - `bash -n scripts/phased-step.sh` and `bash -n scripts/validate-step.sh`.
  - Normal `phased-step.sh` `start`, `check`, `commit`, `defer`, `status`, and `new-phase` flows on steps with code changes.
  - Existing unquoted `ALLOWED_FILES` paths, globs, and `Cargo.lock` auto-inclusion.

Drops: none

Tests:
  - `code_stamp_tracker_only`: invoke `code_stamp()` under `set -euo pipefail` with a `.tracker/`-only `fingerprint()` output -> exits 0 and emits a 64-character SHA-256 hex digest.
  - `tracker_items_portable`: verify `scripts/phased-step.sh` contains no `-printf` flag and parses `.tracker` item IDs cleanly.
  - `allowed_backtick_strip`: feed `` - `crates/backend_core/src/lib.rs` (NEW) `` into the `ALLOWED` extraction pipeline -> emits `crates/backend_core/src/lib.rs` without backticks.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/phased-step.sh && bash -n scripts/validate-step.sh && ! grep -q -- '-printf' scripts/phased-step.sh && bash -c 'set -euo pipefail; eval "$(sed -n "/^code_stamp()/,/^}/p" scripts/phased-step.sh)"; fingerprint() { printf "deadbeef  .tracker/project.toml\n"; }; stamp="$(code_stamp)"; test ${#stamp} -eq 64'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 44C: Align `.orrery/skills/repo-rules.md` and `.gitignore` with phased workflow

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 44C: Update `.orrery/skills/repo-rules.md` and `.gitignore` to remove stale `/workspace/`, `"release tracker"`, and `"Argon block"` drift and align with `**Workflow:** phased` (`TASK-0115` / `AUD-30`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .orrery/skills/repo-rules.md
  - .gitignore
READ_ONLY_REFS:
  - .orrery/project.toml:1-40
  - .phased/plan-header.md:1-47
  - docs/codebase-audit-report.md:331-338 (AUD-30)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Rust source files, STEPPED_IMPLEMENTATION_PLAN.md, or .tracker/. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Align `.orrery/skills/repo-rules.md` with the phased workflow and neutral project identity, and ensure `.gitignore` does not ignore the canonical `STEPPED_IMPLEMENTATION_PLAN.md` file.

Contract & Behavior:
  1. `.orrery/skills/repo-rules.md`:
     - Describe Nebulous neutrally as a CLI/TUI-first, local-first, Git-backed project, bug, and task tracker (`neb`), removing `"release tracker"`.
     - Replace `/workspace/docs/USAGE.md`, `/workspace/docs/ARCHITECTURE.md`, and `/workspace/STEPPED_IMPLEMENTATION_PLAN.md` with repo-relative paths (`docs/USAGE.md`, `docs/ARCHITECTURE.md`, `STEPPED_IMPLEMENTATION_PLAN.md`).
     - Replace `"Argon block"` with `"step block"` and note that Neon files side findings/bugs as pending `neb` items rather than editing `.tracker/` by hand.
     - Retain all existing rules (gates, neutrality check, no edits outside repo or to plan file, placeholder test data).
  2. `.gitignore`: ensure `STEPPED_IMPLEMENTATION_PLAN.md` is not ignored (remove the `# Dev md files` / `STEPPED_IMPLEMENTATION_PLAN.md` ignore entry if still present) and keep all Rust/tracker/OS ignore rules intact.

Must still work:
  - `bash scripts/check-neutral.sh` exits 0.
  - Existing `.gitignore` rules for `/target/`, `**/*.rs.bk`, `/.tracker/.timer.toml`, `/.tracker/.timer.toml.bak`, OS, and editor files.

Drops: none

Tests:
  - `repo_rules_phased_alignment`: inspect `.orrery/skills/repo-rules.md` -> no `/workspace/`, no `release tracker`, no `Argon block`, and references repo-relative `STEPPED_IMPLEMENTATION_PLAN.md` and `docs/USAGE.md`.
  - `gitignore_allows_plan`: `git check-ignore STEPPED_IMPLEMENTATION_PLAN.md` -> exits 1 (not ignored).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && ! grep -qE '/workspace/|release tracker|Argon block' .orrery/skills/repo-rules.md && grep -q 'STEPPED_IMPLEMENTATION_PLAN.md' .orrery/skills/repo-rules.md && ! git check-ignore -q STEPPED_IMPLEMENTATION_PLAN.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 44D: Fix `docs/USAGE.md` removed `--all` examples on `neb git commit` and `neb sync`

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 44D: Replace removed `--all` flags on `neb git commit` and `neb sync` in `docs/USAGE.md` with valid `--path` and `.tracker/`-only examples (`BUG-0017` / `AUD-10`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - docs/USAGE.md
READ_ONLY_REFS:
  - crates/nebulous_cli/src/args.rs:300-324 (Commands::Sync)
  - crates/nebulous_cli/src/args.rs:686-717 (GitCommand::Commit)
  - crates/nebulous_cli/src/lib.rs:275-290 (cli_rejects_removed_all_flag)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify CLI argument parsing or unrelated sections of docs/USAGE.md. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure every `neb git commit` and `neb sync` example in `docs/USAGE.md` uses supported flags (`--path <FILE>` or `.tracker/`-only default) and never passes the removed `--all` flag.

Contract & Behavior:
  1. `docs/USAGE.md` (§5 Git Operations, lines 165–170):
     - Replace `--all` on the `neb git commit` example with an explicit project-relative `--path <FILE>` example (e.g., `--path crates/backend_core/src/models/item.rs`).
     - Replace `--all` on the `neb sync` example with an explicit `--path <FILE>` example, and note (in comment or example) that omitting `--path` stages and commits `.tracker/` metadata only.
  2. Zero occurrences of `--all` remain anywhere in `docs/USAGE.md`.
  3. Keep neutrality clean on `docs/USAGE.md` (`bash scripts/check-neutral.sh docs/USAGE.md` passes).

Must still work:
  - All other sections and command examples in `docs/USAGE.md`.
  - `bash scripts/check-neutral.sh docs/USAGE.md`.

Drops: none

Tests:
  - `usage_git_examples_valid`: verify `docs/USAGE.md` has zero `--all` occurrences and includes `--path` examples for both `neb git commit` and `neb sync`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh docs/USAGE.md && ! grep -q -- '--all' docs/USAGE.md && grep -qE 'neb git commit.*--path' docs/USAGE.md && grep -qE 'neb sync.*--path' docs/USAGE.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 44E: Replace `std::env::set_var`/`remove_var` in `storage_integration.rs` with explicit-path helpers

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 44E: Replace `std::env::set_var`/`remove_var("NEBULOUS_CONFIG_DIR")` in `crates/backend_core/tests/storage_integration.rs` with `*_in`/`*_from`/`*_to` registry helpers (`TASK-0116` test-hazard slice / `AUD-33`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/storage_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/registry.rs:377-479 (load_global_registry_from, save_global_registry_to, register_project_in, remove_project_in, set_active_project_in)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify production code in crates/backend_core/src/ or weaken any existing test assertions. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate process-global `NEBULOUS_CONFIG_DIR` environment variable mutation in `crates/backend_core/tests/storage_integration.rs` so parallel integration tests run without env-race hazards.

Contract & Behavior:
  1. `crates/backend_core/tests/storage_integration.rs` (`test_ingestion_subpath_duplicate_leaf_ids_and_promote_all`, lines 1456–1479):
     - Remove `std::env::set_var("NEBULOUS_CONFIG_DIR", &cfg_dir)` and `std::env::remove_var("NEBULOUS_CONFIG_DIR")`.
     - Replace `register_project`, `load_global_registry`, `save_global_registry`, `set_active_project`, and `remove_project` with `register_project_in(&cfg_dir, ...)`, `load_global_registry_from(&cfg_dir)`, `save_global_registry_to(&cfg_dir, &loaded_reg)`, `set_active_project_in(&cfg_dir, ...)`, and `remove_project_in(&cfg_dir, ...)`.
  2. Preserve every existing assertion in `test_ingestion_subpath_duplicate_leaf_ids_and_promote_all` (`reg_entry.id == "dupleafworkspace"`, `active_project_id`, `switched.id`, `removed.id`, and final `projects.is_empty()`).
  3. Zero occurrences of `set_var` or `remove_var` remain in `crates/backend_core/tests/storage_integration.rs`.

Must still work:
  - All tests in `crates/backend_core/tests/storage_integration.rs` and the full workspace test suite (`cargo test --workspace`).

Drops: none

Tests:
  - `test_ingestion_subpath_duplicate_leaf_ids_and_promote_all`: runs `register_project_in`, `load_global_registry_from`, `save_global_registry_to`, `set_active_project_in`, and `remove_project_in` against `&cfg_dir` -> passes under `cargo test -p backend_core --test storage_integration` with zero environment mutation.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ! grep -qE 'set_var|remove_var' crates/backend_core/tests/storage_integration.rs && grep -q 'register_project_in' crates/backend_core/tests/storage_integration.rs && grep -q 'load_global_registry_from' crates/backend_core/tests/storage_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 27 Step Contracts

### STEP 45A: Exclude planning, audit, and tracker prose in `scripts/check-neutral.sh`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 45A: Exclude `STEPPED_IMPLEMENTATION_PLAN.md`, `docs/codebase-audit-report.md`, and `.tracker/` from default repo-wide scans in `scripts/check-neutral.sh` so Ubuntu CI passes while keeping source, tests, scripts, and user docs enforced (`TASK-0123`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/check-neutral.sh
READ_ONLY_REFS:
  - .github/workflows/ci.yml (Ubuntu neutrality gate invocation)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not relax `PATTERN`, add entries to `ALLOWLIST`, or weaken explicit-file checks when arguments are passed to `scripts/check-neutral.sh`. Never touch the forbidden path listed in the plan header.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Restore a passing repo-wide `bash scripts/check-neutral.sh` gate on Ubuntu CI without weakening neutrality enforcement on Rust source, tests, scripts, CI workflows, or user-facing documentation (`README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`).

Contract & Behavior:
  1. `scripts/check-neutral.sh` (default `no_args == 1` `git ls-files` filter):
     - Extend the `grep -vE` exclusion filter to skip `^STEPPED_IMPLEMENTATION_PLAN\.md$`, `^docs/codebase-audit-report\.md$`, and `^\.tracker/` in addition to the existing `^archive/`, `^Cargo\.lock$`, and `^scripts/check-neutral\.sh$` exclusions.
     - Keep `PATTERN` and the empty `ALLOWLIST` unchanged.
     - Keep explicit-argument mode (`bash scripts/check-neutral.sh <file> ...`) unchanged so passing any file path directly still scans that file and fails on missing files or hits.
  2. Running `bash scripts/check-neutral.sh` with no arguments from repo root must exit `0` and print `check-neutral: OK (0 allowlisted file(s), 0 line(s) left to scrub)`.

Must still work:
  - `bash scripts/check-neutral.sh README.md docs/USAGE.md` exits `0`.
  - `bash scripts/check-neutral.sh` fails (non-zero) when given an explicit file containing a forbidden token or a nonexistent path.
  - All Rust source, tests, scripts, workflows, and user docs remain scanned in default no-arg mode.

Drops: none

Tests:
  - Shell verification in `POST_GATE`: `bash -n scripts/check-neutral.sh` and `bash scripts/check-neutral.sh` exit `0` on the current repository.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/check-neutral.sh && bash scripts/check-neutral.sh

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 45B: Fix `move_item_to_phase` to remove `TASK-*` stubs via `ScopeItems::remove_id`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 45B: Fix `remove_item_from_parent_indexes` in `crates/backend_core/src/workflow/lifecycle.rs` to use `ScopeItems::remove_id` so moving `TASK-*` items leaves zero ghost stubs, with a regression test (`BUG-0012` / `AUD-05`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/workflow/lifecycle.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/scope.rs:85-105 (ScopeItems::remove_id)
  - crates/backend_core/src/workflow/lifecycle.rs:920-1043 (move_item_to_phase, remove_item_from_parent_indexes, sync_parent_indexes_for_item)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public signatures on `TrackerStorage`, `ScopeItems`, or `ItemLocation`. Never touch the forbidden path listed in the plan header.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Moving a `TASK-*` item between phases removes its stub from the source `scope.toml`, updates the source `phase.toml` summary counts accurately, inserts it into the target phase, and keeps subsequent lookups working without requiring `reconcile_indexes`.

Contract & Behavior:
  1. `crates/backend_core/src/workflow/lifecycle.rs` (`remove_item_from_parent_indexes`):
     - Replace the manual `.bugs.retain(...)` and `.features.retain(...)` calls with `scope_manifest.items.remove_id(item_id);` so all `ItemType` variants (`Bug`, `Feature`, `Task`) are removed uniformly, matching `sync_parent_indexes_for_item`.
     - Preserve writing the updated `scope.toml` and recomputing the source `phase.toml` summary via `recompute_phase_summary_with_scope`.

Must still work:
  - Moving `BUG-*` and `FEAT-*` items across phases (existing move tests in `workflow_integration.rs`).
  - Active timer `phase_id` update when moving the item with an active timer.

Drops: none

Tests:
  - `move_task_between_phases_removes_source_stub_and_updates_summary` in `crates/backend_core/tests/workflow_integration.rs`: create a `TASK-*` item in `pre_production`/`inbox` via `create_item`, call `move_item_to_phase(&task_id, "production")` -> source `scope.toml` `items.tasks` does not contain `task_id`, source `phase.toml` `summary.total_items == 0`, target `scope.toml` `items.tasks` contains `task_id`, target `phase.toml` `summary.total_items == 1`, and `load_item_detail_by_id(&task_id)` succeeds with `phase_id == "production"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'remove_id(item_id)' crates/backend_core/src/workflow/lifecycle.rs && grep -q 'fn move_task_between_phases_removes_source_stub_and_updates_summary' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 45C: Canonicalize `HELD_WRITE_LOCKS` and `PROJECT_CACHE` keys

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 45C: Canonicalize the thread-local `HELD_WRITE_LOCKS` and `PROJECT_CACHE` key in `crates/backend_core/src/storage/mod.rs` so mixed relative/unnormalized/canonical `TrackerStorage` instances never self-deadlock on the same thread (`BUG-0013` / `AUD-06`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/tests/storage_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/mod.rs:32-70 (HELD_WRITE_LOCKS, PROJECT_CACHE, ReentrantLockGuard)
  - crates/backend_core/src/storage/mod.rs:489-556 (lock_path, holds_write_lock, with_write_lock_timeout)
  - crates/backend_core/src/storage/mod.rs:719-767 (read_project, write_project)
  - crates/backend_core/src/storage/mod.rs:1339-1384 (canonicalize_existing_prefix)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change the public return value of `TrackerStorage::lock_path(&self)` or weaken `PROJECT_DISK_READS` caching tests. Never touch the forbidden path listed in the plan header.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Nested same-thread `with_write_lock` / `with_write_lock_timeout` calls across two `TrackerStorage` instances pointing to the same `.tracker/` directory via different path spellings (e.g., canonical `discover` vs relative or `./` unnormalized `new`/`from_tracker_dir`) re-enter immediately without timing out and share the same `PROJECT_CACHE` entry.

Contract & Behavior:
  1. `crates/backend_core/src/storage/mod.rs`:
     - Add a single internal helper (e.g. `fn lock_key(&self) -> PathBuf`) that derives the canonicalized lock/cache key from `canonicalize_existing_prefix(&self.tracker_dir)` (falling back to `lexical_normalize_path(&self.tracker_dir)` if canonicalization errors) joined with `LOCK_FILE_NAME`.
     - Use that canonical key consistently in `holds_write_lock`, `with_write_lock_timeout` (both the reentrancy check and `ReentrantLockGuard::acquire`), `read_project`, and `write_project` (cache insert and error-path removal).
     - Keep `pub fn lock_path(&self) -> PathBuf` returning `self.tracker_dir.join(LOCK_FILE_NAME)` unchanged.

Must still work:
  - Existing lock timeout between distinct threads (`write_lock_times_out_when_contended`), error release (`write_lock_propagates_error_and_releases_lock`), and `project.toml` cache tests (`create_item_reads_project_toml_at_most_twice`, `project_cache_is_dropped_when_lock_releases`, `write_inside_lock_updates_cache`).
  - Locking before `.tracker/` exists on disk (`create_tracker_dir_all` inside `with_write_lock_timeout`).

Drops: none

Tests:
  - `nested_write_lock_with_mixed_path_spellings_is_reentrant` in `crates/backend_core/tests/storage_integration.rs`: initialize a tracker in a temp dir, construct `storage_canon = TrackerStorage::discover(temp.path())` and `storage_unnorm = TrackerStorage::new(temp.path().join("."))` (plus a `from_tracker_dir` variant with `.`), verify `storage_canon.with_write_lock(|_| storage_unnorm.with_write_lock_timeout(Duration::from_millis(200), |s| { let mut p = s.read_project()?; p.project.name = "updated".to_string(); s.write_project(&p)?; Ok(()) }))` succeeds without `LockTimeout` and `storage_canon.read_project()` inside the outer lock observes `"updated"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn nested_write_lock_with_mixed_path_spellings_is_reentrant' crates/backend_core/tests/storage_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 45D: Reject symlinked `.tracker/` roots and harden Unix tracker opens with `O_NOFOLLOW`

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 45D: Reject symlinked `.tracker/` roots in `TrackerStorage::discover` and `guard_tracker_path`, harden Unix tracker file/lock opens with `O_NOFOLLOW`, and add containment regression tests (`BUG-0010` / `AUD-03`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/Cargo.toml
  - Cargo.lock
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/tests/path_containment.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/mod.rs:212-250 (TrackerStorage::discover)
  - crates/backend_core/src/storage/mod.rs:417-470 (guard_tracker_path, read_tracker_file, write_tracker_file, create_tracker_dir_*)
  - crates/backend_core/src/storage/mod.rs:507-556 (with_write_lock_timeout)
  - crates/backend_core/src/storage/mod.rs:1281-1384 (contained_path, resolve_contained, canonicalize_existing_prefix)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not weaken existing path containment checks or reject trackers whose ancestor directories (e.g. macOS `/var -> /private/var`) contain symlinks when `.tracker` itself is a real directory. Never touch the forbidden path listed in the plan header.

[PRE_GATE]
grep -q 'nested_write_lock_with_mixed_path_spellings_is_reentrant' crates/backend_core/tests/storage_integration.rs

[MUTATION_SPEC]
Goal: A symlinked `.tracker` root directory can no longer bypass `discover` or `guard_tracker_path` containment checks, and Unix tracker file reads and lock opens refuse final-component symlinks at the kernel open boundary via `O_NOFOLLOW`.

Contract & Behavior:
  1. `crates/backend_core/Cargo.toml` + `Cargo.lock`:
     - Add `libc = "0.2"` under `[target.'cfg(unix)'.dependencies]` (already present in `Cargo.lock`; do not add any other crate or change unrelated versions).
  2. `crates/backend_core/src/storage/mod.rs`:
     - `TrackerStorage::discover`: check `fs::symlink_metadata` on the `.tracker` candidate (both when `start_dir` itself names a symlinked `.tracker` before canonicalization and when `dir.join(".tracker")` is probed during ancestor walk). If the `.tracker` entry itself is a symlink, return `Err(TrackerError::ValidationError(...))` mentioning `"symlink"` rather than accepting or silently following it.
     - `guard_tracker_path`: before delegating to `contained_path`, check `fs::symlink_metadata(&self.tracker_dir)`; if it exists and `file_type().is_symlink()`, return `Err(TrackerError::ValidationError(...))` mentioning `"symlink"`.
     - Unix `O_NOFOLLOW` hardening: in `read_tracker_file` and `with_write_lock_timeout` (opening `guarded_lock_path`), apply `OpenOptionsExt::custom_flags(libc::O_NOFOLLOW)` under `#[cfg(unix)]` so a race swapping the final component for a symlink fails at `open(2)` instead of following it. Ensure `#[cfg(not(unix))]` builds cleanly with zero unused-import warnings.

Must still work:
  - Legitimate `.tracker/` directories located under symlinked ancestor directories (such as macOS `/var/folders/...` -> `/private/var/folders/...` or a workspace symlink pointing to a repo containing a real `.tracker/` directory).
  - All existing tests in `crates/backend_core/tests/path_containment.rs` and `cargo test --workspace`.

Drops: none

Tests:
  - `symlinked_tracker_root_rejected` in `crates/backend_core/tests/path_containment.rs` (`#[cfg(unix)]`): initialize a real tracker in an outside temp dir, create a workspace dir with `.tracker` symlinked to that outside `.tracker`, and verify:
    1. `TrackerStorage::discover(workspace.path())` returns `Err(TrackerError::ValidationError(_))` mentioning `"symlink"`.
    2. `TrackerStorage::discover(workspace.path().join(".tracker"))` returns `Err(TrackerError::ValidationError(_))` mentioning `"symlink"`.
    3. `TrackerStorage::new(workspace.path())` rejects `read_project()`, `write_item_desc(...)`, and `with_write_lock(...)` with `Err(TrackerError::ValidationError(_))` mentioning `"symlink"`, leaving the outside tracker unmodified.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'O_NOFOLLOW' crates/backend_core/src/storage/mod.rs && grep -q 'fn symlinked_tracker_root_rejected' crates/backend_core/tests/path_containment.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 45E: Lock public `TrackerStorage` mutators, timer quarantine, `tool_pin_stable_release`, and `projects.toml`

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 45E: Acquire `.tracker/.lock` inside public `TrackerStorage` mutators, `read_active_timer` quarantine, and MCP `tool_pin_stable_release`, and add cross-process `projects.lock` `fd_lock` serialization to `models/registry.rs` (`BUG-0020` / `AUD-17`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/src/models/registry.rs
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/storage_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/mod.rs:55-95 (with_vault_lock fd_lock pattern)
  - crates/backend_core/src/storage/mod.rs:274-390 (init)
  - crates/backend_core/src/storage/mod.rs:472-478,746-946,1053-1131 (public mutators, read_active_timer, resolve_phase_and_scope)
  - crates/backend_core/src/models/registry.rs:16-40,374-576 (registry_lock, load/save/register/remove/set_active/credential helpers)
  - crates/backend_core/src/mcp/mod.rs:1971-2050 (tool_pin_stable_release)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public method signatures on `TrackerStorage`, `GlobalProjectRegistry`, or MCP tool schemas. Never touch the forbidden path listed in the plan header.

[PRE_GATE]
grep -q 'symlinked_tracker_root_rejected' crates/backend_core/tests/path_containment.rs

[MUTATION_SPEC]
Goal: All public `TrackerStorage` mutators, corrupt timer quarantine, MCP release pinning, and global `projects.toml` operations are serialized across processes with file locks instead of racing unlocked or relying solely on an in-process mutex.

Contract & Behavior:
  1. `crates/backend_core/src/storage/mod.rs`:
     - Acquire `with_write_lock` inside public mutators: `init` (wrapping the filesystem writes after validation), `ensure_items_dir`, `write_project`, `write_phase`, `write_scope`, `write_item_manifest`, `write_item_desc`, `write_item_detail`, `write_active_timer`, `clear_active_timer`, and `resolve_phase_and_scope`. Keep `pub(crate)` internal helpers unlocked where callers already hold the lock or re-enter cleanly via reentrant `with_write_lock`.
     - In `read_active_timer`: keep the happy path (missing or valid `.timer.toml`) lock-free; when parsing fails, acquire `with_write_lock`, re-check `.timer.toml` (return `Ok(None)` if removed or `Ok(Some(timer))` if a concurrent writer replaced it with valid TOML), and only then call `quarantine_active_timer()` under the lock.
  2. `crates/backend_core/src/models/registry.rs`:
     - Export `pub const GLOBAL_PROJECTS_LOCK_FILE_NAME: &str = "projects.lock";`.
     - Serialize all registry file operations (`load_global_registry_from`, `save_global_registry_to`, `register_project_in`, `remove_project_in`, `set_active_project_in`, `credential_accounts_for_root_in`, `bind_credential_account_in`) with both the in-process `registry_lock()` mutex and a cross-process `fd_lock::RwLock` on sibling `projects.lock` (using `DEFAULT_LOCK_TIMEOUT` and returning `TrackerError::LockTimeout` on contention, matching `with_vault_lock`).
     - For read-only loads (`load_global_registry_from`, `credential_accounts_for_root_in`), if the registry file and its parent directory do not exist yet, return default/empty without creating the parent directory on disk.
     - In `load_registry_unlocked`, when `registry.prune_unsafe_projects()` returns `true`, propagate any error from `save_registry_unlocked(path, &registry)?` instead of discarding it with `let _ = ...`.
  3. `crates/backend_core/src/mcp/mod.rs`:
     - Wrap `tool_pin_stable_release`'s `read_component_manifest`, optional `write_component_manifest`, and `pin_component_release` sequence in a single `storage.with_write_lock(|storage| ...)`.

Must still work:
  - Reentrant nested lock calls inside `create_item`, `reconcile_indexes`, `move_item_to_phase`, `init_standard`, and `PROJECT_DISK_READS` caching (`create_item_reads_project_toml_at_most_twice`).
  - Corrupt `.timer.toml` quarantine tests (`workflow_integration.rs`) and `path_containment.rs` symlink rejections.
  - All existing `registry` and MCP tests (`cli_integration.rs`, `workflow_integration.rs`, `mcp_protocol.rs`).

Drops: none

Tests:
  - `public_mutator_waits_for_write_lock` in `crates/backend_core/tests/storage_integration.rs`: hold `.tracker/.lock` on thread A for ~200ms while thread B calls `storage.write_item_desc(...)` -> thread B blocks until thread A releases the lock, then succeeds and writes the description.
  - `registry_writes_serialize_on_projects_lock` in `crates/backend_core/tests/storage_integration.rs`: hold an exclusive `fd_lock::RwLock` on `<cfg_dir>/projects.lock` on thread A for ~200ms while thread B calls `register_project_in(&cfg_dir, ...)` -> thread B waits until thread A releases `projects.lock`, then succeeds and persists the project entry.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'GLOBAL_PROJECTS_LOCK_FILE_NAME' crates/backend_core/src/models/registry.rs && grep -q 'fn public_mutator_waits_for_write_lock' crates/backend_core/tests/storage_integration.rs && grep -q 'fn registry_writes_serialize_on_projects_lock' crates/backend_core/tests/storage_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 45F: Add `AtomicBool` shutdown signal to `TrackerWatcher::drop` and skip symlinks in `hash_index_files`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 45F: Add an `Arc<AtomicBool>` shutdown signal to `TrackerWatcher::drop` so dropping under lock contention or settlement exits promptly, and skip symlinks in `hash_index_files` (`BUG-0023` / `AUD-20`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/watcher/mod.rs
  - crates/backend_core/tests/watcher_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/mod.rs:505-556 (with_write_lock_timeout)
  - crates/backend_core/src/storage/reconcile.rs:34-40 (reconcile_indexes)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `TrackerWatcher` public method signatures or weaken `echo_path_tests::own_index_echo_matches_through_symlinked_path` (watching through a symlinked root ancestor like macOS `/var`). Never touch the forbidden path listed in the plan header.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Dropping a `TrackerWatcher` always terminates its worker thread promptly (well under 2 seconds) even when `.tracker/.lock` is held by another thread/process or an item directory is mid-settlement, and `hash_index_files` never follows symlinks or loops on directory symlink cycles inside `.tracker/`.

Contract & Behavior:
  1. `crates/backend_core/src/watcher/mod.rs`:
     - Store `shutdown: Arc<AtomicBool>` on `TrackerWatcher` (initialized `false`), set `shutdown.store(true, Ordering::Release)` in `Drop::drop` before dropping `self.watcher` and joining `self.worker`.
     - Check `shutdown.load(Ordering::Acquire)` in the worker loop: on every iteration, during the 50ms debounce loop, during the 300ms settlement loop, and while acquiring `.tracker/.lock` for `auto_reconcile`.
     - For `auto_reconcile`, acquire the write lock in short slices via `storage_for_worker.with_write_lock_timeout(Duration::from_millis(50..100), |s| s.reconcile_indexes())` up to `DEFAULT_LOCK_TIMEOUT` total elapsed, checking `shutdown` on each `Err(TrackerError::LockTimeout { .. })`: if `shutdown` is set, exit the worker loop immediately without waiting the full 30s; if `DEFAULT_LOCK_TIMEOUT` elapses without shutdown, report `reconcile_error = Some(err.to_string())` as before.
     - In `hash_index_files`: inspect `entry.file_type()` (which does not follow symlinks) instead of `path.is_dir()`; skip entries where `file_type.is_symlink()`, recurse only when `file_type.is_dir()`, and hash derived index files only when `file_type.is_file()`.

Must still work:
  - `own_index_echo_matches_through_symlinked_path` (watching a directory accessed via a symlinked ancestor path still matches echo hashes).
  - `reconcile_error_is_reported`, `drop_joins_worker_promptly`, and `external_scope_edit_after_reconcile_is_processed` in `watcher_integration.rs`.

Drops: none

Tests:
  - `drop_stops_promptly_under_contended_write_lock` in `crates/backend_core/tests/watcher_integration.rs`: start `TrackerWatcher`, hold `.tracker/.lock` on a background thread (via `storage.with_write_lock`), trigger a filesystem write under `.tracker/` so the watcher attempts `reconcile_indexes`, sleep briefly so the worker enters lock contention, then `drop(watcher)` -> `drop` returns in `< 2s` while the lock is still held.
  - `hash_index_files_skips_directory_symlink_cycles` in `crates/backend_core/src/watcher/mod.rs` (`#[cfg(all(test, unix))]`): create a temp dir with `scope.toml` and a self-referential directory symlink (`loop_dir -> .`) plus a symlinked `phase.toml` -> `hash_index_files` terminates promptly, includes the real `scope.toml`, and does not include or recurse through either symlink.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'AtomicBool' crates/backend_core/src/watcher/mod.rs && grep -q 'fn drop_stops_promptly_under_contended_write_lock' crates/backend_core/tests/watcher_integration.rs && grep -q 'fn hash_index_files_skips_directory_symlink_cycles' crates/backend_core/src/watcher/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 28 Step Contracts

### STEP 46A: Fix read-only registry lookups, per-path lock map, and read-only prune handling (`BUG-0033`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 46A: Make read-only registry lookups avoid write-opening projects.lock, isolate per-path in-process locks, and never fail reads on prune persistence

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/models/registry.rs
  - crates/backend_core/tests/storage_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/registry.rs:20-96,446-637
  - crates/backend_core/tests/storage_integration.rs:3145-3188 (registry_writes_serialize_on_projects_lock)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change GlobalProjectRegistry TOML schema or public function signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Read-only global registry lookups (`load_global_registry_from`, `credential_accounts_for_root_in`) succeed on read-only config directories without creating `projects.lock` or writing to disk, and lock contention on one registry directory never blocks unrelated registry directories in the same process.

Contract & Behavior:
  1. `crates/backend_core/src/models/registry.rs`:
     - Replace the single process-global `REGISTRY_LOCK: OnceLock<Mutex<()>>` held across `fd_lock` polling with a per-registry-path lock table (keyed by normalized/canonicalized lock path, e.g. `Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>`) so acquiring a lock on `dir_a/projects.lock` never blocks operations on `dir_b/projects.lock` in the same process.
     - Split read vs. write locking:
       - Write callers (`save_global_registry_to`, `register_project_in`, `remove_project_in`, `set_active_project_in`, `bind_credential_account_in`) continue creating parent directories, opening `projects.lock` for write, and taking an exclusive `fd_lock::RwLock::try_write()` lock with `DEFAULT_LOCK_TIMEOUT`.
       - Read-only callers (`load_global_registry_from`, `credential_accounts_for_root_in`) must NOT create parent directories and must NOT create or write-open `projects.lock`. If `projects.toml` does not exist (`!path.is_file()`), return the empty default immediately without touching `projects.lock`. If `projects.lock` exists, open it read-only (`OpenOptions::new().read(true)`) and take a shared `fd_lock::RwLock::try_read()` lock (with `DEFAULT_LOCK_TIMEOUT` poll loop); if `projects.lock` is absent (`ErrorKind::NotFound`), proceed directly to reading `projects.toml`.
     - Update `load_registry_unlocked` to take a `persist_prune: bool` flag (or separate read/write helper): write callers pass `true` (persisting pruned unsafe entries under the exclusive lock), while read-only callers pass `false` (returning the pruned in-memory `GlobalProjectRegistry` without writing to disk).

Must still work:
  - `registry_writes_serialize_on_projects_lock` in `storage_integration.rs`.
  - All existing `load_global_registry*`, `save_global_registry*`, `register_project*`, `remove_project*`, `set_active_project*`, `credential_accounts_for_root_in`, and `bind_credential_account_in` behavior.

Drops: Read-only `load_global_registry_from` no longer rewrites `projects.toml` on disk when pruning unsafe broad-directory entries (pruning still applies in memory on every read and persists on the next write).

Tests:
  - `read_only_registry_lookup_succeeds_without_creating_lock_file` in `crates/backend_core/tests/storage_integration.rs`: call `load_global_registry_from` on an empty writable dir -> returns empty default and `projects.lock` does not exist; on Unix, populate a dir with `projects.toml` containing one valid project and one unsafe broad-directory entry (`/`), chmod the dir `0o555` (and restore `0o755` before cleanup) -> both `load_global_registry_from` and `credential_accounts_for_root_in` succeed, return only the valid project (unsafe entry pruned in memory), and do not create `projects.lock`.
  - `registry_lock_contention_does_not_block_unrelated_registry_dir` in `crates/backend_core/tests/storage_integration.rs`: hold an exclusive `fd_lock` on `dir_a/projects.lock` while a background thread blocks inside `register_project_in(&dir_a, ...)` for ~300ms -> calling `register_project_in(&dir_b, ...)` on a separate directory completes in `< 150ms` while `dir_a` is still contended.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'try_read' crates/backend_core/src/models/registry.rs && grep -q 'fn read_only_registry_lookup_succeeds_without_creating_lock_file' crates/backend_core/tests/storage_integration.rs && grep -q 'fn registry_lock_contention_does_not_block_unrelated_registry_dir' crates/backend_core/tests/storage_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 46B: Add mode-aware `atomic_write_bytes_with_mode`, propagate `ensure_secure_dir` errors, reject implicit `temp_dir()` vault fallback, and harden Windows replace/ACL handling (`BUG-0009` / `AUD-02`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 46B: Create vault.key and vault.enc with atomic 0600 permissions, propagate dir/ACL hardening errors, reject implicit temp_dir() vault fallback, and harden Windows replace/icacls

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/atomic.rs
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/src/crypto/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/src/lib.rs:722-785 (test_cross_platform_config_dir_resolution_and_path_normalization)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not break `nebulous_config_dir()` or `resolve_nebulous_config_dir_from(...)` signatures or behavior for non-vault callers.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `vault.key` and `vault.enc` are never created on disk with wider-than-`0o600` permissions, `ensure_secure_dir` surfaces permission/ACL failures instead of ignoring them, `SecureStorage::new()` refuses to fall back to shared `temp_dir()/nebulous`, and Windows atomic replacement never falls back to destructive `remove_file` + `rename` or PATH-resolved `icacls`.

Contract & Behavior:
  1. `crates/backend_core/src/storage/atomic.rs` and `crates/backend_core/src/storage/mod.rs`:
     - Add `pub fn atomic_write_bytes_with_mode(target_path: &Path, contents: &[u8], unix_mode: Option<u32>) -> Result<()>` and re-export it from `crates/backend_core/src/storage/mod.rs`.
     - Implement `atomic_write_bytes` as `atomic_write_bytes_with_mode(target_path, contents, None)`.
     - On Unix, when `unix_mode` is `Some(mode)`, create the unique temp file with `OpenOptionsExt::mode(mode)` at open time AND apply `temp_file.set_permissions(fs::Permissions::from_mode(mode))` before `sync_all()` so process umask cannot widen or alter the final mode and no pre-`0o600` window exists. When `unix_mode` is `None`, preserve the existing file's permissions verbatim as before.
     - On Windows (`#[cfg(windows)]` `replace_target`), remove the `fs::remove_file(target_path)` + `fs::rename(...)` fallback; keep clearing `FILE_ATTRIBUTE_READONLY` and retrying `fs::rename`, returning the error and leaving the existing target intact if all retries fail.
  2. `crates/backend_core/src/crypto/mod.rs`:
     - Add `pub fn resolve_nebulous_config_dir_checked(nebulous_override: Option<&str>, xdg_config_home: Option<&str>, appdata: Option<&str>, home: Option<&str>, target_os: &str) -> Result<PathBuf>` and `pub fn try_nebulous_config_dir() -> Result<PathBuf>`: follow the same precedence as `resolve_nebulous_config_dir_from`, but return `Err(TrackerError::ValidationError(...))` instead of `std::env::temp_dir().join("nebulous")` when all config/home variables are unset or empty.
     - Update `SecureStorage::new()` to call `try_nebulous_config_dir()?` so credential vaults never silently fall back to `/tmp/nebulous` unless the user explicitly sets `NEBULOUS_CONFIG_DIR`. Keep `resolve_nebulous_config_dir_from` and `nebulous_config_dir()` unchanged for existing callers.
     - Update `save_vault_unlocked` and `load_or_create_vault_master_key` to write `vault.enc` and `vault.key` via `atomic_write_bytes_with_mode(..., Some(0o600))` (retaining `set_secure_file_permissions` so Windows ACLs are still applied).
     - Update `ensure_secure_dir` to propagate `fs::set_permissions` errors on Unix (`TrackerError::Io`) and on Windows call `restrict_to_current_user(dir, true)?` unconditionally (even if `dir` already existed), propagating errors.
     - On Windows (`#[cfg(windows)]` `restrict_to_current_user`), resolve `icacls.exe` from `%SystemRoot%\System32\icacls.exe` (falling back to `C:\Windows\System32\icacls.exe` when `SystemRoot` is unset/empty) instead of unqualified `"icacls"`.

Must still work:
  - `preserves_original_mode_across_atomic_write` and `failed_rename_leaves_target_untouched_and_no_temp_files` in `atomic.rs`.
  - `test_cross_platform_config_dir_resolution_and_path_normalization` in `lib.rs`.
  - `SecureStorage::vault_only(temp_dir.path())` and `SecureStorage::with_config_dir(...)` with explicit paths in tests.
  - `windows_vault_file_acl_is_user_only` on Windows.

Drops: On Windows, `atomic_write_bytes` no longer falls back to non-atomic `remove_file` + `rename` when `MoveFileEx` fails after retries (leaves the existing target intact and returns the I/O error instead).

Tests:
  - `atomic_write_bytes_with_mode_creates_file_with_0600` in `crates/backend_core/src/storage/atomic.rs` (`#[cfg(all(test, unix))]`): write a brand-new file with `atomic_write_bytes_with_mode(&target, b"secret", Some(0o600))` -> file exists with contents `b"secret"` and mode `0o600`.
  - `vault_files_created_with_0600_mode` in `crates/backend_core/src/crypto/mod.rs` (`#[cfg(unix)]`): initialize `SecureStorage::vault_only(&dir)` and call `store_secret("testuser", "s3cret")` -> `dir` mode is `0o700` and both `vault.key` and `vault.enc` have mode `0o600`.
  - `ensure_secure_dir_propagates_permission_error` in `crates/backend_core/src/crypto/mod.rs` (`#[cfg(unix)]`): verify `ensure_secure_dir` tightens an existing `0o755` dir to `0o700`, and returns `Err` when given a path blocked by a regular file or unwritable parent.
  - `try_nebulous_config_dir_rejects_missing_env_vars` in `crates/backend_core/src/crypto/mod.rs`: `resolve_nebulous_config_dir_checked(None, None, None, None, "linux")` returns `Err(TrackerError::ValidationError(_))`, while `resolve_nebulous_config_dir_checked(Some("/tmp/custom"), None, None, None, "linux")` returns `Ok(PathBuf::from("/tmp/custom"))`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub fn atomic_write_bytes_with_mode' crates/backend_core/src/storage/atomic.rs && grep -q 'pub fn try_nebulous_config_dir' crates/backend_core/src/crypto/mod.rs && grep -q 'fn atomic_write_bytes_with_mode_creates_file_with_0600' crates/backend_core/src/storage/atomic.rs && grep -q 'fn vault_files_created_with_0600_mode' crates/backend_core/src/crypto/mod.rs && grep -q 'fn try_nebulous_config_dir_rejects_missing_env_vars' crates/backend_core/src/crypto/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 46C: Fix `SecureStorage` keyring/vault split-brain and route `git_sync` PAT functions exclusively through `SecureStorage` (`BUG-0011` / `AUD-04`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 46C: Prevent stale OS keyring reads on SecureStorage::store_secret failure and route git_sync PAT operations exclusively through SecureStorage

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/crypto/mod.rs
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/mod.rs:380-469
  - crates/backend_core/src/git_sync/mod.rs:20-35,270-365,1474-1542,1956-1990
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `store_pat_in_keyring`, `get_pat_from_keyring`, `delete_pat_from_keyring`, or `SecureStorage::store_secret` public signatures.

[PRE_GATE]
grep -q 'atomic_write_bytes_with_mode' crates/backend_core/src/crypto/mod.rs

[MUTATION_SPEC]
Goal: Updating a secret in `SecureStorage` can never silently leave a stale OS keyring entry that shadows the newly written `vault.enc` value, and `git_sync` PAT helpers/resolution never bypass `SecureStorage`, `KeyPairManager::vault_only`, or `NEBULOUS_DISABLE_KEYRING`.

Contract & Behavior:
  1. `crates/backend_core/src/crypto/mod.rs`:
     - Extract a testable helper (e.g. `fn sync_keyring_on_store(set_res: std::result::Result<(), keyring::Error>, delete_fn: impl FnOnce() -> std::result::Result<(), keyring::Error>) -> Result<()>`) called from `SecureStorage::store_secret` when `self.use_keyring` is `true` after `self.write_vault_entry(...)`:
       - On `Ok(())`: succeed.
       - On `Err(keyring::Error::PlatformFailure(_) | keyring::Error::NoStorageAccess(_))`: attempt `delete_fn()` best-effort; if `delete_fn()` returns `Ok(())`, `Err(NoEntry)`, `Err(NoStorageAccess(_))`, or `Err(PlatformFailure(_))`, return `Ok(())` (headless/unavailable keyring, vault is authoritative). Otherwise return `Err(TrackerError::KeyringError(...))`.
       - On any other `set_password` error (e.g. `TooLong`, `BadEncoding`, `Invalid`, `Ambiguous`): call `delete_fn()` to clear any stale keyring entry; if `delete_fn()` returns `Ok(())` or `Err(NoEntry)`, return `Ok(())` (stale entry removed so `get_secret` reads the updated vault); if `delete_fn()` fails, return `Err(TrackerError::KeyringError(...))` so `get_secret` never silently serves a stale keyring secret.
  2. `crates/backend_core/src/git_sync/mod.rs`:
     - Remove direct `keyring::Entry::new` calls and the static plaintext `FALLBACK_PAT_STORE` / `combine_pat_store_results` cache from `git_sync/mod.rs`.
     - Route `store_pat_in_keyring`, `get_pat_from_keyring`, and `delete_pat_from_keyring` exclusively through `SecureStorage::new()` (`store_secret`, `get_secret_string`, `delete_secret`), preserving token trimming, empty-token `ValidationError`, and never echoing the token in error messages.
     - In `TrackerStorage::resolve_git_auth_with_manager`: when `manager` is `Some(mgr)`, resolve the PAT exclusively from `mgr` (do NOT fall back to `get_pat_from_keyring(account)` when `mgr` does not have it, so `KeyPairManager::vault_only` never touches the OS keyring or global config dir). Only call `get_pat_from_keyring(account)` when `manager` is `None`.
     - Replace the obsolete `combine_pat_store_results` unit tests at the bottom of `git_sync/mod.rs` with unit tests verifying `store_pat_in_keyring` rejects empty/whitespace tokens without echoing secrets.

Must still work:
  - `SecureStorage::vault_only` and `KeyPairManager::vault_only` round-trips in `lib.rs` and `workflow_integration.rs`.
  - `TrackerStorage::store_pat`, `get_pat`, `delete_pat`, and `resolve_git_auth`.

Drops: `store_pat_in_keyring` no longer writes to a process-local `FALLBACK_PAT_STORE` or succeeds via OS keyring alone when `SecureStorage` vault initialization/write fails; `SecureStorage` (`vault.enc` + optional OS keyring) is the single PAT store.

Tests:
  - `store_secret_keyring_failure_clears_stale_or_errors` in `crates/backend_core/src/crypto/mod.rs`: exercises `sync_keyring_on_store` across (a) `set_password` `NoStorageAccess` + `delete` `NoStorageAccess` -> `Ok(())`, (b) `set_password` `TooLong` + `delete` `Ok(())` -> `Ok(())`, (c) `set_password` `TooLong` + `delete` `Err(Invalid(...))` -> `Err(TrackerError::KeyringError(_))`.
  - `vault_only_manager_does_not_fall_back_to_global_keyring_store` in `crates/backend_core/tests/credential_hygiene.rs`: bind an account to a temp project in an isolated `vault_only` `KeyPairManager` without storing a PAT in that vault, call `storage.resolve_git_auth_with_manager(Some(&manager), &GitAuthRequest::default())` -> `resolved.pat` is `None` and no OS keyring lookup occurs.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn sync_keyring_on_store' crates/backend_core/src/crypto/mod.rs && grep -q 'fn store_secret_keyring_failure_clears_stale_or_errors' crates/backend_core/src/crypto/mod.rs && grep -q 'fn vault_only_manager_does_not_fall_back_to_global_keyring_store' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 46D: Pin `libgit2` PAT credentials and disable cross-host redirects to the configured HTTPS remote host (`BUG-0019` / `AUD-14`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 46D: Pin HTTPS PAT delivery to the configured remote host and port and set RemoteRedirect::None on libgit2 fetch and push options

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:585-610,955-1170
  - crates/backend_core/tests/credential_hygiene.rs:120-215
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not break `git_credential`, `build_auth_callbacks`, or `build_pat_callbacks` existing signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `libgit2` fetch, pull, and push operations never follow off-site HTTP/HTTPS redirects (`RemoteRedirect::None`) and never send a PAT to any host or port other than the configured `https://` remote URL.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Add an `https_host_port(url: &str) -> Option<(String, u16)>` helper that parses `https://` URLs (case-insensitive scheme), strips any `userinfo@` in the authority, handles bracketed IPv6 literals (`[::1]:8443`), lowercases the host, defaults the port to `443` when omitted, and returns `None` for non-`https://` or malformed/empty-host URLs.
     - Add `pub fn git_credential_for_remote(auth: &GitAuthMaterial, configured_remote_url: Option<&str>, url: &str, username_from_url: Option<&str>, allowed_types: CredentialType) -> std::result::Result<Cred, git2::Error>` and `pub fn build_auth_callbacks_for_remote<'a>(auth: GitAuthMaterial, configured_remote_url: Option<String>) -> RemoteCallbacks<'a>`:
       - Keep `pub fn git_credential` and `pub fn build_auth_callbacks` delegating with `None` for backward compatibility.
       - When `configured_remote_url` is `Some(remote_url)`, offer `auth.pat` ONLY if `https_host_port(remote_url)` and `https_host_port(url)` are both `Some` and equal (exact normalized host + port match). If they do not match and `USER_PASS_PLAINTEXT` was requested with a PAT configured, refuse with a `git2::Error` naming host mismatch / configured remote.
     - In `fetch_repo_with_auth` (both initial `fetch_opts` and `retry_opts`), `push_repo_with_auth` (`push_opts`), and `pull_repo_with_auth` (`fetch_opts`):
       - Call `.follow_redirects(git2::RemoteRedirect::None)` on every `FetchOptions` and `PushOptions`.
       - Pass `remote.url().map(str::to_string)` into `build_auth_callbacks_for_remote(auth, remote_url)`.

Must still work:
  - `pat_is_offered_only_to_https_urls`, `http_remote_never_receives_pat`, and `vault_ssh_key_is_used_from_memory_and_ssh_cache_is_never_created` in `credential_hygiene.rs`.
  - `build_pat_callbacks` and `build_auth_callbacks` callers in `workflow_integration.rs`.

Drops: Off-site HTTP/HTTPS redirects during `git fetch`, `git pull`, and `git push` are no longer followed automatically (`git2::RemoteRedirect::None`).

Tests:
  - `pat_is_pinned_to_configured_https_remote_host_and_port` in `crates/backend_core/tests/credential_hygiene.rs`: calls `git_credential_for_remote` with configured remote `https://git.example.com/org/repo.git` -> accepts `https://GIT.EXAMPLE.COM/org/repo.git` and `https://git.example.com:443/org/repo.git`, and rejects `https://evil.example.com/org/repo.git`, `https://sub.git.example.com/org/repo.git`, `https://git.example.com:8443/org/repo.git`, and `http://git.example.com/org/repo.git`.
  - `fetch_disables_cross_host_redirects` in `crates/backend_core/tests/credential_hygiene.rs`: spawns two local TCP listeners (`origin` returning `302 Found` with `Location: http://127.0.0.1:<target_port>/org/repo.git`, and `target` recording any connections), runs `fetch_repo_with_auth` against `origin` -> `origin` is contacted, `fetch_repo_with_auth` returns `Err`, and `target` receives zero requests.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub fn git_credential_for_remote' crates/backend_core/src/git_sync/mod.rs && grep -q 'pub fn build_auth_callbacks_for_remote' crates/backend_core/src/git_sync/mod.rs && grep -q 'RemoteRedirect::None' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn pat_is_pinned_to_configured_https_remote_host_and_port' crates/backend_core/tests/credential_hygiene.rs && grep -q 'fn fetch_disables_cross_host_redirects' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 46E: Sanitize all single-line untrusted fields and Unicode bidi format chars in `agent_context::synthesize_bounded_prompt` (`BUG-0018` / `AUD-12`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 46E: Sanitize all single-line untrusted fields and strip Unicode bidi format characters in agent_context::synthesize_bounded_prompt

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/agent_context/mod.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/agent_context/mod.rs:1-246
  - crates/backend_core/tests/workflow_integration.rs:2487-2555
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `AgentContextBundle` fields, `MAX_DESC_BYTES`, `MAX_SHORT_TEXT_BYTES`, or the `synthesize_bounded_prompt` signature.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Untrusted single-line metadata fields (`item.title`, `phase_id`, `scope.id`, `scope.target`, `tech_stack`, `fix.date`, `fix.commit`, `fix.summary`, paths, `item.id`) cannot inject newlines, Markdown headings/code-span breakouts, control characters, or Unicode bidi overrides into synthesized agent prompts.

Contract & Behavior:
  1. `crates/backend_core/src/agent_context/mod.rs`:
     - Add a Unicode bidi format character check covering `U+061C`, `U+200E`, `U+200F`, `U+202A..=U+202E`, and `U+2066..=U+2069`, and strip those characters inside `strip_control` (used by fenced `desc.md` and `scope.scope.description`) as well as in `single_line_safe`.
     - Add `fn single_line_safe(s: &str) -> String`:
       - Maps `\r`, `\n`, and `\t` to `' '`.
       - Strips all `c.is_control()` characters and all Unicode bidi format characters listed above.
       - Strips backticks (`` ` ``) so untrusted strings cannot break out of inline Markdown code spans.
     - Apply `single_line_safe` to every single-line interpolated field in `synthesize_bounded_prompt`: `item.id`, `item.title`, `phase_id`, `scope.scope.id`, `scope.scope.target` (both `- **Target Path:**` and `- **Boundary Constraint:**`), every entry of `scope.scope.tech_stack`, `fix.date`, `fix.commit`, `fix.summary` (capping `fix.summary` to `MAX_SHORT_TEXT_BYTES` and collapsing any truncation newline to a space so the blockquote item stays single-line), `scope_rel_path`, `item_rel_path`, and `desc_rel_path`.
     - Keep `desc.md` and `scope.scope.description` wrapped in adaptive `fenced(...)` as before.

Must still work:
  - `test_agent_context_exporter_refs_and_bounded_prompt`, `bounded_prompt_caps_desc_md`, `bounded_prompt_strips_control_chars`, and `bounded_prompt_fence_outlasts_backticks` in `workflow_integration.rs`.

Drops: none

Tests:
  - `bounded_prompt_sanitizes_single_line_fields_and_bidi_chars` in `crates/backend_core/tests/workflow_integration.rs`: constructs a `ScopeManifest` and `ItemDetail` containing `\n## INJECTED`, `\r`, `\t`, backticks, `\x1b[31m`, and bidi override `\u{202E}` across `item.title`, `scope.id`, `scope.target`, `tech_stack`, `fix.date`, `fix.commit`, `fix.summary`, and `desc.md`; calls `synthesize_bounded_prompt(...)` -> output contains no `\x1b`, no `\u{202E}`, no line starting with `## INJECTED`, and every single-line heading/bullet/blockquote line stays on a single line without backtick code-span breakout.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn single_line_safe' crates/backend_core/src/agent_context/mod.rs && grep -q 'fn bounded_prompt_sanitizes_single_line_fields_and_bidi_chars' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 46F: Zeroize `GitAuthMaterial::pat` and guard SSH passphrase stripping (`TASK-0110` non-breaking slice / `AUD-13`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 46F: Wrap GitAuthMaterial::pat in Zeroizing<String> and add an explicit passphrase-stripping policy guard on SSH key import

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/crypto/keys.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:238-270,590-608,957-1010,1486-1526
  - crates/backend_core/src/crypto/keys.rs:19-64,124-205,249-335
  - crates/backend_core/src/lib.rs:652-693
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change vault.enc format, vault.key KDF (parked), or break existing `KeyPairManager::import_ssh_keypair` callers.

[PRE_GATE]
grep -q 'build_auth_callbacks_for_remote' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn sync_keyring_on_store' crates/backend_core/src/crypto/mod.rs

[MUTATION_SPEC]
Goal: HTTPS PATs remain inside `Zeroizing<String>` throughout `GitAuthMaterial` and auth resolution, and callers importing passphrase-protected OpenSSH keys can refuse passphrase stripping or observe `passphrase_stripped: true` on the returned record.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Change `GitAuthMaterial.pat` from `Option<String>` to `Option<Zeroizing<String>>` (using `crate::crypto::Zeroizing`).
     - Update `GitAuthMaterial::has_pat`, `pat_for_url`, `build_pat_callbacks`, and `TrackerStorage::resolve_git_auth_with_manager` to keep PATs in `Zeroizing<String>` (using `mgr.get_pat(account)` instead of `mgr.get_pat_string(account)` and wrapping `request.pat` / fallback `get_pat_from_keyring` results in `Zeroizing::new`).
     - Keep `Debug` redaction (`"<REDACTED>"`) intact on `GitAuthMaterial`.
  2. `crates/backend_core/src/crypto/keys.rs`:
     - Add `pub passphrase_stripped: bool` to `SshKeyPairRecord` (set `true` only when an encrypted OpenSSH private key was decrypted and persisted unencrypted inside `SecureStorage`; `false` for generated keys, unencrypted imports, and `get_ssh_keypair` reads).
     - Add `pub fn import_ssh_keypair_with_policy(&self, account: &str, private_key_openssh: &str, passphrase: Option<&str>, allow_strip_passphrase: bool) -> Result<SshKeyPairRecord>`:
       - When `outer.is_encrypted()` and `!allow_strip_passphrase`, return `Err(TrackerError::ValidationError(...))` refusing to strip the passphrase without decrypting or storing the key.
       - When `outer.is_encrypted()` and `allow_strip_passphrase`, decrypt with `passphrase`, persist into `SecureStorage`, and return `SshKeyPairRecord` with `passphrase_stripped: true`.
       - When `!outer.is_encrypted()`, import normally with `passphrase_stripped: false`.
     - Keep `KeyPairManager::import_ssh_keypair` delegating to `import_ssh_keypair_with_policy(..., true)` for backward compatibility.
  3. `crates/backend_core/tests/credential_hygiene.rs`:
     - Update the two existing `GitAuthMaterial { pat: Some(...) }` test literals to `Some(Zeroizing::new(SECRET_PAT.to_string()))`.

Must still work:
  - All existing tests in `lib.rs` (including passphrase-encrypted key import via `import_ssh_keypair`), `credential_hygiene.rs`, and `workflow_integration.rs`.

Drops: none

Tests:
  - `import_ssh_keypair_with_policy_guards_passphrase_stripping` in `crates/backend_core/tests/credential_hygiene.rs`: builds/uses an encrypted OpenSSH Ed25519 test key (comment `testuser@example.com`), calls `import_ssh_keypair_with_policy("testuser/strict", &enc_pem, Some("test-passphrase"), false)` -> returns `Err(TrackerError::ValidationError(_))` and does not store the key; calling with `allow_strip_passphrase = true` -> returns `Ok(record)` with `record.passphrase_stripped == true`; importing an unencrypted key with `allow_strip_passphrase = false` -> returns `Ok(record)` with `record.passphrase_stripped == false`.
  - `git_auth_material_keeps_pat_zeroizing_and_redacts_debug` in `crates/backend_core/tests/credential_hygiene.rs`: constructs `GitAuthMaterial` with `Some(Zeroizing::new(...))`, verifies `has_pat()` is `true` and `format!("{auth:?}")` contains `"<REDACTED>"` and does not contain the secret token.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub pat: Option<Zeroizing<String>>' crates/backend_core/src/git_sync/mod.rs && grep -q 'pub fn import_ssh_keypair_with_policy' crates/backend_core/src/crypto/keys.rs && grep -q 'pub passphrase_stripped: bool' crates/backend_core/src/crypto/keys.rs && grep -q 'fn import_ssh_keypair_with_policy_guards_passphrase_stripping' crates/backend_core/tests/credential_hygiene.rs && grep -q 'fn git_auth_material_keeps_pat_zeroizing_and_redacts_debug' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 29 Step Contracts

### STEP 47A: Fix `git_credential_for_remote` SSH fallback and `push_repo_with_auth` `pushurl` pinning (`BUG-0035`, `BUG-0036`; closes `BUG-0019`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 47A: Allow SSH fallback on non-HTTPS remotes when a PAT is present and pin push_repo_with_auth to remote.pushurl() with fallback to remote.url()

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:1000-1178
  - crates/backend_core/tests/credential_hygiene.rs:307-360
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not relax HTTPS PAT host/port pinning for configured https:// remotes or change RemoteRedirect::None.

[PRE_GATE]
grep -q 'pub fn git_credential_for_remote' crates/backend_core/src/git_sync/mod.rs

[MUTATION_SPEC]
Goal: Non-HTTPS remotes (such as SSH remotes advertising both password and publickey auth) fall through to SSH credentials even when a PAT is stored alongside an SSH keypair, and `push_repo_with_auth` pins PAT delivery to `remote.pushurl()` when configured (falling back to `remote.url()`).

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs` (`git_credential_for_remote`):
     - When `allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT)`, `auth.pat` is non-empty, and `configured_remote_url` is `Some(remote_url)`:
       - If `https_host_port(remote_url)` is `Some(configured_hp)`:
         - Return `Cred::userpass_plaintext(user, token)` when `https_host_port(url) == Some(configured_hp)`.
         - Otherwise return `Err(git2::Error::from_str("Refusing to send Personal Access Token: host mismatch with configured https:// remote"))`.
       - If `https_host_port(remote_url)` is `None` (the configured remote is non-HTTPS, e.g. `ssh://`, `git@...`, `http://`):
         - Do NOT send the PAT and do NOT return a host-mismatch error early; fall through to the SSH (`SSH_KEY | SSH_MEMORY | SSH_CUSTOM`), `USERNAME`, and `DEFAULT` branches.
         - If no subsequent branch satisfies `allowed_types`, keep the existing final error (`"No usable Git credentials: a Personal Access Token is only sent to https:// remotes"` when `USER_PASS_PLAINTEXT` was requested and `auth.has_pat()`, else `"No usable Git credentials for this remote"`).
  2. `crates/backend_core/src/git_sync/mod.rs` (`push_repo_with_auth` + helper `effective_push_remote_url`):
     - Extract a helper `fn effective_push_remote_url(remote: &git2::Remote<'_>) -> Option<String>` that returns `remote.pushurl()` when configured, otherwise `remote.url()`.
     - Call `effective_push_remote_url(&remote)` in `push_repo_with_auth` and pass the result to `build_auth_callbacks_for_remote`.

Must still work:
  - `pat_is_pinned_to_configured_https_remote_host_and_port` and `pat_callbacks_refuse_cross_host_redirects` in `credential_hygiene.rs` (configured `https://` remotes still reject cross-host, wrong-port, `http://`, and `ssh://` URLs with the host-mismatch error).

Drops: none

Tests:
  - `ssh_remote_falls_back_to_ssh_when_pat_is_present` in `crates/backend_core/tests/credential_hygiene.rs`: constructs `GitAuthMaterial` with both a non-empty `pat` and an in-memory Ed25519 `ssh_keypair` (generated via `KeyPairManager::vault_only` with `testuser/ssh`), calls `git_credential_for_remote(&auth, Some("ssh://git@example.com/org/repo.git"), "ssh://git@example.com/org/repo.git", Some("git"), CredentialType::USER_PASS_PLAINTEXT | CredentialType::SSH_MEMORY | CredentialType::SSH_KEY)` -> returns `Ok(cred)` (SSH credential, not host-mismatch error); also verifies `git_credential_for_remote(&auth, Some("http://example.com/org/repo.git"), "http://example.com/org/repo.git", None, CredentialType::USER_PASS_PLAINTEXT)` -> returns `Err` refusing to send PAT over non-HTTPS.
  - `push_remote_url_prefers_pushurl_over_fetch_url` in `crates/backend_core/src/git_sync/mod.rs`: creates a temp Git repo with remote `origin` (`url = https://fetch.example.com/org/repo.git`, `pushurl = https://push.example.com:8443/org/repo.git`) and remote `upstream` (`url = https://fetch.example.com/org/repo.git`, no `pushurl`) -> `effective_push_remote_url` returns `Some("https://push.example.com:8443/org/repo.git")` for `origin` and `Some("https://fetch.example.com/org/repo.git")` for `upstream`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn effective_push_remote_url' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn push_remote_url_prefers_pushurl_over_fetch_url' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn ssh_remote_falls_back_to_ssh_when_pat_is_present' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 47B: Zeroize `GitAuthMaterial::pat` and guard SSH passphrase stripping (re-split of `STEP 46F`, `TASK-0135`, `TASK-0136`, `TASK-0110`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 47B: Wrap GitAuthMaterial::pat in Zeroizing<String>, update all PAT callers/tests, and add an explicit passphrase-stripping policy guard on SSH key import

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/crypto/keys.rs
  - crates/backend_core/tests/credential_hygiene.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:230-262,935-951,1005-1036,1529-1570
  - crates/backend_core/src/crypto/keys.rs:19-64,124-205,249-335
  - crates/backend_core/tests/workflow_integration.rs:1418-1455
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change vault.enc format, vault.key KDF (parked), or break existing `KeyPairManager::import_ssh_keypair` callers.

[PRE_GATE]
grep -q 'fn ssh_remote_falls_back_to_ssh_when_pat_is_present' crates/backend_core/tests/credential_hygiene.rs

[MUTATION_SPEC]
Goal: HTTPS PATs remain inside `Zeroizing<String>` throughout `GitAuthMaterial` and auth resolution, and callers importing passphrase-protected OpenSSH keys can refuse passphrase stripping or observe `passphrase_stripped: true` on the returned record.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Change `GitAuthMaterial.pat` from `Option<String>` to `Option<Zeroizing<String>>` (using `crate::crypto::Zeroizing`).
     - Update `GitAuthMaterial::has_pat`, `git_credential_for_remote`, `build_pat_callbacks`, and `TrackerStorage::resolve_git_auth_with_manager` to keep PATs in `Zeroizing<String>` (using `mgr.get_pat(account)` instead of `mgr.get_pat_string(account)` and wrapping `request.pat` / `get_pat_from_keyring` results in `Zeroizing::new`).
     - Keep `Debug` redaction (`"<REDACTED>"`) intact on `GitAuthMaterial`.
  2. `crates/backend_core/src/crypto/keys.rs`:
     - Add `pub passphrase_stripped: bool` to `SshKeyPairRecord` (set `true` only when an encrypted OpenSSH private key was decrypted and persisted unencrypted inside `SecureStorage`; `false` for generated keys, unencrypted imports, and `get_ssh_keypair` reads).
     - Add `pub fn import_ssh_keypair_with_policy(&self, account: &str, private_key_openssh: &str, passphrase: Option<&str>, allow_strip_passphrase: bool) -> Result<SshKeyPairRecord>`:
       - When `outer.is_encrypted()` and `!allow_strip_passphrase`, return `Err(TrackerError::ValidationError(...))` refusing to strip the passphrase without decrypting or storing the key.
       - When `outer.is_encrypted()` and `allow_strip_passphrase`, decrypt with `passphrase`, persist into `SecureStorage`, and return `SshKeyPairRecord` with `passphrase_stripped: true`.
       - When `!outer.is_encrypted()`, import normally with `passphrase_stripped: false`.
     - Keep `KeyPairManager::import_ssh_keypair` delegating to `import_ssh_keypair_with_policy(..., true)` for backward compatibility.
  3. `crates/backend_core/tests/credential_hygiene.rs` & `crates/backend_core/tests/workflow_integration.rs`:
     - Update all `GitAuthMaterial { pat: Some(...) }` test literals in `credential_hygiene.rs` to `Some(Zeroizing::new(...))`.
     - Update the two `resolved.pat.as_deref()` / `explicit.pat.as_deref()` assertions in `workflow_integration.rs` (around lines 1428 and 1450) for `Option<Zeroizing<String>>`.

Must still work:
  - All existing tests in `lib.rs` (including passphrase-encrypted key import via `import_ssh_keypair`), `credential_hygiene.rs`, and `workflow_integration.rs`.

Drops: none

Tests:
  - `import_ssh_keypair_with_policy_guards_passphrase_stripping` in `crates/backend_core/tests/credential_hygiene.rs`: builds an encrypted OpenSSH Ed25519 test key (comment `testuser@example.com`), calls `import_ssh_keypair_with_policy("testuser/strict", &enc_pem, Some("test-passphrase"), false)` -> returns `Err(TrackerError::ValidationError(_))` and does not store the key; calling with `allow_strip_passphrase = true` -> returns `Ok(record)` with `record.passphrase_stripped == true`; importing an unencrypted key with `allow_strip_passphrase = false` -> returns `Ok(record)` with `record.passphrase_stripped == false`.
  - `git_auth_material_keeps_pat_zeroizing_and_redacts_debug` in `crates/backend_core/tests/credential_hygiene.rs`: constructs `GitAuthMaterial` with `Some(Zeroizing::new(...))`, verifies `has_pat()` is `true` and `format!("{auth:?}")` contains `"<REDACTED>"` and does not contain the secret token.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub pat: Option<Zeroizing<String>>' crates/backend_core/src/git_sync/mod.rs && grep -q 'pub fn import_ssh_keypair_with_policy' crates/backend_core/src/crypto/keys.rs && grep -q 'pub passphrase_stripped: bool' crates/backend_core/src/crypto/keys.rs && grep -q 'fn import_ssh_keypair_with_policy_guards_passphrase_stripping' crates/backend_core/tests/credential_hygiene.rs && grep -q 'fn git_auth_material_keeps_pat_zeroizing_and_redacts_debug' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 47C: Fix Phase 28 test defects (`BUG-0037`, `BUG-0038`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 47C: Seed a global-store PAT in vault_only_manager_does_not_fall_back_to_global_keyring_store and directly test set_permissions error propagation in ensure_secure_dir_propagates_permission_error

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/credential_hygiene.rs
  - crates/backend_core/src/crypto/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/credential_hygiene.rs:280-306
  - crates/backend_core/src/crypto/mod.rs:700-722,862-881
  - crates/backend_core/src/git_sync/mod.rs:1529-1569
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter production vault/keyring semantics or weaken any existing assertions.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Both Phase 28 regression tests actually fail if their guarded regressions are re-introduced: `vault_only_manager_does_not_fall_back_to_global_keyring_store` proves isolation against a real seeded global PAT, and `ensure_secure_dir_propagates_permission_error` proves `set_permissions` failure propagation after `create_dir_all` succeeds.

Contract & Behavior:
  1. `crates/backend_core/tests/credential_hygiene.rs` (`vault_only_manager_does_not_fall_back_to_global_keyring_store`):
     - Create a separate temporary `global_cfg` directory, seed a PAT (`"ghp_global_fallback_should_not_leak"`) under `"testuser/isolated"` into `SecureStorage::vault_only(&global_cfg)`, and point `NEBULOUS_CONFIG_DIR` to `global_cfg` for the duration of the test (restored unconditionally by a `Drop` guard).
     - Verify the seeded global lookup path is live (e.g. `SecureStorage::vault_only(&global_cfg).get_secret_string("testuser/isolated")` returns the seeded PAT), then call `storage.resolve_git_auth_with_manager(Some(&manager), &GitAuthRequest::default())` where `manager` is `KeyPairManager::vault_only(&vault_dir)` with no PAT stored.
     - Assert `resolved.pat.is_none()`, proving the isolated manager never falls back to `NEBULOUS_CONFIG_DIR` / `get_pat_from_keyring`.
  2. `crates/backend_core/src/crypto/mod.rs` (`ensure_secure_dir` + `ensure_secure_dir_with` + `ensure_secure_dir_propagates_permission_error`):
     - Refactor `ensure_secure_dir` to delegate to an internal helper `fn ensure_secure_dir_with(dir: &Path, set_perms: impl FnOnce(&Path) -> Result<()>) -> Result<()>` that runs `fs::create_dir_all(dir)` and then propagates `set_perms(dir)?`.
     - In `ensure_secure_dir_propagates_permission_error`:
       - Keep the existing `0o755` -> `0o700` tightening and regular-file blocker checks.
       - Call `ensure_secure_dir_with(&loose_dir, |p| Err(TrackerError::Io { path: p.to_path_buf(), source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "simulated chmod failure") }))` on an already-existing directory where `fs::create_dir_all` succeeds -> assert `Err(TrackerError::Io { .. })` is returned.
       - On Unix, when `fs::metadata(dir.path()).uid() != fs::metadata("/").uid()` (non-root), also call `ensure_secure_dir(Path::new("/"))` -> assert `Err(TrackerError::Io { .. })` (real `fs::set_permissions` `EPERM` after `create_dir_all` succeeds).

Must still work:
  - All tests in `credential_hygiene.rs` and `crypto::tests` pass deterministically regardless of whether `cargo test` runs as root or non-root and without polluting the host OS keyring or config directory.

Drops: none

Tests:
  - `vault_only_manager_does_not_fall_back_to_global_keyring_store` in `crates/backend_core/tests/credential_hygiene.rs`: seeds `"testuser/isolated"` in `global_cfg` pointed to by `NEBULOUS_CONFIG_DIR`, resolves auth with an empty `vault_only(&vault_dir)` manager -> `resolved.pat.is_none()`.
  - `ensure_secure_dir_propagates_permission_error` in `crates/backend_core/src/crypto/mod.rs`: verifies `ensure_secure_dir_with` propagates `PermissionDenied` on an existing dir (plus real `ensure_secure_dir(Path::new("/"))` `Err` on Unix when non-root).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn ensure_secure_dir_with' crates/backend_core/src/crypto/mod.rs && grep -q 'ghp_global_fallback_should_not_leak' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 47D: Propagate merge-reconcile errors, block `git_push` on `duplicate_ids`, and fix `git_commit_documented` atomicity, reachable SHA, and index stat metadata (`BUG-0014` / `AUD-07`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 47D: Propagate merge-reconcile failures, abort git_sync before push on duplicate_ids, make git_commit_documented record reachable fix SHAs without pre-advancing HEAD, and populate real stat metadata in sync_user_index_paths

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/git_safety.rs
  - crates/backend_core/tests/workflow_integration.rs
  - crates/nebulous_cli/tests/done_commit_safety.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:757-804,1268-1375,1846-1998
  - crates/backend_core/tests/workflow_integration.rs:1213-1286
  - crates/nebulous_cli/tests/done_commit_safety.rs:64-112
  - crates/nebulous_cli/tests/cli_integration.rs:2090-2106
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `DocumentedCommitInput` fields yet (handled in STEP 47E) or alter `git_pull` / `git_sync` return types.

[PRE_GATE]
grep -q 'pub pat: Option<Zeroizing<String>>' crates/backend_core/src/git_sync/mod.rs

[MUTATION_SPEC]
Goal: Merge-reconcile failures never silently commit stale indexes, `git_sync_with_report` never pushes duplicate item IDs to a remote, `git_commit_documented` never advances `HEAD` before tracker docs are written and always records a reachable `recorded_fix_sha` in Git history, and `.git/index` entries updated by `sync_user_index_paths` carry real file stat metadata.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs` (`pull_repo_with_auth`):
     - When `resolved_derived_index_conflict` is `true`, run `TrackerStorage::discover(repo_path.as_ref())?` and `storage.reconcile_indexes()?` BEFORE creating the merge commit on `HEAD` (propagating any error via `?` instead of swallowing it with `if let Ok` / `.is_ok()`).
     - Re-stage the reconciled derived index paths into the private index seeded from `tree`, compute the final tree, commit ONCE with parents `&[&local_commit, &remote_commit]`, and sync the user index for the reconciled paths. If `reconcile_indexes()` fails, `HEAD` remains at `local_commit`.
  2. `crates/backend_core/src/git_sync/mod.rs` (`git_sync_with_report`):
     - After `let pull_outcome = self.git_pull_with_report(auth)?;`, if `!pull_outcome.duplicate_ids.is_empty()`, return `Err(TrackerError::GitError(...))` mentioning `"duplicate"` and the duplicate item IDs WITHOUT calling `self.git_push(auth)`.
  3. `crates/backend_core/src/git_sync/mod.rs` (`git_commit_documented`):
     - When `prepared.loaded_item` is `Some((loc, detail))` and `prepared.auto_append_to_desc` is `true`:
       - Create the primary commit object with `update_ref = None` (`repo.commit(None, &sig, &sig, &commit_message, &tree, parents)`), so `HEAD` does NOT move yet.
       - Compute `recorded_fix_sha = short_sha_for_oid(&repo, initial_commit_oid)`.
       - Snapshot `detail` before mutating. Update `history.previous_fixes` and `desc.md` with `recorded_fix_sha`, write via `write_item_detail` and `sync_parent_indexes_for_item`, stage `.tracker/` into the private index, write `doc_tree`, and create the follow-up doc commit with `update_ref = Some("HEAD")`, parent `&[&initial_commit]`, and message `format!("[{item_id}]({scope_label}) docs: record fix {recorded_fix_sha}")`.
       - If any step between `write_item_detail` and advancing `HEAD` fails, roll back `.tracker/` (`write_item_detail(&loc.phase_id, &loc.scope_id, &snapshot)` and `sync_parent_indexes_for_item`) and return `Err(...)` with `HEAD` untouched.
       - Set `outcome.commit_sha` to the `HEAD` (doc commit) short SHA, `outcome.recorded_fix_sha` to the reachable `HEAD~1` (primary commit) short SHA, and `outcome.changed_files` to `changed_files_between(&repo, parent_tree.as_ref(), &doc_tree)?`.
     - When `loaded_item` is `None` or `!auto_append_to_desc`, create a single commit directly on `Some("HEAD")` as before.
  4. `crates/backend_core/src/git_sync/mod.rs` (`sync_user_index_paths`):
     - Populate `IndexEntry` stat metadata (`ctime`, `mtime`, `file_size`, and on Unix `dev`, `ino`, `uid`, `gid`) from `fs::symlink_metadata(workdir.join(path))` when the file exists on disk (falling back to `0` / `blob_size` only if metadata cannot be read) so committed files are stat-clean to external `git` CLI (`git diff-index --cached HEAD` / `git status`).
  5. Test assertion updates for reachable 2-commit `HEAD`/`HEAD~1`:
     - Update `workflow_integration.rs:1280-1284`, `done_commit_safety.rs:94-98`, and `cli_integration.rs:2100-2104` to assert that the `recorded_fix_sha` commit (`head_commit.parent(0)`) has `outcome.message` and `head_commit` is the doc-recording commit whose tree contains both workspace and `.tracker/` updates.

Must still work:
  - `pre_staged_hunk_survives_git_commit_documented`, `nested_project_root_commit_stages_tracker`, `dirty_tracker_edit_survives_merge_attempt`, and all CLI/MCP documented-commit tests.

Drops:
  - When `auto_append_to_desc` is enabled and an `item_id` is linked, `git_commit_documented` now creates two commits (`HEAD~1` = primary commit with `outcome.message` and reachable SHA `recorded_fix_sha`; `HEAD` = `.tracker/` doc-recording commit) instead of amending a single commit (which previously orphaned `recorded_fix_sha`).

Tests:
  - `git_sync_aborts_before_push_when_pull_reports_duplicate_ids` in `crates/backend_core/tests/git_safety.rs`: sets up two workspaces sharing a bare remote where a pull introduces a duplicate item ID in two directories, runs `git_sync_with_report` -> returns `Err(TrackerError::GitError(msg))` containing `"duplicate"` and the duplicate ID, and the remote ref is NOT updated with local commits.
  - `git_commit_documented_records_reachable_fix_sha_and_stat_clean_index` in `crates/backend_core/tests/git_safety.rs`: runs `git_commit_documented` for `BUG-0001` with a workspace file -> verifies `repo.revparse_single(&outcome.recorded_fix_sha)` resolves to `head.parent(0)` (reachable in Git history), `head` tree contains updated `item.toml`/`desc.md` + workspace file, and the user `.git/index` entry for the committed workspace file has non-zero `mtime` matching disk metadata.
  - `pull_propagates_merge_reconcile_error_without_advancing_head` in `crates/backend_core/tests/git_safety.rs`: sets up a divergent derived-index conflict where `reconcile_indexes` fails (e.g. corrupt `project.toml` or unreadable phase manifest), runs `pull_repo_with_auth` -> returns `Err(_)` and `HEAD` remains at the pre-pull commit.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn git_sync_aborts_before_push_when_pull_reports_duplicate_ids' crates/backend_core/tests/git_safety.rs && grep -q 'fn git_commit_documented_records_reachable_fix_sha_and_stat_clean_index' crates/backend_core/tests/git_safety.rs && grep -q 'fn pull_propagates_merge_reconcile_error_without_advancing_head' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 47E: Add opt-in `allow_empty_ok` (default `false`) to `git_commit_documented` and MCP (`BUG-0004`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 47E: Add opt-in allow_empty_ok (default false) to DocumentedCommitInput, git_commit_documented, and MCP git_commit_documented so idempotent reruns on a clean tree succeed

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/mcp/mod.rs
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:42-189,1846-1970
  - crates/backend_core/src/mcp/mod.rs:855-872,2264-2321
  - crates/nebulous_cli/src/commands/mod.rs:1309-1318,1826-1834,2982-2990
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change default behavior when `allow_empty_ok` is omitted or `false`.

[PRE_GATE]
grep -q 'fn git_commit_documented_records_reachable_fix_sha_and_stat_clean_index' crates/backend_core/tests/git_safety.rs

[MUTATION_SPEC]
Goal: Callers (including Orrery's `on_step_pass` MCP hook `neb:git_commit_documented`) can pass `allow_empty_ok: true` to succeed cleanly when there are no changes to commit, while strict callers omitting `allow_empty_ok` or passing `false` keep the existing `ValidationError`.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Add `#[serde(default)] pub allow_empty_ok: bool` (defaults to `false`) to `DocumentedCommitInput`, plus builder `pub fn with_allow_empty_ok(mut self, allow_empty_ok: bool) -> Self`.
     - Add `#[serde(default)] pub nothing_to_commit: bool` to `DocumentedCommitOutcome` (`false` when a commit was created, `true` when `allow_empty_ok` short-circuited an empty commit).
     - In `TrackerStorage::git_commit_documented`: when the staged tree matches `parent_commit.tree_id()` or `changed_files.is_empty()`:
       - If `!input.allow_empty_ok`, keep returning `Err(TrackerError::ValidationError("No changes to commit in workspace or .tracker/".to_string()))`.
       - If `input.allow_empty_ok`, create NO commit, do NOT mutate `item.toml`/`desc.md` or `.git/index`, and return `Ok(DocumentedCommitOutcome { commit_sha: head_sha.clone(), recorded_fix_sha: head_sha, message: prepared.commit_message, item_id: prepared.item_id, scope_id: prepared.resolved_scope, changed_files: Vec::new(), documentation_updated: false, nothing_to_commit: true })` (where `head_sha` is `short_sha_for_oid(&repo, parent.id())` when `parent_commit` is `Some`, else empty string).
  2. `crates/backend_core/src/mcp/mod.rs`:
     - Add `#[serde(default)] allow_empty_ok: bool` to `tool_git_commit_documented`'s `Args` struct and forward it to `DocumentedCommitInput`.
     - Add `"allow_empty_ok"` (`"type": "boolean"`, `"default": false`) to `git_commit_documented`'s `input_schema` properties.
  3. `crates/nebulous_cli/src/commands/mod.rs`:
     - Supply `allow_empty_ok: false` in the three existing `DocumentedCommitInput { ... }` struct literals (`handle_close`, `handle_sync`, `GitCommand::Commit`).

Must still work:
  - Existing strict tests expecting `ValidationError("No changes to commit in workspace or .tracker/")` when `allow_empty_ok` is omitted or `false`, plus MCP `git_commit_documented` dry-run and schema tests.

Drops: none

Tests:
  - `git_commit_documented_allow_empty_ok_is_opt_in_via_api_and_mcp` in `crates/backend_core/tests/workflow_integration.rs`: on a clean repo with committed `.tracker/`, calls `git_commit_documented` with default `allow_empty_ok: false` -> returns `Err(TrackerError::ValidationError(_))`; calls with `with_allow_empty_ok(true)` -> returns `Ok(outcome)` with `outcome.nothing_to_commit == true`, `outcome.changed_files.is_empty()`, `!outcome.documentation_updated`, and `HEAD` unchanged; invokes MCP `git_commit_documented` with `{"summary":"orrery step pass","dry_run":false,"allow_empty_ok":true}` -> succeeds with `nothing_to_commit == true` and `HEAD` unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub allow_empty_ok: bool' crates/backend_core/src/git_sync/mod.rs && grep -q 'pub nothing_to_commit: bool' crates/backend_core/src/git_sync/mod.rs && grep -q 'allow_empty_ok' crates/backend_core/src/mcp/mod.rs && grep -q 'fn git_commit_documented_allow_empty_ok_is_opt_in_via_api_and_mcp' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 47F: Move `neb done -c` close+commit+rollback into `backend_core` under one `with_write_lock` and surface rollback failures (`BUG-0015` / `AUD-08`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 47F: Execute neb done -c close+commit+rollback inside a single backend_core with_write_lock and surface any rollback errors

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/workflow/lifecycle.rs
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/nebulous_cli/tests/done_commit_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/src/workflow/lifecycle.rs:493-554
  - crates/nebulous_cli/src/commands/mod.rs:1290-1360
  - crates/nebulous_cli/tests/done_commit_safety.rs:1-166
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `neb done` CLI flags, JSON output schema, or non-`-c` close behavior.

[PRE_GATE]
grep -q 'pub allow_empty_ok: bool' crates/backend_core/src/git_sync/mod.rs

[MUTATION_SPEC]
Goal: `neb done -c` executes validation, snapshotting, close, manifest adjustment, documented commit, and rollback inside a single `TrackerStorage::with_write_lock` in `backend_core`, never discarding rollback errors.

Contract & Behavior:
  1. `crates/backend_core/src/workflow/lifecycle.rs`:
     - Add `pub fn close_item_and_commit(&self, item_id: &str, summary: impl Into<String>, commit_override: Option<&str>, merged: bool, paths: &[String]) -> Result<(StatusChange, DocumentedCommitOutcome)>`:
       - Runs the entire flow inside a single `self.with_write_lock(|_| { ... })`.
       - Resolves `normalized_id` and `loc`, builds `DocumentedCommitInput` (`item_id`, `scope_id`, `summary`, `tracker_only: paths.is_empty()`, `paths`, `allow_empty_ok: false`), and calls `self.validate_documented_commit(&commit_input)?` before any mutation.
       - Snapshots `(loc, detail_snapshot)` and `timer_snapshot = self.read_active_timer()?`.
       - Calls `self.close_item_reporting(&normalized_id, &summary_str, commit_override, merged)?`.
       - If `auto_append_to_desc` is enabled and `detail.manifest.history.previous_fixes` is non-empty, pops the placeholder fix entry and writes the manifest via `self.write_item_manifest(...)`.
       - Calls `self.git_commit_documented(commit_input)`.
       - On `Ok(commit)`: reloads the updated `ItemDetail` via `self.load_item_detail_by_id(&normalized_id)?.1` and returns `Ok((StatusChange { detail, stopped_timer: change.stopped_timer }, commit))`.
       - On `Err(commit_err)`: runs an explicit rollback helper (`rollback_close_and_commit`) that restores `write_item_detail(&loc.phase_id, &loc.scope_id, &detail_snapshot)`, `reconcile_indexes()`, and (when `timer_snapshot` is `Some`) `write_active_timer(&timer)`, collecting EVERY rollback error instead of ignoring them with `let _ = ...`.
       - If all rollback steps succeed, returns `Err(commit_err)`. If any rollback step fails, returns `Err(TrackerError::GitError(format!("{commit_err}; rollback also failed: ...")))` including both the commit error and all rollback error messages.
  2. `crates/nebulous_cli/src/commands/mod.rs` (`handle_close`):
     - When `commit_changes` is `true`, delegate to `storage.close_item_and_commit(&resolved_id, summary, commit, merged, paths)?`, call `warn_if_capped(change.stopped_timer.as_ref())`, and pass `(change.detail, Some(commit_outcome.commit_sha), summary, json)` to `render_close`.
     - Remove the unlocked rollback block (`let _ = ...`) from `handle_close`.

Must still work:
  - Existing tests in `done_commit_safety.rs` (`done_commit_does_not_commit_untracked_secret_env`, `policy_rejected_done_commit_leaves_item_open_without_fix_entry`) and `cli_integration.rs` `neb done -c` tests.

Drops: none

Tests:
  - `post_close_commit_failure_rolls_back_item_and_timer` in `crates/nebulous_cli/tests/done_commit_safety.rs`: starts a timer on `BUG-0001`, creates a Git ref lockfile (`.git/<head_ref_name>.lock`) so `validate_documented_commit` passes but `git_commit_documented` fails when advancing `HEAD`, runs `neb done BUG-0001 -m "Trigger post-close commit failure" -c` -> exits non-zero, `BUG-0001` is rolled back to its pre-close status with zero `previous_fixes`, `HEAD` is unchanged, and the active timer on `BUG-0001` is restored.
  - `close_item_and_commit_waits_for_write_lock` in `crates/backend_core/src/workflow/lifecycle.rs` (unit test): holds `.tracker/.lock` on a background thread for ~300ms while calling `close_item_and_commit` on another thread -> proves `close_item_and_commit` blocks on the outer `with_write_lock`.
  - `close_item_and_commit_surfaces_rollback_failure` in `crates/backend_core/src/workflow/lifecycle.rs` (unit test): invokes the rollback helper when restoring item/timer state fails -> asserts the returned `Err(TrackerError::GitError(msg))` contains both the original commit failure and `"rollback"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub fn close_item_and_commit' crates/backend_core/src/workflow/lifecycle.rs && grep -q 'close_item_and_commit' crates/nebulous_cli/src/commands/mod.rs && grep -q 'fn post_close_commit_failure_rolls_back_item_and_timer' crates/nebulous_cli/tests/done_commit_safety.rs && grep -q 'fn close_item_and_commit_waits_for_write_lock' crates/backend_core/src/workflow/lifecycle.rs && grep -q 'fn close_item_and_commit_surfaces_rollback_failure' crates/backend_core/src/workflow/lifecycle.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 30 Step Contracts

### STEP 48A: Roll back working tree checkout in `pull_repo_with_auth` when post-merge reconcile fails (`BUG-0039`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 48A: Roll back working tree checkout in `pull_repo_with_auth` when post-merge `reconcile_indexes`, private staging, or commit fails (`BUG-0039`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/git_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:1380-1461 (pull_repo_with_auth merge & derived-index reconciliation)
  - crates/backend_core/tests/git_safety.rs:586-646 (pull_propagates_merge_reconcile_error_without_advancing_head)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter `git_commit_documented`, `push_repo_with_auth`, or `TrackerStorage::reconcile_indexes`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: When `pull_repo_with_auth` writes a merged tree to the working directory and a subsequent post-checkout step (`TrackerStorage::discover`, `reconcile_indexes`, private index staging, or `repo.commit`) fails, the working tree is rolled back cleanly to `local_commit`'s tree so no remote files or unreconciled derived indexes are left dirtying the workspace and a subsequent pull succeeds once the underlying error is fixed.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs` (`pull_repo_with_auth`):
     - Before writing the merged tree via `repo.checkout_tree(tree.as_object(), Some(CheckoutBuilder::default().safe()))`, capture `local_tree = local_commit.tree()?`.
     - Wrap the post-checkout sequence (`resolved_derived_index_conflict` reconciliation + private staging, signature resolution, and `repo.commit`) so that if any step returns `Err(err)` before `repo.commit` succeeds, `pull_repo_with_auth` restores the working directory to `local_tree`:
       - Force-checkout `local_tree` (`CheckoutBuilder::default().force().remove_untracked(false)`) so tracked files modified by the aborted merge checkout return to their pre-pull state while any pre-existing untracked files in the workspace are preserved.
       - Remove every file path introduced by `tree` that does not exist in `local_tree` (e.g., paths from `changed_files_between(&repo, Some(&local_tree), &tree)` absent from `local_tree`), pruning any newly emptied parent directories created under the repo workdir by those removed files.
     - If rollback itself encounters an error, include both the original error and the rollback error in the returned `Err(TrackerError::GitError(...))` instead of silently discarding rollback failures.

Must still work:
  - Successful 3-way merge pulls with and without derived-index conflicts (`git_safety.rs` and `workflow_integration.rs`).
  - Safe checkout conflict abort when local uncommitted changes conflict with the merge tree (must still abort without touching local modifications).
  - Pre-existing unrelated untracked files in the workspace must not be deleted on rollback.

Drops: none

Tests:
  - `pull_propagates_merge_reconcile_error_without_advancing_head` in `crates/backend_core/tests/git_safety.rs`: keeps existing HEAD assertion and additionally verifies that the working tree is clean of the remote feature files (`FEAT-0001`) after the failed pull.
  - `pull_rolls_back_workdir_when_merge_reconcile_fails` in `crates/backend_core/tests/git_safety.rs`: sets up divergent `origin` (adding `FEAT-0001` and a remote workspace file) and local workspace (adding `BUG-0001` plus corrupt `.tracker/project.toml` committed and an unrelated untracked `NOTES.tmp` file), runs `pull_repo_with_auth` -> returns `Err`, `HEAD` is unchanged, `FEAT-0001` and the remote workspace file do not exist on disk, `NOTES.tmp` is preserved, and after restoring valid `.tracker/project.toml` and committing, a subsequent `pull_repo_with_auth` succeeds cleanly.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn pull_propagates_merge_reconcile_error_without_advancing_head' crates/backend_core/tests/git_safety.rs && grep -q 'fn pull_rolls_back_workdir_when_merge_reconcile_fails' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 48B: Skip-and-report bad `phase.toml`/`scope.toml`/`item.toml` in `reconcile_indexes` and `compute_metrics_at`, and guard non-finite pace metrics (`BUG-0024` / `AUD-21`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 48B: Extend skip-and-report handling to `phase.toml`/`scope.toml` in `reconcile_indexes` and unreadable/bad-date items in `compute_metrics_at`, and guard non-finite pace metrics (`BUG-0024` / `AUD-21`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/reconcile.rs
  - crates/backend_core/src/workflow/metrics.rs
  - crates/backend_core/tests/storage_integration.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/reconcile.rs:34-295 (reconcile_indexes, collect_authoritative_items)
  - crates/backend_core/src/workflow/metrics.rs:104-296 (compute_metrics_at)
  - crates/backend_core/src/workflow/assist.rs:385-410 (compute_whats_next_at skip pattern)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not remove `PhaseEffortValuation.daily_pace_ratio` or change JSON field names on `ProjectMetricsReport`/`ReconcileReport`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: A single corrupt or future-schema `phase.toml`, `scope.toml`, or `item.toml` (or an item with an unparseable `updated_at`) no longer crashes `reconcile_indexes` or `compute_metrics_at` globally, and pace metrics never emit `NaN` or `Infinity`.

Contract & Behavior:
  1. `crates/backend_core/src/storage/reconcile.rs` (`TrackerStorage::reconcile_indexes`):
     - During both on-disk discovery and registered-entry reconciliation of `phase.toml` and `scope.toml`:
       - On `Err(TrackerError::UnsupportedSchema { .. })`: record `tracker_relative(self, &toml_path)` in `report.skipped_unsupported` and skip reconciling that phase/scope.
       - On `Err(TrackerError::TomlDeserialize { .. })`: record `tracker_relative(self, &toml_path)` in `report.skipped_malformed` and skip reconciling that phase/scope.
       - Other errors (e.g., `Io`, `SecurityError`) still propagate via `?`.
     - If an already-registered `phase_entry` or `scope_entry` is skipped due to `UnsupportedSchema` or `TomlDeserialize`, retain its registry entry in `valid_phases` / `valid_scopes` so repairing the file later does not require re-registration.
     - Sort and deduplicate (`sort()` + `dedup()`) `report.skipped_unsupported` and `report.skipped_malformed` so a bad registered manifest encountered in both discovery and reconciliation is reported once.
  2. `crates/backend_core/src/workflow/metrics.rs` (`TrackerStorage::compute_metrics_at`):
     - When `self.read_item_manifest(...)` returns `Err(TrackerError::UnsupportedSchema { .. } | TrackerError::TomlDeserialize { .. } | TrackerError::NotFound { .. })`, skip that item and continue computing metrics for all remaining valid items.
     - When `manifest.item.parsed_updated_at()` returns `Err(_)` on a non-completed item, skip stagnation evaluation for that item while still counting it in totals, logged minutes, and hotspot aggregates.
     - Guard division in both per-phase `target_days_equivalent` and project-level `target_days_equivalent`: return `0.0` whenever `target_daily_hours` is non-finite, `<= 0.0`, or `logged_hours / target_daily_hours` is non-finite (e.g., subnormal/tiny `target_daily_hours` producing `f64::INFINITY`).
     - Keep `PhaseEffortValuation.daily_pace_ratio` populated with the same finite-guarded value (documented as a compatibility alias for `target_days_equivalent`) so existing JSON consumers do not break and never receive `null`/non-finite floats.

Must still work:
  - Existing `reconcile_indexes` skip-and-report tests for `item.toml` (`storage_integration.rs:2545-2565`, `3005-3020`).
  - Existing `compute_metrics` / `compute_metrics_at` tests in `workflow_integration.rs`.

Drops: none

Tests:
  - `reconcile_skips_and_reports_malformed_and_unsupported_phase_and_scope_manifests` in `crates/backend_core/tests/storage_integration.rs`: creates a valid phase/scope/item alongside a malformed `phase.toml`, a future-schema (`schema_version = 9`) `phase.toml`, a malformed `scope.toml`, and a future-schema `scope.toml`; runs `reconcile_indexes()` -> succeeds, reconciles the valid phase/scope/item, preserves registered entries, and reports each bad manifest path once in `skipped_malformed` / `skipped_unsupported`.
  - `compute_metrics_skips_bad_items_bad_timestamps_and_guards_non_finite_pace` in `crates/backend_core/tests/workflow_integration.rs`: creates valid items alongside a malformed `item.toml`, a future-schema `item.toml`, and an open item with `updated_at = "not-a-timestamp"`, and sets `target_daily_hours = 1e-308`; calls `compute_metrics_at(...)` -> succeeds, includes the valid items and the bad-timestamp item's logged minutes, omits the bad-timestamp item from `stagnant_items`, and emits finite `0.0` (serializable to JSON without `null`) for `target_days_equivalent` and `daily_pace_ratio`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn reconcile_skips_and_reports_malformed_and_unsupported_phase_and_scope_manifests' crates/backend_core/tests/storage_integration.rs && grep -q 'fn compute_metrics_skips_bad_items_bad_timestamps_and_guards_non_finite_pace' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 48C: Fix `compat::unknown_keys` default-field re-injection and per-tier `MAX_*_SCHEMA_VERSION` writes (`BUG-0025` / `AUD-22`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 48C: Fix `compat::unknown_keys` default-field re-injection, enforce per-tier `MAX_*_SCHEMA_VERSION` without downgrading on write, and remove uncalled `compat::migrate` (`BUG-0025` / `AUD-22`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/compat.rs
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/tests/storage_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/compat.rs:61-166 (unknown_keys, stamp, migrate)
  - crates/backend_core/src/storage/mod.rs:738-926 (read_versioned, write_versioned, tier readers/writers)
  - crates/backend_core/src/models/item.rs:50-85 (MAX_ITEM_SCHEMA_VERSION, min_schema_version)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `MAX_ITEM_SCHEMA_VERSION` (`2`) or break unknown-key preservation for genuinely unknown future fields.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Explicit default fields suppressed by `#[serde(default, skip_serializing_if = "...")]` are no longer misclassified as unknown keys and re-injected forever, each manifest tier enforces its own maximum schema version, existing higher-version files are never silently downgraded on write, and the uncalled `compat::migrate` stub is removed.

Contract & Behavior:
  1. `crates/backend_core/src/storage/compat.rs`:
     - Define per-tier schema version constants:
       - `pub const MAX_PROJECT_SCHEMA_VERSION: u32 = 1;`
       - `pub const MAX_PHASE_SCHEMA_VERSION: u32 = 1;`
       - `pub const MAX_SCOPE_SCHEMA_VERSION: u32 = 1;`
     - Fix `pub fn unknown_keys<F>(old: &Table, roundtrip: F) -> Result<Table>`:
       - A candidate path present in `old` but absent from `known` is only genuinely unknown if **both**:
         1. Removing the path from `old` still round-trips to `known` (not a consumed non-default alias), **and**
         2. Mutating the path's value in `old` to an incompatible probe type/value (e.g., replacing a non-table value with an inline table containing a sentinel key, or replacing a table value with a sentinel integer/array) still succeeds and round-trips to `known` (proving the model ignores the key rather than deserializing a known `#[serde(default, skip_serializing_if = "...")]` field).
       - Known fields that held their default value (e.g. `b = ""` or `id_scheme = "sequential"` or `task = 0`) are therefore dropped instead of re-injected as unknown keys.
       - Genuinely unknown top-level and nested keys are still preserved.
     - Remove the uncalled no-op `pub fn migrate`.
  2. `crates/backend_core/src/storage/mod.rs`:
     - Pass the tier's max supported schema version into `read_versioned` and `write_versioned`:
       - `project.toml`: `compat::MAX_PROJECT_SCHEMA_VERSION` (`1`)
       - `phase.toml`: `compat::MAX_PHASE_SCHEMA_VERSION` (`1`)
       - `scope.toml`: `compat::MAX_SCOPE_SCHEMA_VERSION` (`1`)
       - `item.toml`: `crate::models::item::MAX_ITEM_SCHEMA_VERSION` (`2`)
     - In `write_versioned`: when `path` already exists on disk, capture `old_version = compat::check_readable(&old, path, max_supported)?` and stamp `version.max(old_version)` via `compat::stamp(&mut new, effective_version, old_had_key)` so an existing valid `schema_version = 2` manifest (e.g., a v2 `Bug` or `Feature` item) is never silently downgraded to `1` on write.

Must still work:
  - Existing `compat.rs` unit tests (`unknown_keys_filters_known_aliases_and_keeps_unknowns`, `stamp_*`, `check_readable_*`).
  - Existing `storage_integration.rs` schema compatibility tests (v1 bug has no `schema_version`, explicit `schema_version = 1` retained, `schema_version = 9` returns `UnsupportedSchema`, unknown keys survive writes).

Drops:
  - Removes the uncalled no-op `backend_core::storage::compat::migrate` stub (re-introduce when a real schema migration exists).

Tests:
  - `unknown_keys_ignores_explicit_default_fields` in `crates/backend_core/src/storage/compat.rs`: tests a struct with `#[serde(default, skip_serializing_if = "Option::is_none")]`, `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, and `#[serde(default, skip_serializing_if = "String::is_empty")]` where `old` explicitly sets default values alongside a genuinely unknown key `future_flag = true` -> `unknown_keys` returns only `future_flag = true` and drops the explicit default fields.
  - `write_versioned_preserves_higher_item_schema_and_rejects_unsupported_tiers` in `crates/backend_core/tests/storage_integration.rs`: (a) writes `schema_version = 2` on a `Bug` `item.toml`, updates the bug via `write_item_manifest`, and asserts `schema_version = 2` is preserved (not downgraded to `1`); (b) writes `id_scheme = "sequential"` explicitly in `project.toml`, updates via `write_project`, and asserts `id_scheme` is not re-injected as an unknown key; (c) writes `schema_version = 2` in `project.toml`, `phase.toml`, and `scope.toml` and asserts each tier reader returns `TrackerError::UnsupportedSchema { found: 2, supported: 1, .. }`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub const MAX_PROJECT_SCHEMA_VERSION' crates/backend_core/src/storage/compat.rs && grep -q 'pub const MAX_PHASE_SCHEMA_VERSION' crates/backend_core/src/storage/compat.rs && grep -q 'pub const MAX_SCOPE_SCHEMA_VERSION' crates/backend_core/src/storage/compat.rs && grep -q 'fn unknown_keys_ignores_explicit_default_fields' crates/backend_core/src/storage/compat.rs && grep -q 'fn write_versioned_preserves_higher_item_schema_and_rejects_unsupported_tiers' crates/backend_core/tests/storage_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 48D: Harden `parse_roadmap`, scope `import_plan` `source_ref` per phase, and skip malformed `item.toml` in `source_ref` scans (`BUG-0026` / `AUD-23`, `TASK-0093`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 48D: Harden `parse_roadmap` code-fence/escape/comma handling, scope `import_plan` `source_ref` per phase, and skip malformed `item.toml` in `source_ref` scans (`BUG-0026` / `AUD-23`, `TASK-0093`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/planning/mod.rs
  - crates/backend_core/src/planning/import.rs
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/plan_import.rs
READ_ONLY_REFS:
  - crates/backend_core/src/planning/mod.rs:31-120,256-316 (parse_roadmap, split_table_row, parse_target_files)
  - crates/backend_core/src/planning/import.rs:77-195 (import_plan::run)
  - crates/backend_core/src/mcp/mod.rs:2639-2685 (item_id_from_orrery_step)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `PlanStep`, `ImportReport`, or `PLAN_CLOSE_SUMMARY` public types.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `parse_roadmap` ignores fenced code blocks and handles escaped backslashes before pipes and tight comma lists accurately; `import_plan` scopes `source_ref` matching to the target phase; and both `import_plan` and MCP `item_id_from_orrery_step` skip malformed/future-schema `item.toml` files instead of failing globally.

Contract & Behavior:
  1. `crates/backend_core/src/planning/mod.rs`:
     - Track Markdown fenced code block state (opening ```` ``` ```` or `~~~` with 3+ fence chars; closed only by a matching line of at least the same length of the same fence char with only trailing whitespace) inside `parse_roadmap`. While inside a fenced code block, ignore all lines for heading detection (`## `, `### `) and table row collection (`|`).
     - Fix `split_table_row`: count consecutive backslashes preceding `|` so an odd count escapes `|` into a literal `|` while an even count leaves those backslashes literal and treats `|` as a column delimiter (including at the end of the row: trailing `\\|` strips the closing delimiter `|` and keeps `\` in the last cell, whereas trailing `\|` keeps literal `|` in the last cell). Unescape `\\` before `|` consistently.
     - Relax `parse_target_files`: split on `,` (instead of strictly `", "`), trimming each entry and stripping trailing `(NEW)` / `(DEL)`.
  2. `crates/backend_core/src/planning/import.rs`:
     - Build `by_source_ref` only from items inside `phase_index` (the resolved target phase) rather than `index.all_items()`, so reusing a `STEP` ID in another phase never hijacks/retitles another phase's item or errors with `Duplicate source_ref`.
     - When scanning `phase_index` items to populate `by_source_ref`, skip items whose `storage.read_item_manifest(...)` returns `Err(TrackerError::TomlDeserialize { .. } | TrackerError::UnsupportedSchema { .. })` instead of aborting `import_plan`.
  3. `crates/backend_core/src/mcp/mod.rs` (`item_id_from_orrery_step`):
     - When scanning `index.all_items()`, skip items whose `storage.read_item_manifest(...)` returns `Err(TrackerError::TomlDeserialize { .. } | TrackerError::UnsupportedSchema { .. })` instead of aborting step resolution.

Must still work:
  - All existing `planning::tests::*` unit tests and `tests/plan_import.rs` integration tests.
  - Real `STEPPED_IMPLEMENTATION_PLAN.md` parsing and idempotent `neb plan import`.
  - Duplicate `source_ref` within the same target phase still returns `TrackerError::ValidationError`.

Drops: none

Tests:
  - `parse_roadmap_ignores_fenced_code_blocks_and_handles_escaped_backslashes` in `crates/backend_core/src/planning/mod.rs`: feeds a roadmap containing a fenced code block under `### Up Next` with fake `| ... |` rows and a `## Fake Heading`, a row with `foo\\|bar` (escaped backslash before delimiter) and `a\|b` (escaped pipe) and trailing `\\|`, and target files `src/a.rs,src/b.rs (NEW)` without space after comma -> parses only real rows with exact expected cells and target files.
  - `import_plan_scopes_source_ref_per_phase_and_skips_malformed_items` in `crates/backend_core/tests/plan_import.rs`: imports `STEP 1` into `pre_production`, corrupts an unrelated `item.toml` in `production`, then imports a different `STEP 1` into `production` -> succeeds without hijacking `pre_production`'s item or failing on the malformed `item.toml`.
  - `mcp_orrery_step_resolution_skips_malformed_items` in `crates/backend_core/tests/plan_import.rs`: creates a task with `source_ref = "STEP 9A"`, corrupts an unrelated `item.toml`, then calls MCP `update_item_status` with only `orrery: { step_title: "9A: Test" }` -> resolves `STEP 9A` and updates its status without failing on the corrupt item.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn parse_roadmap_ignores_fenced_code_blocks_and_handles_escaped_backslashes' crates/backend_core/src/planning/mod.rs && grep -q 'fn import_plan_scopes_source_ref_per_phase_and_skips_malformed_items' crates/backend_core/tests/plan_import.rs && grep -q 'fn mcp_orrery_step_resolution_skips_malformed_items' crates/backend_core/tests/plan_import.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 48E: Share `TrackerIndex` in `predict_defaults`, saturate timer elapsed minutes, remove duplicate timer call in `start_work_item`, and fix `count_phase_items`/`suggest_next_stage` (`BUG-0030` / `AUD-27`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 48E: Share `TrackerIndex` in `predict_defaults`, saturate timer elapsed minutes, remove duplicate timer write in `start_work_item`, and fix `count_phase_items`/`suggest_next_stage` (`BUG-0030` / `AUD-27`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/workflow/assist.rs
  - crates/backend_core/src/models/timer.rs
  - crates/backend_core/src/workflow/timer.rs
  - crates/backend_core/src/workflow/lifecycle.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/workflow/assist.rs:220-315,707-748 (resolve_active_or_inferred_item_id, predict_defaults, count_phase_items, suggest_next_stage)
  - crates/backend_core/src/models/timer.rs:53-60 (elapsed_minutes_at)
  - crates/backend_core/src/workflow/timer.rs:189-203 (timer_status_at)
  - crates/backend_core/src/workflow/lifecycle.rs:265-374 (start_work_item, update_item_status_reporting)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public signatures of `predict_defaults`, `resolve_active_or_inferred_item_id`, `start_work_item`, `update_item_status_reporting`, `elapsed_minutes_at`, or `timer_status_at`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate redundant index loading in `predict_defaults`, prevent stale `phase.toml` counts or final custom phases from emitting bogus `AdvanceStage` recommendations, saturate `u32` timer elapsed minutes instead of truncating, and eliminate the duplicate `switch_or_start_timer` write in `start_work_item`.

Contract & Behavior:
  1. `crates/backend_core/src/workflow/assist.rs`:
     - Factor an internal helper accepting `&TrackerIndex` (e.g., `compute_whats_next_with_index` and `resolve_active_or_inferred_item_id_with_index`) so `predict_defaults` loads `TrackerIndex` once and shares it between `compute_whats_next` and `resolve_active_or_inferred_item_id`.
     - In `count_phase_items(phase_idx: &PhaseIndex)`: count strictly from the authoritative scope stubs in `phase_idx.scopes`; remove the fallback to `phase_idx.manifest.summary.total_items` when `total == 0` so an empty phase with stale summary counts never emits `NextActionKind::AdvanceStage`.
     - In `suggest_next_stage(current_phase_id: &str, registered_phases: &[&str]) -> Option<String>`: for non-canonical (custom) phases, if `current_phase_id` is found at the last position of `registered_phases` (`pos + 1 >= registered_phases.len()`), return `None` instead of falling back to `"production"`.
  2. `crates/backend_core/src/models/timer.rs` (`ActiveTimer::elapsed_minutes_at`) and `crates/backend_core/src/workflow/timer.rs` (`TrackerStorage::timer_status_at`):
     - Replace `(seconds / 60) as u32` and `(elapsed_seconds / 60) as u32` with saturating conversion `u32::try_from(...).unwrap_or(u32::MAX)` so extreme elapsed spans never wrap/truncate.
  3. `crates/backend_core/src/workflow/lifecycle.rs` (`TrackerStorage::start_work_item`):
     - Eliminate the duplicate `switch_or_start_timer` write: update the item's status to `ItemStatus::InProgress` without starting a `note: None` timer first, then call `self.switch_or_start_timer(&canonical_id, note)?` once (while `update_item_status` / `update_item_status_reporting` called directly still auto-starts the timer on `InProgress`).

Must still work:
  - Direct calls to `update_item_status(id, ItemStatus::InProgress)` and `update_item_status_reporting(id, ItemStatus::InProgress)` still auto-start/switch the timer.
  - Canonical stage progression (`pre_production` -> `production` -> `post_production` -> `None`) and existing `workflow_integration.rs` `AdvanceStage` and `start_work_item` tests.

Drops: none

Tests:
  - `predict_defaults_and_custom_stage_advancement_edge_cases` in `crates/backend_core/tests/workflow_integration.rs`: (a) verifies an empty phase whose `phase.toml` has stale `total_items = 3, completed_items = 3` does not emit `AdvanceStage`; (b) verifies a custom final phase with all items completed produces no `AdvanceStage` recommendation (does not suggest `"production"`); (c) verifies `predict_defaults` returns the expected `active_item_id` and `recommended_item_id`.
  - `timer_elapsed_minutes_saturates_without_truncation` in `crates/backend_core/tests/workflow_integration.rs`: creates an `ActiveTimer` with `started_at = "1970-01-01T00:00:00Z"` and evaluates `elapsed_minutes_at` and `timer_status_at` at a far-future timestamp exceeding `u32::MAX` minutes (e.g. year `9999` or via `Timestamp::from_second(i64::from(u32::MAX) * 60 + 120)`) -> both return `u32::MAX` rather than wrapping.
  - `start_work_item_preserves_note_without_duplicate_timer_write` in `crates/backend_core/tests/workflow_integration.rs`: starts work on an open item with `note = Some("focus session")` -> item becomes `InProgress`, `.timer.toml` has `note = Some("focus session")` and `item_id == canonical_id`, and `stopped_previous` behaves identically when switching from another item.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn predict_defaults_and_custom_stage_advancement_edge_cases' crates/backend_core/tests/workflow_integration.rs && grep -q 'fn timer_elapsed_minutes_saturates_without_truncation' crates/backend_core/tests/workflow_integration.rs && grep -q 'fn start_work_item_preserves_note_without_duplicate_timer_write' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 48F: Path normalization, atomic temp filter, auth retry guard, ingestion hygiene, and `.gitignore` cleanup (`BUG-0032` / `AUD-32`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 48F: Share path normalization across `registry.rs`/`storage/mod.rs`, narrow `is_temp_atomic_path`, skip auth retry doubling in `fetch_repo_with_auth`, fix `ingestion` symlink/parse/`ensure_items_dir` hygiene, and remove legacy `.gitignore` entry (`BUG-0032` / `AUD-32`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/models/registry.rs
  - crates/backend_core/src/storage/mod.rs
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/ingestion/mod.rs
  - .gitignore
  - crates/backend_core/tests/storage_integration.rs
  - crates/backend_core/tests/git_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/registry.rs:280-335,715-732 (find_project_index, normalize_query_path_str)
  - crates/backend_core/src/storage/mod.rs:1607-1619 (normalize_comparable_path_str)
  - crates/backend_core/src/git_sync/mod.rs:610-613,1169-1202 (is_temp_atomic_path, fetch_repo_with_auth)
  - crates/backend_core/src/ingestion/mod.rs:190-205,333-350,730-738,915-928 (ingest_project_directory, promote_component_to_scope, collect_component_files)
  - .gitignore:1-16
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public registry TOML schema or component manifest schema.

[PRE_GATE]
grep -q 'fn pull_rolls_back_workdir_when_merge_reconcile_fails' crates/backend_core/tests/git_safety.rs && grep -q 'pub const MAX_PROJECT_SCHEMA_VERSION' crates/backend_core/src/storage/compat.rs

[MUTATION_SPEC]
Goal: Deduplicate path normalization between `storage` and `registry`, stop `is_temp_atomic_path` from hiding normal files containing `.tmp.`, stop `fetch_repo_with_auth` from doubling failed auth attempts, prevent symlink-following and silent manifest parse loss in `ingestion`, and remove the legacy `/.tracker/.keyring_fallback` line from `.gitignore`.

Contract & Behavior:
  1. `crates/backend_core/src/storage/mod.rs` & `crates/backend_core/src/models/registry.rs`:
     - Extract a shared `pub(crate) fn normalize_path_str(raw: &str) -> String` in `crates/backend_core/src/storage/mod.rs` (trims, converts `\` to `/`, strips Windows `//?/UNC/` -> `//` and `//?/` -> ``, strips trailing `/` while preserving `/` and `<drive>:/`).
     - Use `normalize_path_str` in both `storage/mod.rs` (`normalize_comparable_path_str`) and `models/registry.rs` (`normalize_display_path`, `find_project_index`, `find_project_index_by_root`).
     - In `GlobalProjectRegistry::find_project_index`, compare `normalize_path_str(&p.root_path)` and `normalize_path_str(&p.tracker_path)` against `norm_query` and `canonical_query` (instead of raw equality on stored paths).
  2. `crates/backend_core/src/git_sync/mod.rs`:
     - Narrow `is_temp_atomic_path(path: &str) -> bool` so it only matches atomic temp filenames whose basename ends with `.tmp.<ascii_digits>.<ascii_digits>` (matching `atomic.rs`'s `.{file_name}.tmp.{pid}.{seq}` format), and does NOT match arbitrary files like `notes.tmp.txt` or `foo.tmp.rs`.
     - In `fetch_repo_with_auth`: when the initial `remote.fetch(&[&tracking_refspec], ...)` fails, inspect the `git2::Error`; if it is an authentication/credential failure (`err.code() == git2::ErrorCode::Auth`, or `err.class() == git2::ErrorClass::Ssh` / `git2::ErrorClass::Http` with an auth failure), return `Err(err.into())` immediately without retrying a second `remote.fetch` with fresh `attempts = 0`.
  3. `crates/backend_core/src/ingestion/mod.rs`:
     - Replace `if !path.is_file()` in both `ingest_project_directory` and `collect_component_files` with `if !entry.file_type().is_some_and(|ft| ft.is_file())` so symlinks to files are never followed or recorded as tracked source files.
     - In `ingest_project_directory`, when `on_disk_manifest_path` exists and is a regular file (`symlink_metadata` is a file), propagate I/O and TOML parse errors from reading/parsing `nebulous.component.toml` (attaching the file path on `TomlDeserialize`) instead of silently discarding them via `.ok()`.
     - In `promote_component_to_scope`, replace raw `fs::create_dir_all(self.items_dir(...))` with `self.ensure_items_dir(&resolved_phase, &resolved_scope_id)?`.
  4. `.gitignore`:
     - Remove the obsolete `/.tracker/.keyring_fallback` line.

Must still work:
  - Existing `path_containment.rs` symlink-rejection tests for `nebulous.component.toml` (`component_manifest_path` still rejects symlinked/escaping manifests).
  - Existing `storage_integration.rs` ingestion, component promotion, and registry lookup tests.
  - Existing `git_safety.rs`, `credential_hygiene.rs`, and `workflow_integration.rs` fetch/pull/commit tests.

Drops: none

Tests:
  - `is_temp_atomic_path_only_matches_atomic_temp_suffix` in `crates/backend_core/src/git_sync/mod.rs` (unit test): asserts `.item.toml.tmp.1234.5` and `.tracker/.project.toml.tmp.99.1` return `true`, while `src/notes.tmp.txt`, `src/foo.tmp.rs`, and `.tmp.abc.def` return `false`.
  - `ingestion_skips_symlinks_and_surfaces_malformed_component_manifest` in `crates/backend_core/tests/storage_integration.rs`: (a) verifies a symlinked file inside a component directory is excluded from tracked files (Unix `#[cfg(unix)]`); (b) writes malformed TOML to `<comp>/nebulous.component.toml` and asserts `ingest_project_directory` returns `Err(TrackerError::TomlDeserialize { .. })` instead of silently ignoring or overwriting it; (c) verifies `GlobalProjectRegistry::find_project` matches an entry whose stored `root_path` has a trailing slash or Windows backslash against a normalized query path.
  - `fetch_repo_with_auth_does_not_double_retry_auth_failure` in `crates/backend_core/tests/git_safety.rs`: points a repo remote at a local mock HTTP listener returning `401 Unauthorized` and counts incoming HTTP requests during `fetch_repo_with_auth` with a PAT -> asserts `fetch_repo_with_auth` returns `Err` and the mock listener received at most one authenticated fetch sequence (not doubled by the refspec fallback retry).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'pub(crate) fn normalize_path_str' crates/backend_core/src/storage/mod.rs && grep -q 'fn is_temp_atomic_path_only_matches_atomic_temp_suffix' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn ingestion_skips_symlinks_and_surfaces_malformed_component_manifest' crates/backend_core/tests/storage_integration.rs && grep -q 'fn fetch_repo_with_auth_does_not_double_retry_auth_failure' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 31 Step Contracts

### STEP 49A: Scope `rollback_merge_checkout` to merge-touched and reconciled derived paths (`BUG-0044`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 49A: Scope `rollback_merge_checkout` to merge-touched and reconciled derived paths so unrelated unstaged tracked-file edits are preserved (`BUG-0044`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/git_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:1453-1580 (pull_repo_with_auth commit_result, rollback_merge_checkout)
  - crates/backend_core/tests/git_safety.rs:640-776 (pull_rolls_back_workdir_when_merge_reconcile_fails)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter fast-forward pull behavior or weaken safe-checkout conflict checks.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: When `pull_repo_with_auth` rolls back a 3-way merge checkout after a post-checkout failure (reconcile, private staging, or commit), only paths touched by the merge (plus any derived `.tracker/` index paths reconciled during the attempt) are restored from `local_tree`; unrelated unstaged local edits to tracked files are preserved.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Update `rollback_merge_checkout` (and its call site in `pull_repo_with_auth`) to compute the paths changed between `local_tree` and `merged_tree` via `changed_files_between(repo, Some(local_tree), merged_tree)?`.
     - Partition those paths into:
       - `added_paths`: paths absent from `local_tree` (`local_tree.get_path(Path::new(p)).is_err()`), removed from workdir (along with newly emptied parent directories) and from the Git index as before.
       - `restore_paths`: paths present in `local_tree` (`local_tree.get_path(Path::new(p)).is_ok()`), plus—when `resolved_derived_index_conflict` was true—any dirty derived `.tracker/` index paths under `.tracker/` (`is_derived_tracker_index_path`) that exist in `local_tree` (deduplicated).
     - Only invoke `repo.checkout_tree(local_tree.as_object(), Some(&mut checkout))` when `!restore_paths.is_empty()`. Configure `CheckoutBuilder` with `.force().remove_untracked(false).disable_pathspec_match(true)` and add each path in `restore_paths` via `.path(rel_path)`. Never invoke an unscoped `checkout_tree(..., force)` with zero pathspecs.

Must still work:
  - Existing `pull_rolls_back_workdir_when_merge_reconcile_fails` test in `git_safety.rs` (remote files removed, `.tracker/` restored, pre-existing untracked `NOTES.tmp` preserved, subsequent pull succeeds).
  - All other `git_safety.rs` and `workflow_integration.rs` pull/merge/sync tests.

Drops: none

Tests:
  - `pull_rollback_preserves_unrelated_unstaged_tracked_edits` in `crates/backend_core/tests/git_safety.rs`: in a remote pair with a committed tracked file `README.md`, make an unrelated unstaged local edit to `README.md` in workspace 2 (not modified by the remote commit), trigger a post-checkout reconcile failure during `pull_repo_with_auth` (corrupt `.tracker/project.toml`), and assert `pull_repo_with_auth` returns `Err`, remote merge-added files are removed, and `README.md` still contains the user's exact unstaged local edit.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'disable_pathspec_match' crates/backend_core/src/git_sync/mod.rs && grep -q 'fn pull_rollback_preserves_unrelated_unstaged_tracked_edits' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 49B: Fix `read_next_jsonrpc_message` truncated-frame EOF handling (`BUG-0021`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 49B: Handle EOF before header terminator and truncated message bodies in `read_next_jsonrpc_message` so `serve_io` emits `-32600` instead of crashing (`BUG-0021` / `AUD-18`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:217-262,2512-2620 (serve_io, read_next_jsonrpc_message)
  - crates/backend_core/tests/mcp_protocol.rs:1-120 (framed stdio helpers and framing tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change JSON-RPC response formatting or `MAX_MCP_MESSAGE_BYTES`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Truncated `Content-Length` stdio frames (EOF before the blank header-terminator line, or EOF mid-body before `Content-Length` bytes arrive) produce a framed JSON-RPC `-32600` Invalid Request response and allow `serve_io` to exit cleanly (`Ok(())`) instead of crashing with `UnexpectedEof`.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`read_next_jsonrpc_message`):
     - Track whether the blank header-terminator line (`hdr_trimmed.is_empty()`) was observed before the header `while` loop ends.
     - If EOF is reached in the header loop before seeing the blank terminator line, return `Ok(Some(IncomingFrame::Rejected { reason, framed: true }))` with a descriptive reason mentioning truncated/EOF header instead of falling through to `read_exact`.
     - When reading the `len`-byte body via `reader.read_exact(&mut buf)`, catch `io::ErrorKind::UnexpectedEof` and return `Ok(Some(IncomingFrame::Rejected { reason, framed: true }))` with a descriptive reason mentioning truncated/EOF body. Propagate all non-EOF `io::Error` kinds as `Err`.

Must still work:
  - Valid `Content-Length`-framed and line-delimited JSON-RPC requests, multi-header order, oversized `Content-Length`, invalid `Content-Length`, and overlong line recovery in `mcp_protocol.rs`.
  - Clean EOF at frame boundary still returns `Ok(None)` so `serve_io` exits cleanly with no spurious error reply.

Drops: none

Tests:
  - `truncated_header_without_terminator_emits_invalid_request_and_does_not_crash` in `crates/backend_core/tests/mcp_protocol.rs`: feed `b"Content-Length: 42\r\n"` (no blank line) into `serve_io` -> `serve_io` returns `Ok(())` and emits 1 framed `-32600` error reply with `id: null`.
  - `truncated_body_emits_invalid_request_and_does_not_crash` in `crates/backend_core/tests/mcp_protocol.rs`: feed `b"Content-Length: 50\r\n\r\n{\"jsonrpc\":\"2.0\""` into `serve_io` -> `serve_io` returns `Ok(())` and emits 1 framed `-32600` error reply with `id: null`.
  - `valid_message_followed_by_truncated_frame_serves_first_and_rejects_second` in `crates/backend_core/tests/mcp_protocol.rs`: feed a valid framed `ping` followed by a truncated body into `serve_io` -> `serve_io` returns `Ok(())` and emits 2 framed replies (reply 0 is valid `id: 7` ping response; reply 1 is `-32600` error with `id: null`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn truncated_header_without_terminator_emits_invalid_request_and_does_not_crash' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn truncated_body_emits_invalid_request_and_does_not_crash' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn valid_message_followed_by_truncated_frame_serves_first_and_rejects_second' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 49C: Enforce `deny_unknown_fields`, strict enums, `resolve_phase_alias`, and active-phase Orrery lookup across all 24 MCP tools (`BUG-0021`, `BUG-0045`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 49C: Enforce `deny_unknown_fields` (preserving `orrery`), strict enum validation, `resolve_phase_alias`, and active-phase `item_id_from_orrery_step` disambiguation across all 24 MCP tools (`BUG-0021` / `AUD-18`, `BUG-0045`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
  - crates/backend_core/tests/mcp_orrery_context.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:889-2450,2639-2693 (call_tool, all 24 tool_* handlers, select_best_active_item, item_id_from_orrery_step)
  - crates/backend_core/src/models/phase.rs:23-60 (resolve_phase_alias)
  - crates/backend_core/tests/mcp_orrery_context.rs:1-144 (existing Orrery step tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not rename any MCP tool or remove existing field aliases.

[PRE_GATE]
grep -q 'fn truncated_body_emits_invalid_request_and_does_not_crash' crates/backend_core/tests/mcp_protocol.rs

[MUTATION_SPEC]
Goal: All 24 MCP tools reject misspelled or unknown parameters (while accepting the reserved `orrery` context object), reject invalid enum values instead of silently defaulting, honor phase aliases consistently, and disambiguate duplicate `source_ref` across phases by active phase in `item_id_from_orrery_step`.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` — `deny_unknown_fields` + reserved `orrery` on all 24 tools:
     - In `call_tool`, normalize `Value::Null` arguments to `json!({})` before dispatching so parameterless or all-default tools still accept omitted/`null` arguments.
     - Add `#[serde(deny_unknown_fields)]` and `#[serde(default, rename = "orrery")] _orrery: Option<Value>` (or `orrery: Option<Value>` where read) to every one of the 24 `tool_*` `Args` structs, including `tool_list_projects` and `tool_git_status` (which must deserialize an `Args` struct instead of ignoring `_args: Value`).
     - Reject any unknown field with `TrackerError::ValidationError`.
  2. `crates/backend_core/src/mcp/mod.rs` — strict enum validation:
     - `tool_upsert_component_manifest`: validate `component_type` (when provided) via `ComponentType::from_str(ctype)?` before creating/mutating the manifest; return `TrackerError::ValidationError` on unrecognized values instead of falling back to the raw string.
     - `tool_record_rolling_update`: validate `item_type` via `ItemType::from_str(&parsed.item_type)?` and `severity` via `Severity::from_str(&parsed.severity)?` before mutating any manifest or item on disk; return `TrackerError::ValidationError` on unrecognized values instead of silently defaulting.
  3. `crates/backend_core/src/mcp/mod.rs` — `resolve_phase_alias` consistency:
     - Apply `resolve_phase_alias` to user-supplied phase filters/targets and `active_phase` in `tool_list_items`, `tool_list_crate_boundaries`, `select_best_active_item`, `tool_promote_component_to_scope`, and `tool_record_rolling_update`.
  4. `crates/backend_core/src/mcp/mod.rs` — active-phase disambiguation in `item_id_from_orrery_step` (`BUG-0045`):
     - Collect matching `(loc.phase_id, manifest.item.id)` pairs across `index.all_items()` (continuing to skip `TomlDeserialize` / `UnsupportedSchema` items).
     - If 0 total matches -> `ValidationError("no item has source_ref 'STEP <ID>'")`.
     - If 1 total match -> return that item ID.
     - If >1 total matches -> filter to matches whose `resolve_phase_alias(&phase_id) == resolve_phase_alias(&index.project.project.active_phase)`. If exactly 1 active-phase match exists, return it; otherwise return `ValidationError("{n} items have source_ref 'STEP <ID>': ...")`.

Must still work:
  - All existing tests in `mcp_orrery_context.rs` (including `duplicate_source_ref_is_an_error` when two duplicates exist in the active phase), `plan_import.rs`, `mcp_protocol.rs`, `workflow_integration.rs`, and `cli_integration.rs`.
  - Existing parameter aliases (`id`, `phase`, `scope`, `type`, `kind`, `desc`, `notes`, `summary`, etc.) on all 24 tools.

Drops:
  - Unrecognized/misspelled parameters on the 23 MCP tools that previously ignored them now return `ValidationError` (reserved `orrery` remains accepted on all 24 tools).
  - Invalid `component_type` on `upsert_component_manifest` and invalid `item_type`/`severity` on `record_rolling_update` now return `ValidationError` instead of silently accepting raw strings or defaulting.

Tests:
  - `all_mcp_tools_reject_unknown_fields_and_accept_orrery` in `crates/backend_core/tests/mcp_protocol.rs`: iterate over all 24 tools from `McpServer::list_tools()` and assert that calling each with `{"__unknown_param__": 1}` returns `Err(TrackerError::ValidationError(_))`, and that `list_projects` and `git_status` accept both `json!({})` and `json!({"orrery": {"event": "step_start"}})`.
  - `mcp_strict_enum_and_phase_alias_validation` in `crates/backend_core/tests/mcp_protocol.rs`: assert `upsert_component_manifest` rejects `component_type: "not_a_type"`, `record_rolling_update` rejects invalid `item_type`/`severity` without creating an item or mutating the manifest, and `list_items` / `list_crate_boundaries` / `get_active_task` resolve phase aliases (e.g. `"prod"` -> `"production"`, `"pre"` -> `"pre_production"`).
  - `orrery_step_resolution_disambiguates_duplicate_source_ref_by_active_phase` in `crates/backend_core/tests/mcp_orrery_context.rs`: create two tasks with `source_ref = "STEP 1"`, one in `pre_production` and one in `production` (active phase), call `update_item_status` with `orrery.step_title = "1: Init"`, and assert it resolves and updates the `production` task rather than failing with an ambiguity error.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn all_mcp_tools_reject_unknown_fields_and_accept_orrery' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn mcp_strict_enum_and_phase_alias_validation' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn orrery_step_resolution_disambiguates_duplicate_source_ref_by_active_phase' crates/backend_core/tests/mcp_orrery_context.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 49D: Lock multi-write component RMW paths in MCP and CLI (`BUG-0034`, `BUG-0021`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 49D: Lock multi-write component read-modify-write paths under `with_write_lock` in MCP and CLI `ComponentCommand::Pin` (`BUG-0034`, `BUG-0021` / `AUD-18`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:1587-2152 (tool_upsert_component_manifest, tool_record_rolling_update, tool_record_verification_run, tool_pin_stable_release, tool_rollback_to_pinned_release)
  - crates/nebulous_cli/src/commands/mod.rs:2637-2705 (ComponentCommand::Pin)
  - crates/backend_core/src/storage/mod.rs:345-395 (with_write_lock reentrancy)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change CLI flags, JSON output schemas, or `TrackerStorage::with_write_lock` semantics.

[PRE_GATE]
grep -q 'fn mcp_strict_enum_and_phase_alias_validation' crates/backend_core/tests/mcp_protocol.rs

[MUTATION_SPEC]
Goal: Multi-step component read-modify-write paths in MCP (`upsert_component_manifest`, `record_rolling_update`, `record_verification_run`, `rollback_to_pinned_release`) and CLI (`ComponentCommand::Pin`) validate inputs before writing and execute their entire read-modify-write sequence inside a single `storage.with_write_lock` critical section so concurrent writers cannot lose updates or interleave partial state.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs`:
     - `tool_upsert_component_manifest`: run the `read_component_manifest` -> mutate -> `write_component_manifest` -> reload sequence inside a single `storage.with_write_lock(|storage| { ... })`.
     - `tool_record_rolling_update`: validate all inputs (`dependency_name`, `new_version`, `item_type`, `severity`) before acquiring the write lock or writing anything, then run the entire sequence (`read_component_manifest`, adding missing dependency if needed, updating/creating the tracking item, and `record_component_rolling_update`) inside a single `storage.with_write_lock(|storage| { ... })`.
     - `tool_record_verification_run`: run `record_component_verification` and the optional linked-item `desc.md` update inside a single `storage.with_write_lock(|storage| { ... })`.
     - `tool_rollback_to_pinned_release`: when `!parsed.dry_run`, run the component read, optional `rollback_component_to_pinned`, and `record_regression` inside a single `storage.with_write_lock(|storage| { ... })`. (When `parsed.dry_run` is true, take no write lock.)
  2. `crates/nebulous_cli/src/commands/mod.rs` (`ComponentCommand::Pin`):
     - Parse and validate all `--dep NAME=VERSION` pairs upfront before taking the lock or mutating disk, so an invalid `--dep` (even after a valid one) leaves the component manifest completely untouched.
     - Wrap the `read_component_manifest` -> apply `--dep` updates -> `write_component_manifest` -> `pin_component_release` sequence inside a single `storage.with_write_lock(|storage| { ... })`.

Must still work:
  - Reentrant `with_write_lock` calls inside `write_component_manifest`, `create_item`, `record_component_rolling_update`, `record_component_verification`, `pin_component_release`, `rollback_component_to_pinned`, and `record_regression` (same thread holds lock cleanly without deadlocking).
  - Existing `mcp_protocol.rs` dry-run tests and `cli_integration.rs` component/MCP session tests.

Drops: none

Tests:
  - `mcp_component_mutations_serialize_under_write_lock` in `crates/backend_core/tests/mcp_protocol.rs`: acquire `.tracker/.lock` via `storage.with_write_lock` on a holder thread (signaling via channel/barrier and holding briefly), invoke `upsert_component_manifest` and `record_rolling_update` from worker threads while the lock is held, and assert they wait for lock release rather than racing and that all updates (component tags/deps and rolling update entries) are preserved on disk.
  - `cli_component_pin_rejects_invalid_dep_without_mutating_manifest` in `crates/nebulous_cli/tests/cli_integration.rs`: run `neb component pin <id> --dep good=1.0 --dep badpair` against an initialized component and assert the command exits non-zero and `nebulous.component.toml` on disk is byte-for-byte unchanged (neither `good=1.0` nor a pinned release was written).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn mcp_component_mutations_serialize_under_write_lock' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn cli_component_pin_rejects_invalid_dep_without_mutating_manifest' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 49E: Workspace-relative MCP response paths, `git_fetch` `dry_run` default, and session-isolated `switch_project` (`BUG-0021`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 49E: Return workspace-relative paths from `create_item`/`upsert_component_manifest`, align `git_fetch` `dry_run` default to `true`, and isolate `switch_project` to session by default (`BUG-0021` / `AUD-18`)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:670-685,822-833,1294-1346,1460-1500,1587-1679,2160-2189 (switch_project, git_fetch, create_item, upsert_component_manifest)
  - crates/backend_core/src/storage/mod.rs:1590-1635 (normalize_relative_path)
  - crates/backend_core/tests/workflow_integration.rs:3021-3051 (mcp_git_fetch_dry_run_reports_status_without_a_remote)
  - crates/backend_core/tests/mcp_protocol.rs:308-348 (switch_project_dry_run_leaves_registry)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `projects.toml` file format or `list_projects` read-only behavior.

[PRE_GATE]
grep -q 'fn mcp_component_mutations_serialize_under_write_lock' crates/backend_core/tests/mcp_protocol.rs

[MUTATION_SPEC]
Goal: MCP write tools stop leaking absolute host paths, `git_fetch` defaults `dry_run` to `true` (matching `CHANGELOG.md:18` and all other network/write MCP tools), and `switch_project` isolates project switching to the current MCP session unless `persist: true` is explicitly passed.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` — workspace-relative paths:
     - `tool_create_item`: strip `storage.project_root()` from `item_toml_path` and `item_desc_path` and normalize with `normalize_relative_path` so `item_toml` and `desc_md` in the JSON result are workspace-relative POSIX paths (e.g. `.tracker/phases/.../item.toml`), never absolute host paths.
     - `tool_upsert_component_manifest`: strip `storage.project_root()` from `written_path` and normalize with `normalize_relative_path` so `manifest_path` in the JSON result is a workspace-relative POSIX path (e.g. `crates/demo/nebulous.component.toml` or `nebulous.component.toml`), never an absolute host path.
  2. `crates/backend_core/src/mcp/mod.rs` — `git_fetch` `dry_run` default:
     - Change `tool_git_fetch` `Args::dry_run` to `#[serde(default = "default_true")]` so omitting `dry_run` runs in dry-run mode (no network I/O).
     - Update `git_fetch`'s `McpToolDefinition` description and `input_schema.properties.dry_run.default` to `true`, matching `git_pull`/`git_push`/`git_sync` and `CHANGELOG.md:18`.
  3. `crates/backend_core/src/mcp/mod.rs` — session-isolated `switch_project`:
     - Add optional `#[serde(default)] persist: bool` (default `false`) to `tool_switch_project`'s `Args` struct and to `switch_project`'s `input_schema` and description.
     - When `parsed.dry_run` is true (default): return `{"dry_run": true, "would_switch_to": project, "persist": parsed.persist}` without modifying session storage or `projects.toml`.
     - When `parsed.dry_run` is false and `parsed.persist` is false (default): resolve the target project from `self.load_registry()?`, bind `self.storage` to that project's workspace for this `McpServer` session, do NOT write to `projects.toml`, and return `{"active_project_id": active.id, "project": active, "persisted": false}`.
     - When `parsed.dry_run` is false and `parsed.persist` is true: call `self.switch_in_registry(q)?`, bind `self.storage`, and return `{"active_project_id": active.id, "project": active, "persisted": true}`.
  4. `crates/backend_core/tests/workflow_integration.rs`:
     - Update `mcp_git_fetch_dry_run_reports_status_without_a_remote`: assert `server.call_tool("git_fetch", json!({}))` returns `Ok` with `dry_run: true`, and `server.call_tool("git_fetch", json!({"dry_run": false}))` returns `Err` when no remote is configured.

Must still work:
  - `switch_project_dry_run_leaves_registry` in `mcp_protocol.rs` and the MCP session test in `cli_integration.rs` (which calls `switch_project` with `dry_run: false` and switches back within the session).
  - `credential_hygiene.rs` PAT-rejection test on `git_fetch` (`mcp_auth_request` still runs before the `dry_run` early return).

Drops:
  - `git_fetch` with omitted `dry_run` now defaults to `dry_run: true` instead of contacting the remote (callers must pass `dry_run: false` to fetch, aligning with `CHANGELOG.md:18`).
  - `switch_project` with `dry_run: false` no longer mutates machine-wide `projects.toml` unless `persist: true` is passed.
  - `create_item` (`item_toml`, `desc_md`) and `upsert_component_manifest` (`manifest_path`) return workspace-relative paths instead of absolute host paths.

Tests:
  - `mcp_create_item_and_upsert_component_return_relative_paths` in `crates/backend_core/tests/mcp_protocol.rs`: call `create_item` and `upsert_component_manifest` on a temp workspace; assert `item_toml`, `desc_md`, and `manifest_path` are relative paths (`Path::new(p).is_relative()`), do not start with `/`, do not contain the temp directory path, and resolve to the written files when joined with `storage.project_root()`.
  - `mcp_switch_project_is_session_only_by_default_and_persists_when_requested` in `crates/backend_core/tests/mcp_protocol.rs`: register `ProjOne` (active) and `ProjTwo` in an isolated registry; call `switch_project` with `{"id_or_name": "ProjTwo", "dry_run": false}` -> assert `persisted == false`, subsequent `list_items` reflects `ProjTwo`, and `projects.toml` on disk still has `active_project_id = "projone"`; then call `switch_project` with `{"id_or_name": "ProjTwo", "dry_run": false, "persist": true}` -> assert `persisted == true` and `projects.toml` on disk now has `active_project_id = "projtwo"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn mcp_create_item_and_upsert_component_return_relative_paths' crates/backend_core/tests/mcp_protocol.rs && grep -q 'fn mcp_switch_project_is_session_only_by_default_and_persists_when_requested' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 32 Step Contracts

### STEP 50A: Remove CWD `Path::exists()` probe in `mcp_auth_request`/`select_credential_account` and defer `write_component_manifest` in `tool_record_rolling_update` (`BUG-0048`, `BUG-0049`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 50A: Remove process-CWD filesystem probing from credential account validation (`BUG-0048`) and ensure `record_rolling_update` does not mutate `nebulous.component.toml` when `create_item` fails (`BUG-0049`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/credential_hygiene.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/registry.rs:623-656 (validate_credential_account_name)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not weaken `validate_credential_account_name` path rejection rules (`/`, `.`, `~`, `..`, `\`, drive letters, absolute paths).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Valid vault account names that happen to match an entry in the process CWD (e.g., `docs`, `src`, `scripts`) are accepted by MCP and `git_sync` account selection without probing process CWD, and a failed `record_rolling_update` leaves the component manifest unmodified.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`mcp_auth_request`) and `crates/backend_core/src/git_sync/mod.rs` (`select_credential_account`):
     - Remove the `Path::new(raw).exists()` check and the associated `"is a filesystem path"` branch.
     - Rely on `validate_credential_account_name(raw)` (wrapping errors in `ValidationError` mentioning `auth_override`) to reject filesystem paths (`/`, `.`, `~`, `..`, `\`, drive-letter paths, absolute paths, whitespace, control characters) purely by syntax without probing the filesystem or process CWD.
     - Keep `select_credential_account`'s check that the validated account is bound in `bound` (`credential_accounts_in`).
  2. `crates/backend_core/src/mcp/mod.rs` (`tool_record_rolling_update`):
     - When `dependency_name` is not yet in `manifest.dependencies`, do NOT call `storage.write_component_manifest(&manifest)?` before `linked_item_id` update (`write_item_desc`) or `storage.create_item(...)` completes.
     - Perform item creation/update first inside the existing `storage.with_write_lock` closure; only persist the new `ComponentDependency` on the component manifest after `create_item` / `write_item_desc` succeeds, right before `storage.record_component_rolling_update(&comp_id, entry)?`.
     - If `create_item` fails (e.g., invalid `phase_id` or `scope_id`), `nebulous.component.toml` and `.tracker/project.toml` must remain unchanged with no new dependency and no rolling update entry.

Must still work:
  - `mcp_git_tools_refuse_raw_pats_and_unbound_accounts` in `credential_hygiene.rs` (absolute key file path `dir.path().join("id_ed25519")` is still rejected by `validate_credential_account_name` with an error containing `"auth_override"`).
  - Existing `record_rolling_update` MCP tests (new dependency is still persisted on success so `pin_stable_release` captures it).

Drops: none

Tests:
  - `auth_override_matching_cwd_entry_is_accepted` in `crates/backend_core/tests/credential_hygiene.rs`: bind a vault account whose name matches an existing entry in the test process CWD (pick an entry name present in `std::env::current_dir()`, e.g., `"Cargo.toml"` is valid syntax or a subdir like `"src"`/`"crates"` when present, or verify via `McpServer::call_tool("git_fetch", json!({"auth_override": cwd_name}))` and `resolve_git_auth_with_manager` with a bound account matching an existing CWD directory/file name without mutating process CWD) -> both `mcp_auth_request` (`git_fetch` dry_run) and `resolve_git_auth_with_manager` succeed rather than rejecting the account as a filesystem path, while path-like inputs (`/tmp/key`, `./id_ed25519`, `../key`, `~/key`) are still rejected.
  - `record_rolling_update_does_not_mutate_manifest_when_create_item_fails` in `crates/backend_core/tests/mcp_protocol.rs`: upsert a component with no dependencies, call `record_rolling_update` with a new `dependency_name`, `create_tracking_item: true`, and a nonexistent `phase_id` (e.g. `"nonexistent_phase"`) -> call returns `Err`, and reading back the component manifest confirms `dependencies` is still empty and `rolling_updates` is still empty.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn auth_override_matching_cwd_entry_is_accepted' crates/backend_core/tests/credential_hygiene.rs && grep -q 'fn record_rolling_update_does_not_mutate_manifest_when_create_item_fails' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 50B: Bound `arboard` clipboard calls with worker-thread timeout and OSC 52 fallback (`BUG-0022` / `AUD-19`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 50B: Wrap `arboard` clipboard writes in a bounded worker-thread timeout with OSC 52 fallback so stalled X11/Wayland sockets cannot freeze `neb start`, `neb context --copy`, or TUI `s`/`c` (`BUG-0022`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/clipboard.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/commands/mod.rs:1038-1044 (try_copy_to_clipboard caller)
  - crates/nebulous_cli/src/tui/state.rs:1204-1208, 1235-1241 (copy_text callers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `pub fn copy_text(text: &str) -> Result<CopyMethod, String>` or `pub enum CopyMethod` signatures.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: System clipboard calls never block callers indefinitely on a stalled X11/Wayland display; when the backend times out or errors, `copy_text` falls back to OSC 52 on a terminal `stderr` or returns a concise error.

Contract & Behavior:
  1. `crates/nebulous_cli/src/clipboard.rs`:
     - Define a short default clipboard timeout constant (e.g., `DEFAULT_CLIPBOARD_TIMEOUT: Duration = Duration::from_millis(500)`).
     - Add `pub fn copy_text_with_timeout<F, W>(text: &str, timeout: Duration, system_copy: F, osc52_writer: Option<&mut W>) -> Result<CopyMethod, String>` (where `F: FnOnce(String) -> Result<(), String> + Send + 'static` and `W: Write`), or an equivalent testable entrypoint with the name `copy_text_with_timeout`:
       - Spawns a worker thread executing `system_copy(text.to_owned())` and sending its `Result<(), String>` over an `std::sync::mpsc` channel.
       - Waits with `rx.recv_timeout(timeout)`.
       - If the worker returns `Ok(())`, returns `Ok(CopyMethod::System)`.
       - If the worker returns `Err(msg)`, times out (`RecvTimeoutError::Timeout`), or disconnects: attempts OSC 52 fallback when `osc52_writer` is `Some(writer)` (writing `osc52_sequence(text)` and flushing; on write+flush success returns `Ok(CopyMethod::Osc52)`).
       - If OSC 52 fallback is unavailable or fails, returns `Err(...)` containing `"timed out"` on timeout or the backend error message otherwise.
     - Implement `pub fn copy_text(text: &str) -> Result<CopyMethod, String>` in terms of `copy_text_with_timeout` using `DEFAULT_CLIPBOARD_TIMEOUT`, `arboard::Clipboard::new().and_then(|mut cb| cb.set_text(owned))`, and `std::io::stderr()` when `stderr.is_terminal()`.

Must still work:
  - `test_osc52_sequence` in `crates/nebulous_cli/src/clipboard.rs`.
  - Existing CLI and TUI callers of `clipboard::copy_text`.

Drops: none

Tests:
  - `copy_text_with_timeout_bounds_stalled_backend` in `crates/nebulous_cli/src/clipboard.rs`: pass a closure that blocks for 2 seconds with a 50 ms timeout and `osc52_writer: None` -> returns `Err` containing `"timed out"` in under 500 ms.
  - `copy_text_with_timeout_falls_back_to_osc52_on_timeout` in `crates/nebulous_cli/src/clipboard.rs`: pass a stalled closure with a 50 ms timeout and `Some(&mut buf)` -> returns `Ok(CopyMethod::Osc52)` and `buf` equals `osc52_sequence(text)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn copy_text_with_timeout' crates/nebulous_cli/src/clipboard.rs && grep -q 'fn copy_text_with_timeout_bounds_stalled_backend' crates/nebulous_cli/src/clipboard.rs && grep -q 'fn copy_text_with_timeout_falls_back_to_osc52_on_timeout' crates/nebulous_cli/src/clipboard.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 50C: Fix CLI correctness and error-swallowing bugs in `handle_sync`, `handle_start`, `handle_move`, `handle_sync_index`, `handle_init`, and `ComponentCommand::Rollback` (`BUG-0027` / `AUD-24`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 50C: Fix `handle_sync` returned SHA, `handle_start` `--root` CWD & capped-timer warning, `handle_move` single-arg item-ID guard, `handle_sync_index` task counter output, `handle_init` error reporting, and `ComponentCommand::Rollback` explicit `--item` error propagation (`BUG-0027`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/id.rs:15-30 (parse_item_id_number)
  - crates/backend_core/src/models/item.rs:135-160 (is_hash_item_id)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not refactor or split `commands/mod.rs` beyond the 6 targeted handlers.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: CLI commands report accurate post-sync SHAs and task counters, respect `--root` in `handle_start`, reject ambiguous single-arg item IDs in `neb move`, and surface failures instead of silently swallowing them.

Contract & Behavior:
  1. `handle_sync` (`crates/nebulous_cli/src/commands/mod.rs`):
     - In the `item.is_some() || !paths.is_empty()` branch when `!commit_only`, capture `let sync_outcome = storage.git_sync_with_report(message, auth)?;`, set `duplicate_ids = sync_outcome.duplicate_ids;`, and return `sync_outcome.sha.or(Some(outcome.commit_sha))` instead of discarding `sync_outcome.sha`.
  2. `handle_start` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Accept `cwd: Option<&Path>` from the command dispatcher (`resolve_context_cwd(&storage, cli.root.as_deref())`) instead of calling `std::env::current_dir().ok()` directly.
     - Call `warn_if_capped(started.stopped_previous.as_ref())` when starting work stops a previous timer (before returning in non-JSON mode or consistently with `warn_if_capped`).
  3. `handle_move` (`crates/nebulous_cli/src/commands/mod.rs`):
     - In the single-arg `(None, Some(only_arg), None)` branch, check whether `only_arg` is an item ID (case-insensitively matching `parse_item_id_number(&only_arg.to_ascii_uppercase()).is_some()` or `is_hash_item_id(&only_arg.to_ascii_uppercase())`).
     - If it looks like an item ID, return `Err(TrackerError::ValidationError(...))` stating that a target stage is required (e.g., `"Target stage is required after item ID '<only_arg>' (e.g. \`neb move <ID> prod\`)"`) instead of treating the item ID as a destination phase name.
  4. `handle_sync_index` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Include `task={}` in the human-readable output: `counters: bug={}, feature={}, task={}` using `report.counters.task`.
  5. `handle_init` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Do not silently swallow errors from `storage.ingest_project_directory(...)` or `register_project(...)`.
     - Collect any error messages into `warnings: Vec<String>`. In JSON mode include `warnings` (with `#[serde(skip_serializing_if = "Vec::is_empty")]`) on `InitOutputJson`; in text mode print each warning (e.g., to `stderr` with `"Warning: ..."`). Initialization of `.tracker/` itself still succeeds when optional ingest/register warns.
  6. `ComponentCommand::Rollback` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Distinguish an explicit `--item` argument from an inferred `rolling_updates` item ID.
     - When `--item` was explicitly provided, propagate `storage.record_regression(item_id, Some(resolved_reason))?` so an invalid or missing `--item` fails the command instead of silently setting `regression_recorded = false`.
     - When `target_item_id` was inferred (no `--item` flag), keep best-effort behavior.

Must still work:
  - Existing `neb move <stage>` (single-arg stage name/alias like `neb move prod`) and `neb move <ID> <stage>` tests.
  - Existing `neb init --no-ingest --no-register`, `neb start`, `neb sync`, `neb sync-index`, and `neb component rollback` tests in `cli_integration.rs`.

Drops: none

Tests:
  - `cli_move_single_item_id_arg_is_rejected` in `crates/nebulous_cli/tests/cli_integration.rs`: init a tracker with `BUG-0001` active, run `neb --root <root> move BUG-0001` -> exits non-zero with error mentioning target stage; verify `BUG-0001` did not move.
  - `cli_sync_index_prints_task_counter` in `crates/nebulous_cli/tests/cli_integration.rs`: create a task (`TASK-0001`) and run `neb --root <root> sync-index` (text mode) -> stdout contains `task=1`.
  - `cli_rollback_explicit_item_propagates_error` in `crates/nebulous_cli/tests/cli_integration.rs`: init a component with a pinned release, run `neb --root <root> component rollback <id> --no-restore --item BUG-9999` -> exits non-zero with error referencing `BUG-9999`.
  - `cli_start_uses_root_cwd_and_warns_capped_timer` in `crates/nebulous_cli/tests/cli_integration.rs`: configure `metrics.max_session_minutes = 1`, seed an active timer on `BUG-0001` started 5 minutes ago, and run `neb --root <root> start BUG-0002 --no-copy` -> succeeds and stderr contains the capped-session warning for `BUG-0001`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn cli_move_single_item_id_arg_is_rejected' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn cli_sync_index_prints_task_counter' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn cli_rollback_explicit_item_propagates_error' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn cli_start_uses_root_cwd_and_warns_capped_timer' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 50D: Fix CLI hygiene (`NEB_GIT_PAT` zeroize, `--json` stderr timer notes, case-insensitive timer IDs, strict `ComponentCommand::Init --type`, Linux-gated Wayland feature, and `main.rs` JSON escaping) (`BUG-0031` / `AUD-31`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 50D: Fix CLI hygiene across `commands/mod.rs`, `main.rs`, and `crates/nebulous_cli/Cargo.toml` (`BUG-0031` / `AUD-31`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/nebulous_cli/src/main.rs
  - crates/nebulous_cli/Cargo.toml
  - Cargo.lock
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/component.rs (ComponentType::from_str)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter existing JSON output keys or break `quarantined_timer_note_on_next` in text mode.

[PRE_GATE]
grep -q 'fn cli_move_single_item_id_arg_is_rejected' crates/nebulous_cli/tests/cli_integration.rs

[MUTATION_SPEC]
Goal: PAT env buffers are always zeroized, `--json` commands emit no prose warnings to `stderr`, timer ID filters are case-insensitive, invalid `--type` values on `component init` fail loudly, `arboard` enables `wayland-data-control` only on Linux, and `main.rs` error fallback never emits unescaped JSON.

Contract & Behavior:
  1. `read_pat_input` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Wrap `env_pat` in `Zeroizing::new` immediately at function entry so `env_pat` is zeroized on drop even when `pat_stdin == true` (including on error).
     - When `pat_stdin == false`, trim the `Zeroizing<String>` in place (or truncate/drain whitespace in place without leaving an un-zeroized intermediate `String`) and return `None` if empty.
  2. `warn_if_capped` and `note_quarantined_timer` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Pass `json: bool` to both helpers and do NOT print prose `eprintln!` lines when `json == true`.
     - Call `note_quarantined_timer(storage, json)` on `TimerCommand::Start` and `TimerCommand::Stop` as well as `TimerCommand::Status`, `handle_next`, and `handle_start`.
  3. `TimerCommand::Stop` and `TimerCommand::Status` (`crates/nebulous_cli/src/commands/mod.rs`):
     - Compare `active.item_id` / `st.timer.item_id` against `expected_id` case-insensitively (`eq_ignore_ascii_case`), matching how `TimerCommand::Start` and `locate_item` handle IDs.
  4. `ComponentCommand::Init` (`crates/nebulous_cli/src/commands/mod.rs`):
     - When `--type` is explicitly provided and non-empty, parse via `ComponentType::from_str(raw)` and return `Err(TrackerError::ValidationError(...))` if invalid instead of falling back to `raw.to_string()`.
  5. `crates/nebulous_cli/Cargo.toml`:
     - Move `arboard`'s `wayland-data-control` feature under `[target.'cfg(target_os = "linux")'.dependencies]` (`arboard = { version = "3", features = ["wayland-data-control"] }`) and keep plain `arboard = "3"` in `[dependencies]` so non-Linux targets do not pull Linux-only Wayland features.
  6. `crates/nebulous_cli/src/main.rs`:
     - Replace the raw `format!("{{\"error\":\"{err}\"}}")` fallback with a safely JSON-escaped fallback (e.g., `serde_json::to_string(&err.to_string())` or a static valid JSON fallback string if serialization itself fails).

Must still work:
  - `quarantined_timer_note_on_next` in `cli_integration.rs` (text mode still writes the `.timer.toml.bak` note to `stderr`).
  - Existing `read_pat_input`, `neb timer`, and `neb component init` tests.

Drops:
  - `neb component init --type <arbitrary>` no longer accepts unrecognized component types; callers must pass a valid `ComponentType` variant.
  - `--json` commands no longer emit prose `Warning:`/`Note:` lines to `stderr` for capped or quarantined timers (JSON payloads already expose `capped_from`).

Tests:
  - `cli_timer_stop_and_status_accept_lowercase_id` in `crates/nebulous_cli/tests/cli_integration.rs`: start a timer on `BUG-0001`, run `neb --root <root> timer status bug-0001 --json` -> `active == true` and `item_id == "BUG-0001"`, then run `neb --root <root> timer stop bug-0001 --json` -> succeeds and stops the timer.
  - `cli_component_init_rejects_invalid_type` in `crates/nebulous_cli/tests/cli_integration.rs`: run `neb --root <root> component init pkg --type not_a_real_type` -> exits non-zero with validation error and does not write `pkg/nebulous.component.toml`.
  - `cli_json_mode_suppresses_stderr_timer_notes` in `crates/nebulous_cli/tests/cli_integration.rs`: seed a corrupt `.tracker/.timer.toml` and run `neb --root <root> --json next` and `neb --root <root> --json timer status` -> both succeed with valid JSON on `stdout` and empty `stderr`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'target_os = "linux"' crates/nebulous_cli/Cargo.toml && grep -q 'fn cli_timer_stop_and_status_accept_lowercase_id' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn cli_component_init_rejects_invalid_type' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn cli_json_mode_suppresses_stderr_timer_notes' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 50E: Fix TUI `CreateModal` description wrapping, line breaks, and severity highlight display (`BUG-0005`, `BUG-0006`, `BUG-0007`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 50E: Wrap multiline description text in `render_create_modal` (`BUG-0005`), render fixed-position highlighted severity options (`BUG-0006`), and support `Shift+Enter`/`Alt+Enter`/`Ctrl+J` line breaks in `CreateField::Description` (`BUG-0007`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/tui/state.rs
  - crates/nebulous_cli/src/tui/render.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/tui/mod.rs (render_to_buffer, render_to_string helpers)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change plain `Enter` submission behavior when no newline modifier is held.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Users typing long or multi-paragraph descriptions in the TUI `CreateModal` see wrapped multiline text and can insert line breaks without submitting, and selecting severity highlights the chosen option in place without shifting the field text horizontally.

Contract & Behavior:
  1. `crates/nebulous_cli/src/tui/state.rs` (`handle_modal_key` for `ActiveModal::Create`):
     - When `create.focused_field == CreateField::Description`, pressing `Shift+Enter` (`KeyCode::Enter` with `KeyModifiers::SHIFT`), `Alt+Enter` (`KeyCode::Enter` with `KeyModifiers::ALT`), or `Ctrl+J` (`KeyCode::Char('j')` with `KeyModifiers::CONTROL`) appends `'\n'` to `create.description` and does NOT submit the modal.
     - Plain `KeyCode::Enter` (no `SHIFT`/`ALT` modifier) continues to submit the modal via `submit_active_modal()`.
  2. `crates/nebulous_cli/src/tui/render.rs` (`render_create_modal`):
     - `CreateField::Description`:
       - Label indicates newline support (e.g., `" [5] Description (optional Markdown, Shift+Enter newline) "`).
       - Render `create.description` as multiline wrapped text (`Wrap { trim: false }`) inside the Description box instead of routing it through single-line `input_scroll_window`.
       - Preserve explicit `'\n'` line breaks, display the trailing cursor `'█'` when focused, and vertically scroll the paragraph when wrapped lines exceed the visible inner height of the Description box so the cursor/bottom lines remain visible even at `80x24` and with long text.
     - `CreateField::Severity`:
       - Render the four severity choices (`[1] low`, `[2] medium`, `[3] high`, `[4] critical`) at fixed horizontal positions on one line (no variable-width severity prefix before the list and no `input_scroll_window` / trailing `█` shift).
       - Apply a distinct highlight style (e.g., inverted `style_selected()` or `AMBER_BRIGHT` + `BOLD` on contrasting background) to the active `create.severity` option while keeping the other three options in non-highlighted style, so changing severity via `Left`/`Right`/`1`–`4`/`Space` moves only the highlight and never shifts the column positions of any option.
     - Footer hint remains readable at `80x24` and includes the newline or modal controls without overflowing.

Must still work:
  - Existing headless TUI test in `cli_integration.rs` (including Title horizontal scroll window, Tabbing to Description and pressing plain `Enter` to create `BUG-0002`, and compact `80x24` layout assertions).
  - Required-field lock behavior for Title, Scope, and Stage.

Drops: none

Tests:
  - `tui_create_modal_description_wraps_and_supports_newlines` in `crates/nebulous_cli/tests/cli_integration.rs`: open `CreateModal`, fill Title, Tab to Description, type a first line longer than the `80x24` modal inner width (e.g., 90+ chars), send `KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)`, type `"Second paragraph line"`, send `KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)`, type `"Third line"` -> assert modal is still open, `render_to_buffer(&mut app, 80, 24)` shows wrapped/multiline text with `"Second paragraph line"` and `"Third line"` on distinct rows inside the modal, then press plain `Enter` -> item is created and its saved `desc.md` contains the `'\n'` line breaks.
  - `tui_create_modal_severity_highlights_without_shifting` in `crates/nebulous_cli/tests/cli_integration.rs`: open `CreateModal`, Tab to Severity, render at `80x24` for `Low`, `Medium`, `High`, and `Critical` (via `press_char('1')`..`'4'` and `KeyCode::Right`) -> assert the x-column of `"[1] low"`, `"[2] medium"`, `"[3] high"`, and `"[4] critical"` in `render_to_buffer(&mut app, 80, 24)` is identical across all four selections, and the active option's cell style differs from inactive options' cell style.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn tui_create_modal_description_wraps_and_supports_newlines' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn tui_create_modal_severity_highlights_without_shifting' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 50F: Fix TUI performance, dynamic phases, error surfacing, panic-hook restoration, dynamic hash-ID column width, and `CloseModal` Unicode truncation (`BUG-0028` / `AUD-25`, `BUG-0029` / `AUD-26`)

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 50F: Support custom phases dynamically in TUI, eliminate per-keystroke disk reads and scope-cursor full refreshes, surface modal/action errors, restore the panic hook on exit, size the ID column for hash IDs, and use Unicode display width in `CloseModal` (`BUG-0028`, `BUG-0029`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/tui/state.rs
  - crates/nebulous_cli/src/tui/render.rs
  - crates/nebulous_cli/src/tui/mod.rs
  - crates/nebulous_cli/Cargo.toml
  - Cargo.lock
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/project.rs (PhaseRegistryEntry, CANONICAL_PHASES)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change TUI keybindings for canonical 3-stage workspaces (`1`/`2`/`3` still select stages 1–3).

[PRE_GATE]
grep -q 'fn tui_create_modal_description_wraps_and_supports_newlines' crates/nebulous_cli/tests/cli_integration.rs

[MUTATION_SPEC]
Goal: Custom phases are navigable and movable in the TUI, `/` filtering and scope cursor movement run purely in memory without reloading disk/git, errors are surfaced clearly, `run_tui` restores the prior panic hook on exit, 11-char hash IDs never clip in `render_items_pane`, and `CloseModal` truncates unedited summaries by Unicode display width.

Contract & Behavior:
  1. Dynamic phases (`crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/render.rs`):
     - Derive the TUI's ordered stage list `(phase_id, phase_title)` from `self.index.project.phases.registry` (falling back to `CANONICAL_PHASES` only if empty) instead of hardcoding `CANONICAL_PHASES`.
     - Use this dynamic stage list in:
       - `render_stage_and_timer_bar` (numbered `[1]`, `[2]`, ..., up to registered phases; fits cleanly at `80x24`).
       - Numeric stage switching (`'1'`..`'9'` maps to `stages.get(idx)` when in bounds).
       - `CreateModal` Stage `Left`/`Right` cycling.
       - `MoveModal` (`MoveModalState` stores the dynamic `stages` list; `render_move_modal`, `Up`/`Down`, `1`..`9`, and `submit_active_modal` use it).
  2. In-memory performance (`crates/nebulous_cli/src/tui/state.rs`):
     - Cache `recurrence_count` per item in `TuiApp` (e.g., `HashMap<(String, String, String), u32>` populated during `refresh()`) so `rebuild_view()` does zero `read_item_manifest` disk reads during `/` filter keystrokes.
     - In `move_selection_down` / `move_selection_up` for `PaneFocus::Scopes`, call `self.rebuild_view()` instead of `self.refresh()` so moving the Scopes cursor does not reload `TrackerIndex` or run `git2` status.
  3. Error surfacing & panic safety (`crates/nebulous_cli/src/tui/state.rs`, `crates/nebulous_cli/src/tui/mod.rs`):
     - In `submit_active_modal`, propagate or surface errors from `storage.create_phase` and `storage.create_scope` in `status_message` (and keep the modal open or return the error) instead of `let _ = ...`.
     - In `action_start_work`, distinguish `NotFound` / no-open-item from actual backend errors and surface the real error message in `status_message` instead of mapping every error to `"No open or selected item to start."`.
     - In `action_copy_context`, surface `export_agent_context` errors in `status_message` instead of silently ignoring `Err`.
     - In `action_jump_whats_next`, replace `top_rec.item_id.unwrap()` with safe pattern matching (`let Some(target_id) = ... else { ... }`). If an active `filter_query` hides `target_id`, clear `self.filter_query` (and rebuild/refresh) so the jump lands on `target_id`, or report a clear `status_message` if still not found.
     - In `crates/nebulous_cli/src/tui/mod.rs`, restore the previous global panic hook via an RAII guard when `run_tui` exits (normal exit or error) so repeated calls do not stack wrapper hooks. Provide a unit-testable helper/guard in `tui/mod.rs`.
  4. Layout & Unicode width (`crates/nebulous_cli/src/tui/render.rs`, `crates/nebulous_cli/Cargo.toml`):
     - Add `unicode-width = "0.2"` to `crates/nebulous_cli/Cargo.toml`.
     - In `render_items_pane`, compute the `ID` column width dynamically as `max(9, max_displayed_id_width)` (clamped reasonably, e.g. `<= 16`, so 10–11 char hash IDs like `BUG-7F3A2C`, `FEAT-7F3A2C`, `TASK-7F3A2C` render completely without clipping even at `80x24`).
     - In `render_close_modal`, truncate unedited `close.summary` by Unicode display width (`UnicodeWidthChar` / `UnicodeWidthStr`) rather than `.chars().take(max_sum_chars)` so double-width CJK/emoji titles never overflow the modal border at `80x24`.

Must still work:
  - All existing headless TUI tests in `cli_integration.rs` at `80x24` (including canonical 3-stage navigation `1`/`2`/`3`, `m` MoveModal, `d` CloseModal, `/` filter, `r` reload, and scope creation confirmation).

Drops: none

Tests:
  - `tui_dynamic_custom_phase_navigation_and_move` in `crates/nebulous_cli/tests/cli_integration.rs`: create a custom 4th phase (`"04_qa"`, `"QA Review"`) on a standard project, open `TuiApp`, verify stage bar at `80x24` includes `[4] QA Review`, press `'4'` -> `app.active_stage == "04_qa"`; switch back, open `MoveModal` (`'m'`), press `'4'` -> item moves into `"04_qa"`.
  - `tui_hash_id_column_and_close_modal_unicode_width` in `crates/nebulous_cli/tests/cli_integration.rs`: configure `IdScheme::Hash`, create a feature with a long double-width CJK title (e.g., 40+ CJK chars) -> `render_to_buffer(&mut app, 80, 24)` renders the full 11-char `FEAT-XXXXXX` ID without truncation; open `CloseModal` (`'d'`) and render at `80x24` -> every row of the modal stays within the modal border with intact right-hand `│` border characters (no Unicode overflow).
  - `tui_scope_navigation_and_filter_avoid_disk_reload` in `crates/nebulous_cli/tests/cli_integration.rs`: initialize `TuiApp` with two scopes and items, then remove or corrupt an item's `item.toml` on disk without pressing `'r'`, move the Scopes cursor (`Down`) and type a `/` filter query -> `TuiApp` updates items cleanly from memory without crashing or reloading disk state.
  - `tui_jump_whats_next_clears_hiding_filter_and_surfaces_errors` in `crates/nebulous_cli/tests/cli_integration.rs`: set `filter_query` to a non-matching string so the top What's Next item is hidden, press `'w'` -> filter is cleared and the recommended item is selected; also verify panic-hook guard restoration in a unit test in `crates/nebulous_cli/src/tui/mod.rs`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'unicode-width' crates/nebulous_cli/Cargo.toml && grep -q 'fn tui_dynamic_custom_phase_navigation_and_move' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn tui_hash_id_column_and_close_modal_unicode_width' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn tui_scope_navigation_and_filter_avoid_disk_reload' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn tui_jump_whats_next_clears_hiding_filter_and_surfaces_errors' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 33 Step Contracts

### STEP 51A: Fix TUI `PanicHookGuard::drop` unwind abort, stage/timer bar `tight` fallback, `MoveModal` stage hint, and footer `[r] Reload` (`BUG-0050`, `BUG-0052`, `BUG-0053`, `TASK-0114`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 51A: Guard `PanicHookGuard::drop` against double-panicking during stack unwind (`BUG-0050`), fall through to `tight` layout before dropping the timer in `render_stage_and_timer_bar` (`BUG-0052`), render dynamic stage key hints in `render_move_modal` (`BUG-0053`), and include `[r] Reload` in the default TUI footer legend (`TASK-0114`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/tui/mod.rs
  - crates/nebulous_cli/src/tui/render.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/tui/state.rs (TuiApp::stages, MoveModalState)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change TUI keybindings, color palette, or state mutation logic.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: A panic inside `run_tui` unwinds cleanly without aborting the process, the TUI stage/timer bar keeps the timer visible at 80 columns when `tight` fits both, `MoveModal` only advertises stage keys that exist, and the default footer legend lists `[r] Reload`.

Contract & Behavior:
  1. `crates/nebulous_cli/src/tui/mod.rs` (`PanicHookGuard::drop`, `BUG-0050`):
     - Only call `std::panic::set_hook(prev_hook)` when `!std::thread::panicking()`. When `Drop` runs during stack unwinding (`std::thread::panicking() == true`), skip `set_hook` so Rust does not double-panic and abort the process.
     - Keep normal/error-exit hook restoration intact so repeated `run_tui` calls do not stack wrapper hooks.
  2. `crates/nebulous_cli/src/tui/render.rs` (`render_stage_and_timer_bar`, `BUG-0052`):
     - When `full_spans` exceeds `max_width`:
       - If `compact + " ║ " + timer_span` fits `<= max_width`, render `compact` with the timer.
       - Else if `tight + " ║ " + timer_span` fits `<= max_width`, render `tight` with the timer.
       - Else if `compact` alone fits `<= max_width`, render `compact` alone.
       - Else render `tight` alone.
  3. `crates/nebulous_cli/src/tui/render.rs` (`render_move_modal`, `BUG-0053`):
     - Build the shortcut hint dynamically from `mv.stages.len()`:
       - `0` -> `"Press [Enter] to Move │ [Esc] Cancel"`
       - `1` -> `"Press [1] or [Enter] to Move │ [Esc] Cancel"`
       - `2` -> `"Press [1/2] or [Enter] to Move │ [Esc] Cancel"`
       - `3` -> `"Press [1/2/3] or [Enter] to Move │ [Esc] Cancel"`
       - `>= 4` -> `"Press [1-N] or [Enter] to Move │ [Esc] Cancel"` where `N = mv.stages.len().min(9)`
  4. `crates/nebulous_cli/src/tui/render.rs` (`render_footer_bar`, `TASK-0114` TUI slice):
     - Add `[r]` (`style_bright()`) + `" Reload "` (`style_base()`) to the default (no `status_message`) footer legend.

Must still work:
  - Existing `panic_hook_guard_restores_previous_hook_without_stacking` unit test in `tui/mod.rs`.
  - All existing headless TUI tests in `cli_integration.rs` at `80x24` and `64x20`.

Drops: none

Tests:
  - `panic_hook_guard_does_not_abort_when_dropped_during_unwind` in `crates/nebulous_cli/src/tui/mod.rs`: install `PanicHookGuard` inside `std::panic::catch_unwind` and panic while `_guard` is live so `Drop` runs with `std::thread::panicking() == true` -> `catch_unwind` returns `Err(_)` without aborting and the `on_panic` callback ran once; restore original hook afterward.
  - `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint` in `crates/nebulous_cli/tests/cli_integration.rs`:
    - With an active timer (e.g. `120m` on a sequential or hash item ID), render at `80x24` -> stage/timer bar renders both stage indicators and `⏱`.
    - Render with `status_message = None` at `120x24` -> footer line contains `[r]` and `Reload`.
    - On a 2-stage project (only 2 registered phases), open `MoveModal` (`'m'`) and render at `80x24` -> modal hint contains `[1/2]` and does not contain `[1/2/3]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn panic_hook_guard_does_not_abort_when_dropped_during_unwind' crates/nebulous_cli/src/tui/mod.rs && grep -q 'fn tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 51B: Validate explicit `--item` / `item_id` before mutating manifest in CLI and MCP component rollback (`BUG-0051`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 51B: Validate an explicitly supplied `--item` / `item_id` before mutating `nebulous.component.toml` in CLI `ComponentCommand::Rollback` and MCP `tool_rollback_to_pinned_release`, and propagate explicit `item_id` regression errors in MCP (`BUG-0051`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/backend_core/src/mcp/mod.rs
  - crates/nebulous_cli/tests/cli_integration.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/mod.rs:110-130, 1140-1165 (find_item, load_item_detail_by_id)
  - crates/backend_core/src/workflow/lifecycle.rs:446-500 (record_regression)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change CLI flags, MCP input schemas, or `dry_run` defaults.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Failing `neb component rollback --item <missing>` or MCP `rollback_to_pinned_release` with an explicit missing/unreadable `item_id` returns an error without mutating `nebulous.component.toml` on disk.

Contract & Behavior:
  1. `crates/nebulous_cli/src/commands/mod.rs` (`ComponentCommand::Rollback`):
     - When `explicit_item_provided` is true, validate the target item exists and is readable (e.g. `storage.load_item_detail_by_id(item_id)?`) **before** calling `storage.rollback_component_to_pinned(&initial.id)`.
     - Hold `storage.with_write_lock(...)` across the validation, `rollback_component_to_pinned` (when `!no_restore`), and `record_regression` so a missing/invalid explicit `--item` fails before any manifest write occurs.
     - Preserve best-effort `if let Ok(...)` behavior when `--item` is omitted (auto-inferred from `rolling_updates`).
  2. `crates/backend_core/src/mcp/mod.rs` (`McpServer::tool_rollback_to_pinned_release`):
     - Track whether `parsed.item_id` was explicitly supplied via `non_empty(parsed.item_id.as_deref())`.
     - When `parsed.item_id` is explicitly supplied, validate the item exists and is readable (`storage.load_item_detail_by_id(item_id)?`) **before** calling `storage.rollback_component_to_pinned`, and propagate any `storage.record_regression(item_id, Some(regression_reason))?` error instead of swallowing it with `if let Ok(...)`.
     - Preserve best-effort `if let Ok(...)` behavior when `parsed.item_id` is omitted (auto-inferred).
     - Keep `dry_run: true` completely read-only.

Must still work:
  - `neb component rollback <id>` with a valid `--item`, with `--no-restore`, and without `--item`.
  - MCP `rollback_to_pinned_release` with `dry_run: true` (default) and `dry_run: false` for valid/omitted `item_id`.

Drops: none

Tests:
  - `cli_rollback_explicit_missing_item_leaves_manifest_unmodified` in `crates/nebulous_cli/tests/cli_integration.rs`: init and pin a component, modify a field in `nebulous.component.toml` (e.g. build flags/version) so restore would visibly alter it, run `neb component rollback pkg --item BUG-9999` **without** `--no-restore` -> exits non-zero referencing `BUG-9999` and `nebulous.component.toml` bytes on disk are identical to before the command.
  - `mcp_rollback_explicit_missing_item_returns_error_without_mutating_manifest` in `crates/backend_core/tests/mcp_protocol.rs`: init and pin a component, modify `nebulous.component.toml`, invoke MCP `rollback_to_pinned_release` with `dry_run: false`, `restore_manifest: true`, `item_id: "BUG-9999"` -> returns `isError: true` referencing `BUG-9999` and `nebulous.component.toml` bytes on disk are unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn cli_rollback_explicit_missing_item_leaves_manifest_unmodified' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'fn mcp_rollback_explicit_missing_item_returns_error_without_mutating_manifest' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 51C: Harden CI/release workflows and `deny.toml` (`TASK-0112` part 1 / `AUD-16`)

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 51C: SHA-pin all GitHub Actions in `ci.yml` and `release.yml`, add top-level `permissions: contents: read` and `--locked` to `ci.yml`, enforce `cargo deny check advisories bans licenses sources`, and restrict release tarball docs to `docs/USAGE.md` and `docs/ARCHITECTURE.md` (`TASK-0112` / `AUD-16`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - deny.toml
READ_ONLY_REFS:
  - scripts/release-check.sh
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not remove platforms from the CI matrix or weaken `deny.toml` checks.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: CI and release workflows pin every action to an immutable 40-character commit SHA, enforce locked builds and full `cargo deny` checks (`advisories bans licenses sources`), declare minimal token permissions, and exclude internal reports from release archives.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - Add top-level `permissions:` with `contents: read`.
     - Replace floating action tags with these verified 40-character commit SHAs (retaining the version tag as a trailing comment):
       - `actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4`
       - `dtolnay/rust-toolchain@39008827e6b4319a349e9a42dfc90579dd25f1ca # stable`
       - `Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2`
       - `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa # v2`
     - Set `cargo-deny-action` `command:` to `check advisories bans licenses sources`.
     - Add `--locked` to `cargo clippy`, `cargo test`, and `cargo run` commands.
  2. `.github/workflows/release.yml`:
     - Replace floating action tags with these verified 40-character commit SHAs (retaining the version tag as a trailing comment):
       - `actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4`
       - `dtolnay/rust-toolchain@39008827e6b4319a349e9a42dfc90579dd25f1ca # stable`
       - `Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2`
       - `EmbarkStudios/cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa # v2`
       - `actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4`
       - `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4`
       - `softprops/action-gh-release@3bb12739c298aeb8a4eeaf626c5b8d85266b0e65 # v2`
     - Set `cargo-deny-action` `command:` to `check advisories bans licenses sources`.
     - Add `--locked` to `cargo clippy` and `cargo test` in `Run verification suite`.
     - Replace `cp -r docs "${STAGING_DIR}/"` with `mkdir -p "${STAGING_DIR}/docs"` and `cp docs/USAGE.md docs/ARCHITECTURE.md "${STAGING_DIR}/docs/"`.
  3. `deny.toml`:
     - Update the line-1 comment to reference `cargo deny check advisories bans licenses sources`. Keep the existing `[licenses]` allowlist intact.

Must still work:
  - `cargo deny --offline --target x86_64-unknown-linux-gnu check bans licenses sources` passes locally.
  - 3-OS CI matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`, `fail-fast: false`) and release publish permissions (`contents: write` on `publish` job only) remain intact.

Drops: none

Tests:
  - Verified by `POST_GATE`: `cargo deny --offline --target x86_64-unknown-linux-gnu check bans licenses sources` exits 0, anchored greps confirm `contents: read`, `check advisories bans licenses sources`, `--locked`, explicit `docs/USAGE.md docs/ARCHITECTURE.md` copy, and zero floating `@v*`/`@stable` `uses:` lines in both workflow files.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny --offline --target x86_64-unknown-linux-gnu check bans licenses sources && grep -q 'contents: read' .github/workflows/ci.yml && grep -q -- '--locked' .github/workflows/ci.yml && grep -q 'check advisories bans licenses sources' .github/workflows/ci.yml && grep -q 'check advisories bans licenses sources' .github/workflows/release.yml && grep -q 'docs/USAGE.md docs/ARCHITECTURE.md' .github/workflows/release.yml && ! grep -Eq 'uses:[[:space:]]*[^@]+@(v[0-9]|stable)' .github/workflows/ci.yml .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 51D: Harden `scripts/bump-version.sh` and `scripts/install.sh` (`TASK-0112` part 2 / `AUD-16`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 51D: Validate candidate release files in a temp directory before mutating `Cargo.toml`/`Cargo.lock`/`CHANGELOG.md` in `scripts/bump-version.sh`, and fix `--prefix /` and `NEBULOUS_BIN_DIR` build-skip handling in `scripts/install.sh` (`TASK-0112` / `AUD-16`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - scripts/bump-version.sh
  - scripts/install.sh
READ_ONLY_REFS:
  - scripts/release-check.sh
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `Cargo.toml`, `Cargo.lock`, or `CHANGELOG.md`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `bump-version.sh` never leaves `Cargo.toml`, `Cargo.lock`, or `CHANGELOG.md` mutated when `release-check.sh` fails, and `install.sh` handles `--prefix /` (`PREFIX="/"`, `BINDIR="/bin"`) and `NEBULOUS_BIN_DIR` (skipping redundant `cargo build`) cleanly.

Contract & Behavior:
  1. `scripts/bump-version.sh`:
     - Before writing to `Cargo.toml` or `CHANGELOG.md` or running `cargo update --workspace`, render the candidate `Cargo.toml` and `CHANGELOG.md` into a temporary staging directory (cleaned up via `trap ... EXIT`) and run `bash scripts/release-check.sh --root "$STAGE_DIR" "v${NEW}" > /dev/null`.
     - If that pre-check fails, print a clear error to stderr and exit non-zero without touching any repository files.
     - Keep `--dry-run` read-only and preserve the post-mutation `scripts/release-check.sh "v${NEW}"` check and printed next-steps output.
  2. `scripts/install.sh`:
     - In `abs_path`, preserve `"/"` when `target` is `"/"` (or multiple slashes like `"///"`) on both GNU and BSD/macOS fallback branches (never strip `"/"` to `""`).
     - Compute `BINDIR`: when `PREFIX` is `"/"`, set `BINDIR="/bin"`; otherwise set `BINDIR="${PREFIX}/bin"` (so `--prefix /` never produces `"//bin"` or breaks the `:${PATH}:` check).
     - When `NEBULOUS_BIN_DIR` is non-empty, set `SKIP_BUILD=1` alongside `BIN_SOURCE_DIR="$(abs_path "${NEBULOUS_BIN_DIR}")"` so `install.sh` does not run `cargo build` only to ignore `target/release/neb`.

Must still work:
  - `scripts/bump-version.sh --dry-run` previews without mutating files.
  - `scripts/install.sh --user`, `--system`, `--prefix <dir>`, `--skip-build`, `--uninstall`, archive mode, and sudo build refusal when running as `sudo` with `SKIP_BUILD=0`.

Drops: none

Tests:
  - Verified by `POST_GATE`: `bash -n scripts/bump-version.sh scripts/install.sh` exits 0 and anchored greps verify `release-check.sh --root` pre-check in `bump-version.sh` and `BINDIR="/bin"` + `SKIP_BUILD=1` handling in `install.sh`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/bump-version.sh scripts/install.sh && grep -q 'release-check.sh --root' scripts/bump-version.sh && grep -q 'BINDIR="/bin"' scripts/install.sh

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 51E: Reconcile `args.rs` `List --type` help, `README.md`, and `CHANGELOG.md` (`TASK-0114` part 1 / `AUD-29`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 51E: Update `args.rs` `List --type` help to include `task`/`chore`, reconcile `README.md` (`TASK-XXXX`, `id_scheme`, TUI viewed-stage `1/2/3`, `t`, and `r` keys), and populate `CHANGELOG.md` `## [Unreleased]` (`TASK-0114` / `AUD-29`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/args.rs
  - README.md
  - CHANGELOG.md
READ_ONLY_REFS:
  - crates/nebulous_cli/src/tui/state.rs:480-520 (TUI stage switching and hotkeys)
  - crates/backend_core/src/mcp/mod.rs (git_fetch dry_run default, switch_project session scope)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change CLI argument parsing behavior or introduce non-neutral distro names (`scripts/check-neutral.sh` must pass).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `neb list --help`, `README.md`, and `CHANGELOG.md` accurately reflect the current codebase (`TASK-XXXX`, hash IDs, TUI viewed-stage switching + `t`/`r` keys, and post-0.1.0 changes under `[Unreleased]`).

Contract & Behavior:
  1. `crates/nebulous_cli/src/args.rs`:
     - Update the doc comment on `Command::List { item_type }` (`--type` / `--kind`) to list ``(`bug`, `feat` / `feature`, `task` / `chore`)``.
  2. `README.md`:
     - Under **4-Tier `.tracker/` TOML + Markdown Hierarchy**:
       - Tier 1 (`project.toml`): mention `TASK-XXXX` alongside `BUG-XXXX` / `FEAT-XXXX` and opt-in hash IDs (`id_scheme = "hash"`).
       - Tier 3 (`scope.toml`): mention `tasks` alongside `bugs`, `features`.
     - Under **TUI Hotkeys**:
       - Fix `1` / `2` / `3` (and `1`–`9` for custom stages) to state that it changes the **viewed stage** only (`neb stage` changes the active stage).
       - Add `t` (`New Task` modal) alongside `b` / `f`.
       - Add `r` (`Reload .tracker/ index and items`) alongside `c`, `i`, `n`, `/`, `q` / `Esc`.
  3. `CHANGELOG.md`:
     - Populate `## [Unreleased]` with concise, accurate entries covering notable post-`0.1.0` changes (e.g. `git_fetch` `dry_run` default aligned to `true`, session-scoped `switch_project` default, `git_commit_documented` `allow_empty_ok`, TUI multiline description wrapping/line breaks and dynamic custom phases, bounded `arboard` clipboard timeout with OSC 52 fallback, security hardening for vault/symlink/PAT pinning/agent context sanitization, and CI action SHA pinning).
     - Keep `## [0.1.0] - 2026-11-18` intact.

Must still work:
  - `scripts/check-neutral.sh` exits 0.
  - `scripts/bump-version.sh --dry-run 0.2.0` exits 0 (verifying `CHANGELOG.md` has a valid non-empty `## [Unreleased]` section).
  - All CLI/workspace tests pass.

Drops: none

Tests:
  - Verified by `POST_GATE`: full Rust base gate, `scripts/check-neutral.sh`, `scripts/bump-version.sh --dry-run 0.2.0`, and anchored greps confirming `task`/`chore` in `args.rs`, `TASK-XXXX`, `id_scheme`, and `viewed stage` in `README.md`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && bash scripts/bump-version.sh --dry-run 0.2.0 > /dev/null && grep -Eq 'task.*chore' crates/nebulous_cli/src/args.rs && grep -q 'TASK-XXXX' README.md && grep -q 'id_scheme' README.md && grep -qi 'viewed stage' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 51F: Reconcile `docs/USAGE.md` and `docs/ARCHITECTURE.md` (`TASK-0114` part 2 / `AUD-29`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 51F: Document missing core CLI commands, `neb task` scope inference, and `New Task` modal in `docs/USAGE.md`, and add `planning`, `storage::compat`, `clipboard`, `TASK-0001`, `id_scheme`, `.lock`, `.gitignore`, and `.timer.toml.bak` to `docs/ARCHITECTURE.md` (`TASK-0114` / `AUD-29`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - docs/USAGE.md
  - docs/ARCHITECTURE.md
READ_ONLY_REFS:
  - crates/nebulous_cli/src/args.rs (CLI subcommands and flags)
  - crates/backend_core/src/lib.rs (backend_core module list)
  - crates/backend_core/src/storage/mod.rs (.tracker/ files: .lock, .gitignore, .timer.toml.bak)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not introduce non-neutral distro names (`scripts/check-neutral.sh` must pass).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `docs/USAGE.md` and `docs/ARCHITECTURE.md` match the verified CLI subcommands, TUI modals, crate modules, and `.tracker/` file layout.

Contract & Behavior:
  1. `docs/USAGE.md`:
     - Update Section 2 scope-inference wording to include `neb task` alongside `neb bug` and `neb feat`.
     - Add accurate CLI usage reference covering the previously undocumented core commands matching `args.rs`: `neb list` (with `--scope`, `--phase`, `--status`, `--type bug|feat|task`, `--stagnant`, `--recurring`), `neb status`, `neb reopen`, `neb timer` (`start`, `stop`, `status`), `neb log`, `neb metrics`, `neb phase` (`list`, `create`, `set-active`), `neb scope` (`list`, `create`), and `neb sync-index`.
     - Fix heading spacing typo `### 5.Git Operations` -> `### 5. Git Operations`.
     - In Part 2 item 4 (`Modal Field Accessibility`), include `New Task` (`t`) alongside `New Bug` (`b`) and `New Feature` (`f`), and note multiline Description (`Shift+Enter`/`Alt+Enter`/`Ctrl+J`) and dynamic stages (`1`–`9`).
  2. `docs/ARCHITECTURE.md`:
     - Add `planning` (`planning/`) to the Mermaid diagram and `crates/backend_core` responsibilities (roadmap parser and idempotent `source_ref` plan importer).
     - Add `storage::compat` (per-tier schema versioning, unknown-key preservation, too-new item skipping) under `storage`, and update `storage::id` to mention `TASK-0001` and opt-in `id_scheme = "hash"` (`BUG-7F3A2C`, `FEAT-4B19E0`, `TASK-9C04D2`).
     - Add `clipboard` (`clipboard.rs`: bounded `arboard` timeout + OSC 52 fallback) under `crates/nebulous_cli`.
     - Update Section 2 (`.tracker/` directory tree) to include `.tracker/.lock`, `.tracker/.gitignore`, `.tracker/.timer.toml.bak`, and `TASK-0001/` alongside `BUG-0001/` and `FEAT-0001/`.

Must still work:
  - `scripts/check-neutral.sh` exits 0.
  - Mermaid `flowchart TD` syntax in `docs/ARCHITECTURE.md` remains valid.

Drops: none

Tests:
  - Verified by `POST_GATE`: full Rust base gate, `scripts/check-neutral.sh`, and anchored greps confirming all newly documented commands/modules/files appear in `docs/USAGE.md` and `docs/ARCHITECTURE.md`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && grep -q 'neb sync-index' docs/USAGE.md && grep -q 'neb timer' docs/USAGE.md && grep -q 'neb metrics' docs/USAGE.md && grep -q 'neb reopen' docs/USAGE.md && grep -q 'New Task' docs/USAGE.md && grep -q 'planning' docs/ARCHITECTURE.md && grep -q 'compat' docs/ARCHITECTURE.md && grep -q 'clipboard' docs/ARCHITECTURE.md && grep -q '.timer.toml.bak' docs/ARCHITECTURE.md && grep -q 'TASK-0001' docs/ARCHITECTURE.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 34 Step Contracts

### STEP 52A: Fix TUI default footer width regression (`BUG-0055`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52A: Make `render_footer_bar` width-aware so the default footer fits within `120` columns without clipping `[q] Quit` (and retains `[q] Quit` unclipped down to `64` columns).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/tui/render.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/tui/render.rs:570-618 (render_footer_bar)
  - crates/nebulous_cli/tests/cli_integration.rs:2538-2558 (test_tui_t_key_opens_task_capture_and_creates_task)
  - crates/nebulous_cli/tests/cli_integration.rs:3790-3860 (tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter keybindings, modal behavior, or the `status_message.is_some()` branch semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The default TUI footer (`status_message == None`) never clips `[q] Quit` or renders partially truncated labels at standard (`120`-col) or narrow (`64`-col) terminal widths, while keeping the full legend on wide terminals (`>= 131` cols).

Contract & Behavior:
  1. `crates/nebulous_cli/src/tui/render.rs` (`render_footer_bar`):
     - When `app.status_message.is_none()`, format the default shortcut legend according to `area.width as usize`:
       - For `area.width >= 131`: render the full 13-entry legend (`[1/2/3] Stage`, `[b] Bug`, `[f] Feat`, `[t] Task`, `[s] Start`, `[d] Done`, `[m] Move`, `[c] Context`, `[i] Ingest`, `[n] Next`, `[r] Reload`, `[/] Filter`, `[q] Quit`).
       - For `118..=130` (including `120`): render a compact single-line legend whose total display width is `<= area.width` (specifically `<= 118` cols) and includes `[t] Task`, `[r] Reload`, `[/] Filter`, and `[q] Quit` unclipped (e.g., compacting `[1/2/3] Stage` -> `[1/2/3]`, `[c] Context` -> `[c] Ctx`, `[i] Ingest` -> `[i] Ing`).
       - For narrower widths (`< 118`, including the minimum supported `64`-col viewport): pack whole shortcut entries from left to right while reserving room for a trailing `[q] Quit` so the rendered line fits within `area.width`, `[q] Quit` is always visible for `area.width >= 64`, and no entry is truncated mid-word.
     - Preserve the `app.status_message.is_some()` branch (including `[REQUIRED FIELD LOCK]` alert styling).
  2. `crates/nebulous_cli/tests/cli_integration.rs`:
     - Update `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint` so the `120x24` `footer_line` assertion checks `[r]`, `Reload`, `[/]`, `Filter`, `[q]`, and `Quit`.
     - Add a dedicated regression test `tui_default_footer_fits_120_and_64_cols_without_clipping_quit`.

Must still work:
  - `test_tui_t_key_opens_task_capture_and_creates_task` (asserts `[t] Task` at `120x36`).
  - `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint` (`80x24` tight stage/timer bar and 2-stage `MoveModal`).
  - Wide terminal (`>= 131` cols) displays all 13 full shortcut labels including `[c] Context`, `[i] Ingest`, `[r] Reload`, `[/] Filter`, and `[q] Quit`.

Drops: none

Tests:
  - `tui_default_footer_fits_120_and_64_cols_without_clipping_quit`: initialize a standard `TrackerStorage` + `TuiApp` with `status_message = None` and call `render_to_string(&mut app, w, 24)` at `w = 135`, `120`, and `64` -> at `135`, the last line contains `[1/2/3] Stage`, `[c] Context`, `[r] Reload`, `[/] Filter`, and `[q] Quit`; at `120`, the last line contains `[t] Task`, `[r] Reload`, `[/] Filter`, and `[q] Quit` with `line.trim_end().ends_with("[q] Quit")`; at `64`, the last line contains `[q] Quit` and ends with `[q] Quit` without mid-word truncation.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn tui_default_footer_fits_120_and_64_cols_without_clipping_quit' crates/nebulous_cli/tests/cli_integration.rs && grep -q 'Quit' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 52B: Validate explicit `item_id` in MCP `rollback_to_pinned_release` `dry_run: true` (`BUG-0056`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52B: Validate explicitly provided `item_id` in MCP `tool_rollback_to_pinned_release` when `dry_run: true` so preview and execution agree on missing items.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:2190-2285 (tool_rollback_to_pinned_release)
  - crates/backend_core/tests/mcp_protocol.rs:1060-1120 (rollback_to_pinned_release tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not acquire a write lock or mutate disk in the `dry_run: true` branch.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Calling MCP `rollback_to_pinned_release` with `dry_run: true` (or omitted `dry_run`) and a nonexistent explicit `item_id` fails with `isError: true` instead of returning a false `Ok` preview.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`tool_rollback_to_pinned_release`):
     - In the `if parsed.dry_run` branch, check `let explicit_item_id = non_empty(parsed.item_id.as_deref()).map(str::to_string);`.
     - If `Some(ref item_id) = explicit_item_id`, call `storage.load_item_detail_by_id(item_id)?;` before building the preview JSON.
     - If `explicit_item_id` is `None`, preserve the existing read-only fallback chain (`rolling_updates` -> active timer -> `select_best_active_item`), returning `"would_record_regression_on": null` when none exists.
     - Keep `dry_run: true` strictly read-only (no write lock, no manifest or tracker writes).
  2. `crates/backend_core/tests/mcp_protocol.rs`:
     - Add regression test `rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id`.

Must still work:
  - `rollback_to_pinned_release` with `dry_run: true` and omitted `item_id` succeeds even when no tracking item exists (`would_record_regression_on: null`).
  - `rollback_to_pinned_release` with `dry_run: true` and an existing `item_id` returns `Ok` with `would_record_regression_on` set to that ID without mutating `nebulous.component.toml`.
  - `rollback_to_pinned_release` with `dry_run: false` retains its existing pre-validation and rollback behavior.

Drops: none

Tests:
  - `rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id`: set up a pinned component and an existing item via `McpServer`, call `rollback_to_pinned_release` with default `dry_run` (omitted) and `"item_id": "BUG-9999"` and again with `"dry_run": true, "item_id": "BUG-9999"` -> both return `isError: true` and leave `nebulous.component.toml` unchanged; calling with `"dry_run": true` and the valid existing item ID returns `isError != true` with `structuredContent.dry_run == true` and `would_record_regression_on == <valid_id>`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 52C: Neutralize `backend_core` source strings and `default_rolling_dep_kind` (`TASK-0109` part 1 / `AUD-11`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52C: Scrub leftover OS/ISO/GUI tokens from `backend_core` source files and align `default_rolling_dep_kind` to `"cargo"` while keeping all Suite-3 MCP tools non-breaking.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/src/models/component.rs
  - crates/backend_core/src/watcher/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:701-815 (Suite 2/3 tool definitions)
  - crates/backend_core/src/mcp/mod.rs:2995-3010 (default_rolling_dep_kind)
  - crates/backend_core/src/models/component.rs:410-423,623-626 (ComponentDependency, default_dependency_kind)
  - crates/backend_core/src/watcher/mod.rs:30-40 (doc comment)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not remove or rename any MCP tool, JSON schema property, or `ComponentType` enum variant.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `crates/backend_core/src/` contains zero `orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, or `build_iso` tokens, and `record_rolling_update` defaults omitted `kind` to `"cargo"` consistent with `ComponentDependency`.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs`:
     - Update `upsert_component_manifest` schema descriptions: replace `orbit_image` example with `app_bundle`, and `'iso'` example with `'packaging'`.
     - Update `record_rolling_update` tool and schema descriptions: replace rolling-distro/custom-kernel/APT/ISO wording (`linux-image-rt`, `apt_sid`, `kernel_custom`, `APT source URL`, `scripts/build_iso.sh`) with neutral package/dependency examples (`openssl or serde`, `cargo, npm, pip, git`, `registry URL`, `scripts/build.sh`).
     - Change `default_rolling_dep_kind()` from `"apt_sid".to_string()` to `"cargo".to_string()` (matching `models/component.rs::default_dependency_kind`).
     - Keep all 4 Suite-3 tool names (`record_rolling_update`, `record_verification_run`, `pin_stable_release`, `rollback_to_pinned_release`) and all property names/types/required arrays unchanged.
  2. `crates/backend_core/src/models/component.rs`:
     - Update `ComponentDependency` doc comment to use neutral examples `(e.g., cargo, npm, pip, git)` instead of `apt_sid, kernel_custom`.
  3. `crates/backend_core/src/watcher/mod.rs`:
     - Update doc comment to reference the TUI live-reload loop instead of `libcosmic` GUI subscription loop.
  4. `crates/backend_core/tests/mcp_protocol.rs`:
     - Add test `record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral` (without embedding forbidden tokens in test source) verifying omitted `kind` persists `"cargo"` in `nebulous.component.toml` and `tools/list` still exposes all 4 Suite-3 tools with neutral examples (`"app_bundle"`, `"scripts/build.sh"`).

Must still work:
  - All 4 Suite-3 MCP tools remain registered with identical names, input property keys, and runtime behavior.
  - Explicit `kind` values passed to `record_rolling_update` are preserved verbatim.

Drops: none

Tests:
  - `record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral`: initialize a project + component, call `tools/list` and verify all 4 Suite-3 tools are present with `"app_bundle"` and `"scripts/build.sh"` in schema descriptions; call `record_rolling_update` without `kind` and verify the resulting `rolling_updates[0].kind` in `nebulous.component.toml` equals `"cargo"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral' crates/backend_core/tests/mcp_protocol.rs && ! grep -rqE 'orbit_image|apt_sid|kernel_custom|libcosmic|build_iso' crates/backend_core/src/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 52D: Decouple `TrackerError::UnsupportedSchema` from `neb` and neutralize `backend_core` integration tests (`TASK-0109` part 2 / `AUD-11`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52D: Decouple `TrackerError::UnsupportedSchema` display text from the `neb` CLI binary name and replace leftover `libcosmic`/`apt_sid`/`kernel_custom` fixture strings in `backend_core` integration tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/error.rs
  - crates/backend_core/tests/storage_integration.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/error.rs:85-98 (UnsupportedSchema)
  - crates/backend_core/tests/storage_integration.rs:150-165,1235-1315,1495-1525,1790-1830 (fixture strings)
  - crates/backend_core/tests/workflow_integration.rs:845-860 (fixture strings)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter `TrackerError::UnsupportedSchema` variant fields or test assertions' coverage semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `TrackerError::UnsupportedSchema` uses library-neutral Nebulous wording instead of hardcoding the `neb` CLI binary name, and `crates/backend_core/tests/` contains zero `orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, or `build_iso` tokens.

Contract & Behavior:
  1. `crates/backend_core/src/error.rs`:
     - Change `TrackerError::UnsupportedSchema`'s `#[error(...)]` format string from `"{path} has schema_version {found}; this neb supports up to {supported}. Upgrade neb."` to `"{path} has schema_version {found}; this Nebulous build supports up to {supported}. Upgrade Nebulous."`.
     - Add an inline unit test `unsupported_schema_display_mentions_nebulous_not_cli_binary` verifying the formatted message includes the path, found version, supported version, and `"Nebulous"` without naming `"neb"`.
  2. `crates/backend_core/tests/storage_integration.rs`:
     - Replace `"Native libcosmic desktop GUI (`nebulous`)"` with a neutral description (e.g. `"Terminal dashboard UI (`nebulous_cli`)"`).
     - Replace all `"kernel_custom"` and `"apt_sid"` dependency/channel fixture values (lines ~1242, 1249, 1305, 1500, 1516, 1798, 1820) with neutral values (`"cargo"`, `"git"`, or `"package"`), updating matching assertions in the same tests.
  3. `crates/backend_core/tests/workflow_integration.rs`:
     - Replace `"libcosmic"` in the test tech-stack fixture (~line 851) with `"ratatui"`.

Must still work:
  - All existing `storage_integration` and `workflow_integration` tests continue to test the exact same serialization, alias (`channel` -> `kind`), pinning, rollback, and schema-version behaviors.

Drops: none

Tests:
  - `unsupported_schema_display_mentions_nebulous_not_cli_binary`: construct `TrackerError::UnsupportedSchema { path: PathBuf::from(".tracker/project.toml"), found: 9, supported: 1 }` and format with `to_string()` -> output contains `.tracker/project.toml`, `schema_version 9`, `up to 1`, and `Upgrade Nebulous.`, and does not contain `this neb`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn unsupported_schema_display_mentions_nebulous_not_cli_binary' crates/backend_core/src/error.rs && ! grep -rqE 'orbit_image|apt_sid|kernel_custom|libcosmic|build_iso' crates/backend_core/tests/ crates/backend_core/src/error.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 52E: Neutralize CLI `args.rs` help examples and `cli_integration.rs` fixtures (`TASK-0109` part 3 / `AUD-11`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52E: Replace leftover `build_iso.sh`, `libcosmic`, and `kernel_custom` tokens in `crates/nebulous_cli/src/args.rs` and `crates/nebulous_cli/tests/cli_integration.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/args.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/args.rs:593-618 (ComponentCommand::Pin)
  - crates/nebulous_cli/tests/cli_integration.rs:125-135,770-805,875-1035,1165-1185 (fixture strings)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change CLI subcommand names, flag names, or aliases.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `crates/nebulous_cli/` contains zero `orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, or `build_iso` tokens while preserving all CLI flags and test coverage.

Contract & Behavior:
  1. `crates/nebulous_cli/src/args.rs`:
     - Update `ComponentCommand::Pin.build_script` doc comment (~line 602) from `(e.g. \`scripts/build_iso.sh\`)` to `(e.g. \`scripts/build.sh\`)`.
  2. `crates/nebulous_cli/tests/cli_integration.rs`:
     - Replace `"Native libcosmic desktop GUI (`nebulous`)"` (~line 130) with `"Terminal dashboard UI (`nebulous_cli`)"`.
     - Replace `iso/build_iso.sh` (~lines 778, 883, 995, 1025) with `iso/build.sh` (keeping the fixture directory and assertions consistent).
     - Replace `"kernel_custom"` (~lines 940, 1175) with `"cargo"` (or `"package"`), keeping matching assertions consistent.

Must still work:
  - All CLI subcommands, aliases, `--help` formatting, component pin/rollback/promote workflows, and MCP integration tests in `cli_integration.rs`.

Drops: none

Tests:
  - Existing `cli_integration` test suite exercises `neb component pin`, `neb component rollback`, `neb git commit`, and MCP `record_rolling_update` end-to-end with the neutralized fixture values; `POST_GATE` verifies zero leftover tokens across `crates/nebulous_cli/`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'scripts/build.sh' crates/nebulous_cli/src/args.rs && ! grep -rqE 'orbit_image|apt_sid|kernel_custom|libcosmic|build_iso' crates/nebulous_cli/

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 52F: Neutralize `README.md` and `docs/USAGE.md` OS/ISO examples and ratchet `scripts/check-neutral.sh` (`TASK-0109` part 4 / `AUD-11`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 52F: Scrub leftover OS/ISO wording and examples from `README.md` and `docs/USAGE.md` and expand `scripts/check-neutral.sh` to guard against `orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, and `build_iso`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
  - docs/USAGE.md
  - scripts/check-neutral.sh
READ_ONLY_REFS:
  - README.md:1-40 (intro & Key Features)
  - docs/USAGE.md:117-150 (Stage 2 component pinning examples)
  - scripts/check-neutral.sh:1-79 (PATTERN and allowlist)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not weaken existing `scripts/check-neutral.sh` tokens or add entries to `ALLOWLIST`.

[PRE_GATE]
! grep -rqE 'orbit_image|apt_sid|kernel_custom|libcosmic|build_iso' crates/

[MUTATION_SPEC]
Goal: User-facing docs (`README.md`, `docs/USAGE.md`) describe Nebulous neutrally without OS/ISO-builder framing, and `scripts/check-neutral.sh` permanently blocks re-introduction of `orbit_image`, `apt_sid`, `kernel_custom`, `libcosmic`, and `build_iso` with an empty allowlist.

Contract & Behavior:
  1. `README.md`:
     - Line ~7: replace `rolling-release OS builders` with neutral wording (e.g. `multi-component engineering teams`).
     - Line ~22: replace `OS build modules` with neutral wording (e.g. `build modules`).
  2. `docs/USAGE.md`:
     - Replace the `orbit_image` / `os_image` / `scripts/build_iso.sh` / `linux-image-rt` / `Kernel 6.12-rc1 ... initramfs ZFS ... VM boot check` component-pinning example (~lines 120–148) with a neutral application/service component example (e.g. component `app_bundle` in directory `packaging`, `--type build_scripts`, `--script scripts/build.sh`, neutral `--dep` versions like `openssl=3.3.2,serde=1.0.215`, and a neutral rollback `--reason`).
  3. `scripts/check-neutral.sh`:
     - Expand `PATTERN` from `'novos|debian|dpkg|squashfs|xorriso|calamares|xanmod|qemu'` to `'novos|debian|dpkg|squashfs|xorriso|calamares|xanmod|qemu|orbit_image|apt_sid|kernel_custom|libcosmic|build_iso'`, and update the header comment to match.
     - Keep `ALLOWLIST` empty (0 allowlisted files, 0 lines).

Must still work:
  - `bash -n scripts/check-neutral.sh` exits 0.
  - `bash scripts/check-neutral.sh` exits 0 with `0 allowlisted file(s), 0 line(s) left to scrub`.
  - `bash scripts/bump-version.sh --dry-run 0.2.0` still succeeds.

Drops: none

Tests:
  - Verified by `POST_GATE`: full Rust base gate, `bash -n scripts/check-neutral.sh`, `bash scripts/check-neutral.sh` exiting 0 with empty allowlist, and anchored greps confirming the expanded `PATTERN` and neutral `docs/USAGE.md` example.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash -n scripts/check-neutral.sh && bash scripts/check-neutral.sh && grep -q 'orbit_image|apt_sid|kernel_custom|libcosmic|build_iso' scripts/check-neutral.sh && grep -q 'scripts/build.sh' docs/USAGE.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 35 Step Contracts

### STEP 53A: Validate explicit `item_id` in MCP `git_commit_documented` `dry_run: true` path (`BUG-0057`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53A: Reject nonexistent explicit `item_id` during MCP `git_commit_documented` `dry_run: true` previews (including when `dry_run` is omitted), without modifying git history or `.tracker/`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:2455-2518 (tool_git_commit_documented)
  - crates/backend_core/src/mcp/mod.rs:2205-2243 (tool_rollback_to_pinned_release dry_run explicit item_id validation)
  - crates/backend_core/src/git_sync/mod.rs:1985-1996 (prepare_documented_commit load_item_detail_by_id)
  - crates/backend_core/tests/mcp_protocol.rs:1117-1220 (rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `git_commit_documented` JSON schema, `dry_run` default (`true`), `dry_run: false` commit behavior, or existing `dry_run: true` success keys (`dry_run`, `status`, `would`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Calling MCP `git_commit_documented` with `dry_run: true` (or omitted `dry_run`) and an explicit nonexistent `item_id` returns an error (`isError: true`) without modifying git history or `.tracker/`, matching `dry_run: false`.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`tool_git_commit_documented`):
     - In the `if parsed.dry_run` branch, normalize `parsed.item_id` via `non_empty(parsed.item_id.as_deref())`.
     - When `Some(item_id)` is present (whether supplied via `"item_id"` or its `"id"` alias), validate that the item exists via `storage.load_item_detail_by_id(item_id)?` before returning the dry-run preview JSON.
     - Do not acquire a write lock, write files, or create a git commit in the `dry_run: true` branch.
     - When `item_id` is omitted or whitespace-only, preserve existing `dry_run: true` behavior (no item lookup error).
     - When an explicit `item_id` exists, preserve the existing `dry_run: true` success payload (`dry_run: true`, `status`, `would`).
     - When an explicit `item_id` does not exist, propagate `TrackerError::ItemNotFound` so `tools/call` returns `isError: true` referencing the missing ID.

Must still work:
  - MCP `git_commit_documented` with omitted `item_id` and `dry_run: true` (or omitted `dry_run`).
  - MCP `git_commit_documented` with `dry_run: false` (including `allow_empty_ok`, workspace paths, and atomic fix-log updates).
  - Existing tests `mcp_git_commit_documented_requires_summary_and_defaults_to_dry_run` and `git_commit_documented_allow_empty_ok_is_opt_in_via_api_and_mcp`.

Drops: none

Tests:
  - `git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id` (in `crates/backend_core/tests/mcp_protocol.rs`): initialize a git repository (`git2::Repository::init`) and standard tracker with an initial commit and one created bug item, then invoke `McpServer::handle_raw_message` `tools/call` for `git_commit_documented` with (1) omitted `dry_run` and `"item_id": "BUG-9999"` -> `isError: true` referencing `BUG-9999` and `HEAD` unchanged, (2) explicit `"dry_run": true` and `"item_id": "BUG-9999"` -> `isError: true` referencing `BUG-9999` and `HEAD` unchanged, and (3) explicit `"dry_run": true` and `"item_id": "<valid_id>"` -> `isError: false`, `structuredContent.dry_run == true`, and `HEAD` unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 53B: Make TUI `render_footer_bar` `status_message` branch responsive (`BUG-0058`) and use dynamic stage-key hints (`BUG-0028`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53B: Make the TUI `status_message` footer branch keep `[q] Quit` unclipped down to `64` columns (even with long status text) and replace hardcoded `[1/2/3]` hints across the footer and details empty-state with dynamic stage-key hints matching the project's registered stages.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/tui/render.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/tui/render.rs:550-686 (details empty-state, build_default_footer_line, render_footer_bar)
  - crates/nebulous_cli/src/tui/render.rs:980-995 (truncate_to_display_width)
  - crates/nebulous_cli/src/tui/render.rs:1190-1204 (render_move_modal dynamic stage key hint)
  - crates/nebulous_cli/tests/cli_integration.rs:3800-3961 (existing footer and 2-stage MoveModal tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter keybindings in `tui/state.rs`, do not weaken `tui_default_footer_fits_120_and_64_cols_without_clipping_quit` or `tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint`, and preserve `AMBER_ALERT` styling for `[REQUIRED FIELD LOCK]`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: The TUI footer never clips `[q] Quit` or truncates shortcut entries mid-word at `64..=120` columns when `app.status_message` is active (including long status messages), and all stage-key hints in `tui/render.rs` dynamically reflect the project's registered stage count.

Contract & Behavior:
  1. `crates/nebulous_cli/src/tui/render.rs` — dynamic stage-key hint formatting:
     - Derive the stage-key token from the registered stage count (`app.stages().len()` / `mv.stages.len()`): `0` -> none, `1` -> `"[1]"`, `2` -> `"[1/2]"`, `3` -> `"[1/2/3]"`, `n >= 4` -> `format!("[1-{}]", n.min(9))`.
     - Apply this dynamic token across all four render sites:
       a. Details empty-state: `"Press [b] Bug, [f] Feature, [t] Task, or {keys} to switch stages."` when `Some(keys)`, or `"Press [b] Bug, [f] Feature, or [t] Task."` when `0` stages.
       b. Default footer (`build_default_footer_line`): build full and compact entry lists using the dynamic stage-key token (omitting the stage entry when `0` stages) and compute exact rendered widths dynamically rather than relying on hardcoded `131`/`118` thresholds; for 3 stages, rendered output at `135`, `120`, and `64` columns stays identical to `STEP 52A`.
       c. `render_footer_bar` `status_message` branch (below).
       d. `render_move_modal` (preserving its existing `0/1/2/3/4..9` shortcut strings).
  2. `crates/nebulous_cli/src/tui/render.rs` — responsive `render_footer_bar` `status_message` branch (`BUG-0058`):
     - When `app.status_message` is `Some(msg)`:
       - Keep `" STATUS: "` (`style_dim()`) and `msg_style` (`style_alert()` if `msg.contains("[REQUIRED FIELD LOCK]")`, else `style_bright()`).
       - For `max_width = area.width as usize >= 22` (covering all viewports `>= MIN_TERM_WIDTH = 64`), render `" STATUS: "` + status text + `"  │  "` + responsive trailing shortcut hints ending with `"[q] Quit"` within `max_width` display columns:
         - If `" STATUS: "` (9 cols) + `msg.width()` + `"  │  "` (5 cols) + `"[q] Quit"` (8 cols) exceeds `max_width`, truncate `msg` by Unicode display width (with trailing `"…"`) to fit `max_width - 22` display columns, followed by `"  │  [q] Quit"`.
         - Otherwise, keep `msg` intact and greedily pack whole shortcut entries (in order: dynamic `"{stage_keys} Stage"` when `stage_count > 0`, `"[b] Bug"`, `"[f] Feat"`, `"[t] Task"`, `"[s] Start"`, `"[d] Done"`, `"[m] Move"`) before `"[q] Quit"` so every rendered hint is whole and total display width `<= max_width`.
       - For `max_width < 22`, degrade gracefully without panic or clipping past `max_width` (retaining `"[q] Quit"` when `max_width >= 8`).

Must still work:
  - Existing 3-stage default footer tests at `135x24`, `120x24`, and `64x24` (`tui_default_footer_fits_120_and_64_cols_without_clipping_quit`).
  - Existing `[REQUIRED FIELD LOCK]` alert visibility and `AMBER_ALERT` color checks at `80x24` and `64x20`.
  - Existing `MoveModal` dynamic stage-key hint test (`tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint`).

Drops: none

Tests:
  - `tui_status_footer_keeps_quit_unclipped_and_stage_hints_are_dynamic` (in `crates/nebulous_cli/tests/cli_integration.rs`):
    1. On a standard 3-stage project with a short status message (`"Loaded tracker"`), a long status message (>90 chars), and a long `"[REQUIRED FIELD LOCK] ..."` message, render via `render_to_string` at `120x24` and `64x24` and assert the bottom footer line has display width `<= width`, contains `"STATUS:"`, ends with `"[q] Quit"` unclipped, contains no mid-word truncated shortcut entries, and preserves `"[REQUIRED FIELD LOCK]"` at `64x24`.
    2. On a 2-stage project (`01_alpha`, `02_beta`), render with `status_message = None` (`135x24`, `120x24`) and `status_message = Some("Saved")` (`135x24`) and assert the footer and details empty-state contain `"[1/2]"` and do not contain `"[1/2/3]"`.
    3. On a 4-stage project, render with `status_message = None` at `135x24` and assert the footer contains `"[1-4]"` and does not contain `"[1/2/3]"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'fn tui_status_footer_keeps_quit_unclipped_and_stage_hints_are_dynamic' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 53C: Add `mcpb/manifest.json` and `server.json` templates (`TASK-0103` / deferred `STEP 43C`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53C: Create committed JSON templates `mcpb/manifest.json` (MCPB 0.3 binary server `server/neb` for Linux) and `server.json` (MCP Registry entry `io.github.TheInfoMoose/nebulous`) with placeholder version `0.0.0` that `.github/workflows/release.yml` stamps at release time.

[SCOPE_LOCK]
ALLOWED_FILES:
  - mcpb/manifest.json (NEW)
  - server.json (NEW)
READ_ONLY_REFS:
  - Cargo.toml:9-14 ([workspace.package]: license = "MIT", authors = ["Nebulous Contributors"])
  - crates/nebulous_cli/src/args.rs (`neb mcp --root <PATH>`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No extra JSON keys beyond the contract; both files use 2-space indentation and end with a trailing newline.

[PRE_GATE]
test ! -e mcpb/manifest.json && test ! -e server.json

[MUTATION_SPEC]
Goal: Commit the two static JSON templates (`mcpb/manifest.json` and `server.json`) with placeholder version `0.0.0` and zeroed SHA-256 so `.github/workflows/release.yml` can render release-specific copies deterministically.

Contract & Behavior:
  1. `mcpb/manifest.json` (NEW, 2-space indent, trailing newline):
     - Top-level keys only: `manifest_version` (`"0.3"`), `name` (`"nebulous"`), `display_name` (`"Nebulous"`), `version` (`"0.0.0"`), `description` (`"Git-backed project and bug tracker for coding agents, served by neb mcp from a repository's .tracker/ folder."`), `author` (`{"name": "Nebulous Contributors"}`), `repository` (`{"type": "git", "url": "https://github.com/TheInfoMoose/Nebulous"}`), `license` (`"MIT"`), `server` (`{"type": "binary", "entry_point": "server/neb", "mcp_config": {"command": "${__dirname}/server/neb", "args": ["mcp", "--root", "${user_config.root}"]}}`), `user_config` (`{"root": {"type": "directory", "title": "Project folder", "description": "The repository whose .tracker/ folder neb serves.", "required": true}}`), and `compatibility` (`{"platforms": ["linux"]}`).
  2. `server.json` (NEW, repository root, 2-space indent, trailing newline):
     - Top-level keys only: `$schema` (`"https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json"`), `name` (`"io.github.TheInfoMoose/nebulous"` — case-sensitive match for GitHub owner `TheInfoMoose`), `title` (`"Nebulous"`), `description` (`"Git-backed project and bug tracker for coding agents: items, plans, timers and commits."`, 87 chars `<= 100`), `version` (`"0.0.0"`), `repository` (`{"url": "https://github.com/TheInfoMoose/Nebulous", "source": "github"}`), and `packages` (single entry with keys `registryType`: `"mcpb"`, `identifier`: `"https://github.com/TheInfoMoose/Nebulous/releases/download/v0.0.0/nebulous-mcp-v0.0.0-linux-x86_64.mcpb"`, `fileSha256`: 64 zeroes, `transport`: `{"type": "stdio"}`).

Must still work:
  - `bash scripts/check-neutral.sh` and `bash scripts/check-neutral.sh mcpb/manifest.json server.json` exit 0.
  - Workspace Rust build, clippy, and test suite remain green.

Drops: none

Tests:
  - Verified by `POST_GATE`: `jq` syntax check, Python JSON key/value/length schema assertions on both files, trailing-newline checks, and `scripts/check-neutral.sh`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && bash scripts/check-neutral.sh mcpb/manifest.json server.json && jq -e . mcpb/manifest.json >/dev/null && jq -e . server.json >/dev/null && python3 -I -c 'import json; m=json.load(open("mcpb/manifest.json")); s=json.load(open("server.json")); p=s["packages"][0]; assert m["manifest_version"]=="0.3" and m["version"]=="0.0.0" and m["server"]=={"type":"binary","entry_point":"server/neb","mcp_config":{"command":"${__dirname}/server/neb","args":["mcp","--root","${user_config.root}"]}} and m["user_config"]["root"]["type"]=="directory" and m["user_config"]["root"]["required"] is True and m["compatibility"]=={"platforms":["linux"]}; assert s["name"]=="io.github.TheInfoMoose/nebulous" and s["version"]=="0.0.0" and len(s["description"])<=100 and len(s["packages"])==1 and p["registryType"]=="mcpb" and p["fileSha256"]=="0"*64 and p["transport"]=={"type":"stdio"} and "mcp" in p["identifier"]; assert set(s)=={"$schema","name","title","description","version","repository","packages"} and set(p)=={"registryType","identifier","fileSha256","transport"}' && tail -c1 mcpb/manifest.json | od -An -c | grep -q '\\n' && tail -c1 server.json | od -An -c | grep -q '\\n'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 53D: Update `.github/workflows/release.yml` to pack, hash, and smoke-test `.mcpb` (`TASK-0104` / deferred `STEP 43D`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53D: Extend `.github/workflows/release.yml` `build-linux-x86_64` to pack `nebulous-mcp-<tag>-linux-x86_64.mcpb` with pinned `@anthropic-ai/mcpb@2.1.2`, render `dist/server.json`, smoke-test the bundle (unzip, exec bit, versions, hash, MCP `initialize`), and attach `dist/*.mcpb` to the GitHub Release.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .github/workflows/release.yml:60-122 (build release binary, package .tar.gz, smoke test, upload-artifact, publish job)
  - mcpb/manifest.json (template from STEP 53C)
  - server.json (template from STEP 53C)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Preserve existing step names, order, SHA pins, `--locked` flags, and commands; do not add a third job (`STEP 53E` adds `publish-registry`). Keep top-level `permissions: contents: read`.

[PRE_GATE]
test -f mcpb/manifest.json && test -f server.json && ! grep -q 'mcpb' .github/workflows/release.yml

[MUTATION_SPEC]
Goal: Tagging a release builds, hashes, and smoke-tests the Linux x86_64 `.mcpb` bundle alongside the `.tar.gz` archive, uploads `dist/*.mcpb` and `dist/server.json` in `release-dist`, and attaches `dist/*.mcpb` (without `server.json`) to the GitHub Release.

Contract & Behavior:
  1. `.github/workflows/release.yml`, job `build-linux-x86_64`: directly after `Smoke-test archive install (extract → install.sh → neb --help)` and before `Upload release archive and checksum`, insert three steps in exact order:
     a. `Set up Node.js (for the mcpb CLI)`: uses SHA-pinned `actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0` with `node-version: "22"`.
     b. `Pack MCP bundle (\`.mcpb\`) and render \`server.json\``: runs under `set -euo pipefail`; sets `TAG="${GITHUB_REF_NAME}"`, `VERSION="${TAG#v}"`, `MCPB_NAME="nebulous-mcp-${TAG}-linux-x86_64.mcpb"`, `STAGE_DIR="${RUNNER_TEMP}/mcpb-stage"`; creates `${STAGE_DIR}/server`, renders `${STAGE_DIR}/manifest.json` via `jq --arg v "${VERSION}" '.version = $v' mcpb/manifest.json`, installs `target/release/neb` to `${STAGE_DIR}/server/neb` with mode `0755`, copies `LICENSE` into `${STAGE_DIR}/`; packs via `npx --yes @anthropic-ai/mcpb@2.1.2 pack "${STAGE_DIR}" "dist/${MCPB_NAME}"`; computes `SHA="$(sha256sum "dist/${MCPB_NAME}" | cut -d' ' -f1)"` and `URL="https://github.com/${GITHUB_REPOSITORY}/releases/download/${TAG}/${MCPB_NAME}"`; renders `dist/server.json` via `jq --arg v "${VERSION}" --arg url "${URL}" --arg sha "${SHA}" '.version = $v | .packages[0].identifier = $url | .packages[0].fileSha256 = $sha' server.json > dist/server.json`.
     c. `Smoke-test MCP bundle (unzip → version → initialize)`: runs under `set -euo pipefail`; unzips `dist/${MCPB_NAME}` into `${RUNNER_TEMP}/mcpb-smoke/bundle`; verifies `bundle/server/neb` is executable, `bundle/manifest.json` `.version == ${VERSION}`, `bundle/server/neb --version == "neb ${VERSION}"`, `dist/server.json` `.version == ${VERSION}`, `.packages[0].fileSha256` equals `sha256sum` of `dist/${MCPB_NAME}`, and `.packages[0].identifier` equals the release URL; initializes `${SMOKE_DIR}/repo` via `server/neb init --root "${SMOKE_DIR}/repo" --no-ingest --no-register`, sends JSON-RPC `initialize` (`protocolVersion: "2025-11-25"`) into `timeout 30 "${SMOKE_DIR}/bundle/server/neb" mcp --root "${SMOKE_DIR}/repo"` redirected to a file (avoiding `SIGPIPE` under `pipefail`), and asserts `grep -Eq '"protocolVersion": ?"2025-11-25"'`.
  2. `Upload release archive and checksum` (`with.path`): add `dist/*.mcpb` and `dist/server.json` after `dist/*.tar.gz.sha256`, keeping `dist/RELEASE_NOTES.md` last.
  3. Job `publish`, `Publish GitHub Release` (`with.files`): add `dist/*.mcpb` after `dist/*.tar.gz.sha256` (do not attach `dist/server.json`).

Must still work:
  - Every `uses:` action in `.github/workflows/release.yml` remains pinned to a 40-char commit SHA.
  - Existing `.tar.gz` packaging, smoke test, and GitHub Release attachment remain intact.

Drops: none

Tests:
  - Verified by `POST_GATE`: PyYAML check of job set, step names/order, artifact/release file lists, 40-char SHA pinning on every `uses:`, anchored command greps, and offline `jq` rendering test against `mcpb/manifest.json` and `server.json`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && python3 -I -c 'import re, yaml; w=yaml.safe_load(open(".github/workflows/release.yml")); steps=[s.get("name","") for s in w["jobs"]["build-linux-x86_64"]["steps"]]; i=steps.index("Smoke-test archive install (extract → install.sh → neb --help)"); assert steps[i+1:i+5]==["Set up Node.js (for the mcpb CLI)","Pack MCP bundle (`.mcpb`) and render `server.json`","Smoke-test MCP bundle (unzip → version → initialize)","Upload release archive and checksum"], steps; up=w["jobs"]["build-linux-x86_64"]["steps"][i+4]["with"]["path"]; assert "dist/*.mcpb" in up and "dist/server.json" in up; files=w["jobs"]["publish"]["steps"][-1]["with"]["files"]; assert "dist/*.mcpb" in files and "server.json" not in files; assert set(w["jobs"])=={"build-linux-x86_64","publish"}; all_uses=[s["uses"] for j in w["jobs"].values() for s in j["steps"] if "uses" in s]; assert all(re.search(r"@[0-9a-f]{40}$", u) for u in all_uses), all_uses' && grep -qF 'uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0' .github/workflows/release.yml && grep -qF 'npx --yes @anthropic-ai/mcpb@2.1.2 pack "${STAGE_DIR}" "dist/${MCPB_NAME}"' .github/workflows/release.yml && grep -qF 'MCPB_NAME="nebulous-mcp-${TAG}-linux-x86_64.mcpb"' .github/workflows/release.yml && test "$(jq --arg v 1.2.3 --arg url https://github.com/example/Nebulous/releases/download/v1.2.3/nebulous-mcp-v1.2.3-linux-x86_64.mcpb --arg sha abc '.version = $v | .packages[0].identifier = $url | .packages[0].fileSha256 = $sha' server.json | jq -r '[.version, .packages[0].fileSha256, .name] | join(" ")')" = "1.2.3 abc io.github.TheInfoMoose/nebulous" && test "$(jq --arg v 1.2.3 '.version = $v' mcpb/manifest.json | jq -r '.version')" = "1.2.3"

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 53E: Add `publish-registry` job behind `mcp-registry` approval (`TASK-0105` / deferred `STEP 43E`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53E: Append the `publish-registry` job to `.github/workflows/release.yml` gated on the `mcp-registry` environment to re-verify the live release `.mcpb` asset hash, verify `mcp-publisher` `v1.8.8` with `cosign`, validate `dist/server.json`, authenticate via GitHub OIDC, and publish to the MCP Registry.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .github/workflows/release.yml (`publish` job and SHA-pinned `actions/download-artifact` at line 110)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `build-linux-x86_64` and `publish` byte-for-byte unchanged. Keep top-level `permissions: contents: read`; grant `id-token: write` only inside `publish-registry`.

[PRE_GATE]
grep -qF 'npx --yes @anthropic-ai/mcpb@2.1.2 pack' .github/workflows/release.yml && ! grep -q 'publish-registry' .github/workflows/release.yml

[MUTATION_SPEC]
Goal: After the GitHub Release is published, the `publish-registry` job pauses in the protected `mcp-registry` environment for manual approval, re-verifies the live `.mcpb` download hash against `dist/server.json`, verifies `mcp-publisher` via `cosign`, validates `dist/server.json`, and publishes to the MCP Registry using GitHub OIDC.

Contract & Behavior:
  1. `.github/workflows/release.yml`: append job `publish-registry` after `publish`:
     - `name: Publish to MCP Registry`, `needs: publish`, `runs-on: ubuntu-latest`, `environment: mcp-registry`.
     - `permissions`: `contents: read`, `id-token: write`.
     - `env`: `MCP_PUBLISHER_VERSION: v1.8.8`.
     - Seven steps in exact order:
       a. `Download rendered server.json`: uses SHA-pinned `actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4` with `name: release-dist`, `path: dist`.
       b. `Check server.json against the published release asset`: runs under `set -euo pipefail`; verifies `.name == "io.github.TheInfoMoose/nebulous"`, `.version == "${GITHUB_REF_NAME#v}"`, `.packages[0].fileSha256` is not 64 zeroes, downloads `.packages[0].identifier` via `curl --fail --location --silent --show-error --output "${RUNNER_TEMP}/release-asset.mcpb" "${URL}"`, and verifies its `sha256sum` equals `.packages[0].fileSha256`.
       c. `Install cosign`: uses SHA-pinned `sigstore/cosign-installer@6f9f17788090df1f26f669e9d70d6ae9567deba6 # v4.1.2`.
       d. `Download and verify mcp-publisher`: runs under `set -euo pipefail`; downloads `mcp-publisher_linux_amd64.tar.gz` and `.sigstore.json` from `https://github.com/modelcontextprotocol/registry/releases/download/${MCP_PUBLISHER_VERSION}`, runs `cosign verify-blob --bundle "$archive.sigstore.json" --certificate-identity "https://github.com/modelcontextprotocol/registry/.github/workflows/release.yml@refs/tags/${MCP_PUBLISHER_VERSION}" --certificate-oidc-issuer "https://token.actions.githubusercontent.com" "$archive"`, extracts `mcp-publisher`, and removes the archive and bundle.
       e. `Validate server.json`: runs `./mcp-publisher validate dist/server.json`.
       f. `Authenticate to MCP Registry (GitHub OIDC)`: runs `./mcp-publisher login github-oidc`.
       g. `Publish server to MCP Registry`: runs `./mcp-publisher publish dist/server.json`.

Must still work:
  - Every `uses:` action in `.github/workflows/release.yml` remains pinned to a 40-char commit SHA.
  - Top-level `permissions` remains `contents: read`, and `build-linux-x86_64` and `publish` remain unchanged.

Drops: none

Tests:
  - Verified by `POST_GATE`: PyYAML checks on job list, `needs`, `environment`, `permissions`, `env`, exact 7 step names, 40-char SHA pinning across all `uses:`, plus anchored greps for SHA pins, `cosign` certificate identity, live asset hash check, and `./mcp-publisher publish dist/server.json`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && python3 -I -c 'import re, yaml; w=yaml.safe_load(open(".github/workflows/release.yml")); assert list(w["jobs"])==["build-linux-x86_64","publish","publish-registry"]; j=w["jobs"]["publish-registry"]; assert j["needs"]=="publish" and j["environment"]=="mcp-registry" and j["permissions"]=={"contents":"read","id-token":"write"} and j["env"]=={"MCP_PUBLISHER_VERSION":"v1.8.8"}; assert [s["name"] for s in j["steps"]]==["Download rendered server.json","Check server.json against the published release asset","Install cosign","Download and verify mcp-publisher","Validate server.json","Authenticate to MCP Registry (GitHub OIDC)","Publish server to MCP Registry"]; assert w["permissions"]=={"contents":"read"}; all_uses=[s["uses"] for job in w["jobs"].values() for s in job["steps"] if "uses" in s]; assert all(re.search(r"@[0-9a-f]{40}$", u) for u in all_uses), all_uses' && grep -qF 'uses: actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093 # v4' .github/workflows/release.yml && grep -qF 'uses: sigstore/cosign-installer@6f9f17788090df1f26f669e9d70d6ae9567deba6 # v4.1.2' .github/workflows/release.yml && grep -qF -- '--certificate-identity "https://github.com/modelcontextprotocol/registry/.github/workflows/release.yml@refs/tags/${MCP_PUBLISHER_VERSION}"' .github/workflows/release.yml && grep -qF 'run: ./mcp-publisher publish dist/server.json' .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 53F: Update `CHANGELOG.md`, `README.md`, and `docs/USAGE.md` for Phase 34–35 and `v0.2.0` `.mcpb`/MCP Registry release (`TASK-0106` / deferred `STEP 43F`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 53F: Add Phase 34–35 and `.mcpb`/MCP Registry entries to `CHANGELOG.md` `## [Unreleased]` (preserving existing entries and `## [0.1.0]`), document `.mcpb` + `publish-registry` in `README.md` `## Releasing`, and add `#### MCP bundle (\`.mcpb\`)` before `#### Protocol versions` in `docs/USAGE.md`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
  - README.md
  - docs/USAGE.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-59 (existing `## [Unreleased]` entries from Phase 33 and `## [0.1.0] - 2026-11-18`)
  - README.md:184-196 (`## Releasing` steps 1-3)
  - docs/USAGE.md:355-376 (`#### Protocol versions`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `## [0.1.0] - 2026-11-18` and everything below it in `CHANGELOG.md` byte-for-byte identical. Preserve all existing `## [Unreleased]` bullets from Phases 26–33 (add, do not replace). Do not bump `Cargo.toml` version.

[PRE_GATE]
grep -q 'publish-registry' .github/workflows/release.yml && grep -q '#### Protocol versions' docs/USAGE.md

[MUTATION_SPEC]
Goal: `CHANGELOG.md` (`## [Unreleased]`), `README.md` (`## Releasing`), and `docs/USAGE.md` (`#### MCP bundle (\`.mcpb\`)`) accurately document Phases 26–35 and the `v0.2.0` `.mcpb` bundle + MCP Registry release workflow so `scripts/bump-version.sh 0.2.0` can cut `v0.2.0` cleanly.

Contract & Behavior:
  1. `CHANGELOG.md` (`## [Unreleased]`):
     - Preserve all existing bullets in `### Added`, `### Changed`, `### Fixed`, and `### Security`.
     - Under `### Added`, add:
       `- MCP bundle: each release attaches \`nebulous-mcp-vX.Y.Z-linux-x86_64.mcpb\` (Linux x86_64), and the release workflow lists it in the MCP Registry as \`io.github.TheInfoMoose/nebulous\` once the \`mcp-registry\` environment approves.`
     - Under `### Changed`, add a bullet summarizing the Phase 34 neutrality cleanup (`default_rolling_dep_kind` changed to `"cargo"`, `TrackerError::UnsupportedSchema` decoupled from the `neb` binary name, leftover OS/ISO/GUI tokens scrubbed across source/tests/docs, and `scripts/check-neutral.sh` ratcheted).
     - Under `### Fixed`, add bullets summarizing:
       - TUI responsive footer handling (default footer and active `status_message` branch keep `[q] Quit` unclipped down to `64` columns) and dynamic stage-key hints for custom stage counts.
       - MCP `dry_run: true` validation of explicit `item_id` in `rollback_to_pinned_release` and `git_commit_documented`.
     - Keep `## [0.1.0] - 2026-11-18` and everything below it byte-for-byte identical.
  2. `README.md` (`## Releasing`):
     - Directly after numbered item `3.`, add:
       `4. The release also packs \`nebulous-mcp-vX.Y.Z-linux-x86_64.mcpb\` from \`mcpb/manifest.json\` and renders \`server.json\` with the tag's version, the bundle's URL and its SHA-256. Both committed files are templates: leave their \`version\` at \`0.0.0\`.`
       `5. The \`publish-registry\` job then waits for approval in the \`mcp-registry\` environment. Approve it only after the bundle on the release has been checked. It re-checks the hash, then publishes to the MCP Registry. A registry version can't be overwritten, so a mistake needs a new version.`
  3. `docs/USAGE.md` (Part 3):
     - Directly before `#### Protocol versions`, add `#### MCP bundle (\`.mcpb\`)` (followed by a blank line) explaining that each release attaches `nebulous-mcp-vX.Y.Z-linux-x86_64.mcpb` (Linux x86_64 only), listed in the MCP Registry as `io.github.TheInfoMoose/nebulous`, prompting for **Project folder** and running `server/neb mcp --root <that folder>`, and noting the system runtime libraries (`glibc`, OpenSSL 3 `libssl.so.3`, and `zlib`).

Must still work:
  - `bash scripts/check-neutral.sh` exits 0.
  - `bash scripts/bump-version.sh --dry-run 0.2.0` exits 0.
  - `Cargo.toml` stays at `version = "0.1.0"`.

Drops: none

Tests:
  - Verified by `POST_GATE`: full Rust base gate, `scripts/check-neutral.sh`, `scripts/bump-version.sh --dry-run 0.2.0`, byte-for-byte preservation of `## [0.1.0]` in `CHANGELOG.md`, and anchored presence/ordering checks across `CHANGELOG.md`, `README.md`, and `docs/USAGE.md`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && bash scripts/bump-version.sh --dry-run 0.2.0 && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0.1.0\] - 2026-11-18' CHANGELOG.md && grep -qF -- '- MCP bundle: each release attaches `nebulous-mcp-vX.Y.Z-linux-x86_64.mcpb`' CHANGELOG.md && grep -qF 'git_commit_documented' CHANGELOG.md && test "$(git show HEAD:CHANGELOG.md | sed -n '/^## \[0.1.0\]/,$p' | sha256sum)" = "$(sed -n '/^## \[0.1.0\]/,$p' CHANGELOG.md | sha256sum)" && grep -qF '5. The `publish-registry` job then waits for approval in the `mcp-registry` environment.' README.md && grep -qF '#### MCP bundle (`.mcpb`)' docs/USAGE.md && test "$(grep -nF '#### MCP bundle (`.mcpb`)' docs/USAGE.md | cut -d: -f1)" -lt "$(grep -nF '#### Protocol versions' docs/USAGE.md | cut -d: -f1)" && grep -q '^version = "0.1.0"' Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 36 Step Contracts

### STEP 54A: Update `curve25519-dalek` (`>= 5.1.0`) in `Cargo.lock` (`RUSTSEC-2026-0620`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 54A: Update `curve25519-dalek` in `Cargo.lock` to `>= 5.1.0` so `RUSTSEC-2026-0620` is resolved and Ubuntu CI `cargo deny` passes cleanly.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.lock
READ_ONLY_REFS:
  - deny.toml:1-42
  - Cargo.toml:1-60
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Cargo.toml, deny.toml, or any source file. Do not add advisory ignores to deny.toml. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Advance `curve25519-dalek` in `Cargo.lock` from `5.0.0` to `>= 5.1.0` so `RUSTSEC-2026-0620` is eliminated and `cargo deny check advisories bans licenses sources` exits 0 with zero ignores.

Contract & Behavior:
  1. `Cargo.lock`: run `cargo update -p curve25519-dalek` (and only `curve25519-dalek`) so every `curve25519-dalek` package entry in `Cargo.lock` has version `>= 5.1.0`. Do not bump unrelated dependencies.
  2. `deny.toml` remains unchanged (`ignore = []`).

Must still work:
  - Workspace formatting, clippy (`-D warnings`), and all unit/integration tests (`cargo test --workspace`), including SSH key generation and import tests in `credential_hygiene.rs`.
  - Locked builds (`cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo test --locked --workspace`).

Drops: none

Tests:
  - Lockfile check: parse `Cargo.lock` and verify every `curve25519-dalek` package entry has semantic version `>= (5, 1, 0)` -> passes.
  - Advisory gate: `cargo deny check advisories bans licenses sources` -> exits 0 with zero advisories.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && python3 -c 'import tomllib; pkgs=[p["version"] for p in tomllib.loads(open("Cargo.lock").read())["package"] if p["name"]=="curve25519-dalek"]; assert pkgs and all(tuple(int(x) for x in v.split(".")) >= (5, 1, 0) for v in pkgs), pkgs' && cargo deny check advisories bans licenses sources

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 54B: Fix Windows CI `cargo clippy --all-targets -- -D warnings` errors in `storage_integration.rs` and `credential_hygiene.rs`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 54B: Scope Unix-only imports in `storage_integration.rs` and convert `git2::Cred::credtype()` portably in `credential_hygiene.rs` so Windows CI `cargo clippy --locked --workspace --all-targets -- -D warnings` passes cleanly.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/storage_integration.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/storage_integration.rs:3198-3295 (read_only_registry_lookup_succeeds_without_creating_lock_file)
  - crates/backend_core/tests/credential_hygiene.rs:491-533 (ssh_remote_falls_back_to_ssh_when_pat_is_present)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add `#[allow(...)]` attributes, do not disable or weaken assertions, and do not modify production library code. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate both Windows CI `cargo clippy --locked --workspace --all-targets -- -D warnings` errors in `backend_core` integration tests without silencing warnings or weakening assertions.

Contract & Behavior:
  1. `crates/backend_core/tests/storage_integration.rs` (`read_only_registry_lookup_succeeds_without_creating_lock_file`):
     - Keep `GlobalProjectRegistry` and `GLOBAL_PROJECTS_LOCK_FILE_NAME` imported at function scope (used cross-platform).
     - Move the Unix-only imports (`credential_accounts_for_root_in`, `RegisteredProject`, and `GLOBAL_PROJECTS_FILE_NAME`) inside the existing `#[cfg(unix)]` block so non-Unix targets compile with zero `unused_imports` errors.
  2. `crates/backend_core/tests/credential_hygiene.rs` (`ssh_remote_falls_back_to_ssh_when_pat_is_present`):
     - Convert `cred.credtype()` (`git_credential_t`, which is `u32` on Unix and `i32` on Windows) to `u32` before passing to `CredentialType::from_bits_truncate(...)` using a lossless, cross-platform conversion that compiles without `E0308` on Windows, without `clippy::unnecessary_cast` or `clippy::useless_conversion` on Unix/Windows, and without `#[allow(...)]` (for example, widen with `i64::from(cred.credtype())` and convert via `u32::try_from(...).expect(...)` so negative values are rejected rather than bit-wrapped).

Must still work:
  - `read_only_registry_lookup_succeeds_without_creating_lock_file` executes both its cross-platform empty-dir checks and its `#[cfg(unix)]` `0o555` read-only directory checks unchanged.
  - `ssh_remote_falls_back_to_ssh_when_pat_is_present` still verifies SSH fallback with PAT present and non-HTTPS PAT refusal, compiling cleanly under `-D warnings`.

Drops: none

Tests:
  - `read_only_registry_lookup_succeeds_without_creating_lock_file`: runs and passes with all three Unix-only imports scoped inside `#[cfg(unix)]`.
  - `ssh_remote_falls_back_to_ssh_when_pat_is_present`: runs and passes using a cross-platform `u32` conversion for `cred.credtype()` without `#[allow(...)]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test -p backend_core --test storage_integration read_only_registry_lookup_succeeds_without_creating_lock_file && cargo test -p backend_core --test credential_hygiene ssh_remote_falls_back_to_ssh_when_pat_is_present && python3 -c 's=open("crates/backend_core/tests/storage_integration.rs").read(); b=s.split("fn read_only_registry_lookup_succeeds_without_creating_lock_file()")[1].split("fn registry_lock_contention_does_not_block_unrelated_registry_dir()")[0]; pre,post=b.split("#[cfg(unix)]",1); req=("credential_accounts_for_root_in","RegisteredProject","GLOBAL_PROJECTS_FILE_NAME"); assert all(k not in pre and k in post for k in req), (pre,post); c=open("crates/backend_core/tests/credential_hygiene.rs").read(); f=c.split("fn ssh_remote_falls_back_to_ssh_when_pat_is_present()")[1].split("fn import_ssh_keypair_with_policy_guards_passphrase_stripping()")[0]; assert "CredentialType::from_bits_truncate(" in f and "cred.credtype()" in f and "CredentialType::from_bits_truncate(cred.credtype())" not in f and "#[allow(" not in f, f'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 54C: Preserve explicit `--root` in `McpServer::discover` so `resolve_active_storage` never falls back to global `active_project` or CWD (`BUG-0060`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 54C: Preserve the explicit `--root` path on `McpServer` in `McpServer::discover(Some(explicit))` so `resolve_active_storage` returns `TrackerRootNotFound` (or discovery error) instead of silently falling back to global `active_project` or CWD (`BUG-0060`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:129-209 (McpServer, new, from_storage, discover, with_registry_path, resolve_active_storage)
  - crates/backend_core/src/mcp/mod.rs:471-550 (handle_resources_list, handle_resources_read)
  - crates/backend_core/src/mcp/mod.rs:1494-1572 (tool_list_projects, tool_switch_project)
  - crates/nebulous_cli/src/commands/mod.rs:25-29 (Commands::Mcp -> McpServer::discover)
  - mcpb/manifest.json:1-60 (server/neb mcp --root)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public signatures of `McpServer::new`, `McpServer::from_storage`, `McpServer::discover`, `McpServer::with_registry_path`, or `McpServer::resolve_active_storage`. Do not change `McpServer::discover(None)` fallback behavior. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Fix `BUG-0060` so `neb mcp --root <dir>` (including `.mcpb` launches with `--root "${user_config.root}"`) never reads or writes a different repository from `projects.toml` or process CWD when `<dir>` does not contain a `.tracker/` workspace.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`McpServer`, `McpServer::discover`, `McpServer::resolve_active_storage`):
     - Track the explicit root path on `McpServer` (e.g., `explicit_root: Option<PathBuf>`, `None` in `McpServer::new` / `McpServer::from_storage` / `McpServer::discover(None)`, and `Some(explicit.to_path_buf())` in `McpServer::discover(Some(explicit))`).
     - `McpServer::discover(Some(explicit))` still attempts `TrackerStorage::discover(explicit).ok()` at startup and returns `Self` so JSON-RPC `initialize`, `tools/list`, `list_projects`, `switch_project`, and `resources/list` (`nebulous://projects`) remain functional even before `.tracker/` exists.
     - In `McpServer::resolve_active_storage(&mut self)`:
       - If `self.storage` is `Some(ref storage)`, return `Ok(storage.clone())`.
       - Otherwise, if `self.explicit_root` is `Some(ref root)`, call `TrackerStorage::discover(root)`: on `Ok(discovered)`, cache `self.storage = Some(discovered.clone())` and return `Ok(discovered)`; on `Err(err)`, return `Err(err)` directly (e.g. `TrackerError::TrackerRootNotFound` or symlink `ValidationError`) without consulting `projects.toml` or `std::env::current_dir()`.
       - Otherwise (`self.explicit_root` is `None`), preserve the existing fallback order: `self.load_registry()?.active_project()`, then `std::env::current_dir()`, then `Err(TrackerError::TrackerRootNotFound(PathBuf::from(".")))`.
     - Explicit `switch_project` (`dry_run: false`) sets `self.storage = Some(...)`, which takes precedence in `resolve_active_storage()`.
  2. `crates/backend_core/tests/mcp_protocol.rs`:
     - Add regression test `mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd`.

Must still work:
  - `McpServer::discover(Some(valid_root))` binds to `valid_root` and serves all tools and resources.
  - `McpServer::discover(None)` and `McpServer::new(None)` retain existing CWD and `projects.toml` `active_project` fallback behavior.
  - `initialize`, `tools/list`, `list_projects`, `resources/list` (listing only `nebulous://projects`), and explicit `switch_project` (`dry_run: false`) still work when started with an uninitialized explicit `--root`.
  - Initializing `.tracker/` inside `explicit_root` after `McpServer::discover(Some(explicit_root))` lets subsequent `resolve_active_storage()` / tool calls bind to `explicit_root`.

Drops: none

Tests:
  - `mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd`: create an initialized `active_proj` (with a bug created and registered as active in isolated `cfg_dir/projects.toml`) and an uninitialized `empty_root` (no `.tracker/`), while running inside the workspace whose CWD has `.tracker/`. Build `McpServer::discover(Some(&empty_root)).with_registry_path(&cfg_dir)` and verify: (1) `resolve_active_storage()` returns `Err(TrackerError::TrackerRootNotFound(_))`; (2) JSON-RPC `tools/call` `list_items` returns `isError: true` and does not expose `active_proj` or CWD items; (3) JSON-RPC `resources/list` contains only `nebulous://projects`; (4) JSON-RPC `tools/call` `list_projects` succeeds (`isError: false`); (5) after `TrackerStorage::init_standard(&empty_root, "LateInit")`, `resolve_active_storage()` succeeds for `empty_root` and `list_items` reports `total: 0`; (6) on a second `McpServer::discover(Some(&empty_root_2)).with_registry_path(&cfg_dir)`, explicit `switch_project` (`dry_run: false`) to `active_proj` succeeds and allows `list_items` to read `active_proj`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd' crates/backend_core/tests/mcp_protocol.rs && cargo test -p backend_core --test mcp_protocol mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 54D: Route MCP `git_commit_documented` `dry_run: true` through `validate_documented_commit` (`BUG-0059`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 54D: Validate MCP `git_commit_documented` `dry_run: true` calls via `TrackerStorage::validate_documented_commit` so dry-run previews enforce the same read-only path, `tracker_only`, `item_id`, and `[git.commit_policy]` rules as `dry_run: false` (`BUG-0059`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:2455-2521 (tool_git_commit_documented)
  - crates/backend_core/src/git_sync/mod.rs:1877-2070 (validate_documented_commit, prepare_documented_commit)
  - crates/backend_core/tests/mcp_protocol.rs:1359-1470 (git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id)
  - crates/backend_core/tests/workflow_integration.rs:2394-2452 (mcp_git_commit_documented_requires_summary_and_defaults_to_dry_run)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `validate_documented_commit`, `prepare_documented_commit`, or `git_commit_documented` in `crates/backend_core/src/git_sync/mod.rs`. Do not change the `dry_run: true` response keys (`dry_run`, `status`, `would`). Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Fix `BUG-0059` so MCP `git_commit_documented` with `dry_run: true` (or omitted) rejects every invalid argument combination that `prepare_documented_commit` rejects under `dry_run: false`, without staging, writing, or committing.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`tool_git_commit_documented`):
     - Keep the existing non-empty `summary` check before constructing `DocumentedCommitInput`.
     - Construct `DocumentedCommitInput` once from the parsed arguments and, in the `if parsed.dry_run` branch, call `storage.validate_documented_commit(&input)?` before querying `storage.git_status()?` and returning the preview JSON (`dry_run: true`, `status`, `would`).
     - In the `dry_run: false` branch, pass `input` to `storage.git_commit_documented(input)?` as before.
  2. `crates/backend_core/tests/mcp_protocol.rs`:
     - Add regression test `git_commit_documented_dry_run_enforces_prepare_validation`.

Must still work:
  - `git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id`, `mcp_git_commit_documented_requires_summary_and_defaults_to_dry_run`, and `git_commit_documented_allow_empty_ok_is_opt_in_via_api_and_mcp` pass unchanged.
  - Pure tracker-only `dry_run: true` previews (`tracker_only: true`, no `item_id`, non-empty `summary`) and valid workspace-path `dry_run: true` previews return `isError: false` with `structuredContent.dry_run == true` and leave `HEAD` and `.tracker/` untouched.

Drops: none

Tests:
  - `git_commit_documented_dry_run_enforces_prepare_validation`: in a temp git repo initialized with `TrackerStorage::init_standard`, an initial commit (`testuser` / `testuser@example.com`), a committed workspace file `notes.txt`, and an existing bug `valid_id`, invoke `git_commit_documented` via JSON-RPC `tools/call` with `dry_run: true` (and omitted) and verify:
    1. `tracker_only: true` with `paths: ["notes.txt"]` -> `isError: true`.
    2. `tracker_only: false` with `paths: []` -> `isError: true`.
    3. `tracker_only: false` with unsafe path `["../outside.txt"]` and nonexistent path `["does_not_exist.txt"]` -> `isError: true`.
    4. `tracker_only: false`, `paths: ["notes.txt"]`, missing `item_id` (default `require_item_id: true`) -> `isError: true`.
    5. `tracker_only: false`, `paths: ["notes.txt"]`, `item_id: valid_id`, short summary `"short"` (default `min_summary_length: 12`) -> `isError: true`.
    6. Valid workspace commit (`tracker_only: false`, `paths: ["notes.txt"]`, `item_id: valid_id`, summary `"Update workspace notes cleanly"`, `dry_run: true`) -> `isError: false`, `structuredContent.dry_run == true`, and `HEAD` remains identical to the initial commit throughout.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -q 'validate_documented_commit' crates/backend_core/src/mcp/mod.rs && grep -qE 'fn git_commit_documented_dry_run_enforces_prepare_validation' crates/backend_core/tests/mcp_protocol.rs && cargo test -p backend_core --test mcp_protocol git_commit_documented_dry_run_enforces_prepare_validation

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 54E: Update `CHANGELOG.md` `[Unreleased]` for Phase 36 MCP fixes (`BUG-0060`, `BUG-0059`) and `curve25519-dalek` security update

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 54E: Record Phase 36 MCP fixes (`BUG-0060`, `BUG-0059`) and the `curve25519-dalek` (`RUSTSEC-2026-0620`) security update in `CHANGELOG.md` `## [Unreleased]` while keeping `## [0.1.0]` byte-for-byte unchanged.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:1-63
  - Cargo.toml:1-20
  - scripts/bump-version.sh:1-80
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `## [0.1.0] - 2026-11-18` or anything below it in `CHANGELOG.md`. Do not bump `Cargo.toml`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
python3 -c 'import tomllib; pkgs=[p["version"] for p in tomllib.loads(open("Cargo.lock").read())["package"] if p["name"]=="curve25519-dalek"]; assert pkgs and all(tuple(int(x) for x in v.split(".")) >= (5, 1, 0) for v in pkgs), pkgs' && grep -q 'mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd' crates/backend_core/tests/mcp_protocol.rs && grep -q 'validate_documented_commit' crates/backend_core/src/mcp/mod.rs

[MUTATION_SPEC]
Goal: Keep `CHANGELOG.md` (`## [Unreleased]`) accurate ahead of cutting `v0.2.0` by documenting the Phase 36 explicit `--root` MCP fix (`BUG-0060`), full `validate_documented_commit` dry-run validation (`BUG-0059`), and `curve25519-dalek` (`RUSTSEC-2026-0620`) dependency update.

Contract & Behavior:
  1. `CHANGELOG.md` (`## [Unreleased]`):
     - Preserve all existing bullets in `### Added`, `### Changed`, `### Fixed`, and `### Security` (updating the existing `git_commit_documented` bullet under `### Fixed` or adding concise bullets).
     - Under `### Fixed`, document both:
       - `neb mcp --root <dir>` preserves the explicit root and returns `TrackerRootNotFound` instead of falling back to the global `active_project` or CWD when `<dir>` lacks `.tracker/`.
       - MCP `git_commit_documented` `dry_run: true` runs full read-only `validate_documented_commit` checks (explicit `item_id`, `tracker_only`/path rules, path safety/existence, and `[git.commit_policy]`), alongside `rollback_to_pinned_release` explicit `item_id` dry-run validation.
     - Under `### Security`, add a bullet recording the `curve25519-dalek` (`>= 5.1.0`) update for `RUSTSEC-2026-0620`.
     - Keep `## [0.1.0] - 2026-11-18` and everything below it byte-for-byte identical.

Must still work:
  - `bash scripts/check-neutral.sh` exits 0.
  - `bash scripts/bump-version.sh --dry-run 0.2.0` exits 0.
  - `Cargo.toml` stays at `version = "0.1.0"`.

Drops: none

Tests:
  - Verified by `POST_GATE`: full Rust base gate, `scripts/check-neutral.sh`, `scripts/bump-version.sh --dry-run 0.2.0`, byte-for-byte preservation of `## [0.1.0]` in `CHANGELOG.md`, and anchored presence checks for `TrackerRootNotFound`, `validate_documented_commit`, and `RUSTSEC-2026-0620`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && bash scripts/bump-version.sh --dry-run 0.2.0 && grep -qx '## \[Unreleased\]' CHANGELOG.md && grep -qx '## \[0.1.0\] - 2026-11-18' CHANGELOG.md && grep -qF 'TrackerRootNotFound' CHANGELOG.md && grep -qF 'validate_documented_commit' CHANGELOG.md && grep -qF 'RUSTSEC-2026-0620' CHANGELOG.md && test "$(git show HEAD:CHANGELOG.md | sed -n '/^## \[0.1.0\]/,$p' | sha256sum)" = "$(sed -n '/^## \[0.1.0\]/,$p' CHANGELOG.md | sha256sum)" && grep -q '^version = "0.1.0"' Cargo.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 37 Step Contracts

### STEP 55A: Synchronize `NEBULOUS_CONFIG_DIR` test access in `credential_hygiene.rs` (`BUG-0040`) and tighten `git_safety.rs` retry assertion (`BUG-0046`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55A: Guard process-global `NEBULOUS_CONFIG_DIR` access in `credential_hygiene.rs` with a shared `Mutex` (`BUG-0040`) and tighten `fetch_repo_with_auth_does_not_double_retry_auth_failure` to assert `observed == 1` (`BUG-0046`). (Advances: BUG-0040, BUG-0046)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/credential_hygiene.rs
  - crates/backend_core/tests/git_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/credential_hygiene.rs:219-340 (vault_ssh_key_is_used_from_memory_and_ssh_cache_is_never_created, vault_only_manager_does_not_fall_back_to_global_keyring_store)
  - crates/backend_core/tests/git_safety.rs:890-961 (fetch_repo_with_auth_does_not_double_retry_auth_failure)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify production code under `crates/backend_core/src/`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate the parallel test race on process-global `NEBULOUS_CONFIG_DIR` in `credential_hygiene.rs` and ensure `fetch_repo_with_auth_does_not_double_retry_auth_failure` fails if the mock 401 server is never contacted.

Contract & Behavior:
  1. `crates/backend_core/tests/credential_hygiene.rs`:
     - Define a module-level `static CONFIG_DIR_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());` (handling lock poisoning via `unwrap_or_else(|e| e.into_inner())` so one panicking test does not cascade).
     - Guard every reader and mutator of `NEBULOUS_CONFIG_DIR` / `nebulous_config_dir()` in `credential_hygiene.rs` with `CONFIG_DIR_ENV_LOCK`, including:
       - `vault_ssh_key_is_used_from_memory_and_ssh_cache_is_never_created` (hold the lock from before reading `nebulous_config_dir()` through the final `global_cache.exists()` assertion).
       - `vault_only_manager_does_not_fall_back_to_global_keyring_store` (promote its env guard to a reusable module-level guard struct that acquires `CONFIG_DIR_ENV_LOCK` before reading/setting `NEBULOUS_CONFIG_DIR` and restores the previous env value inside `Drop` before releasing the mutex guard).
     - Keep all existing assertions in both tests intact.
  2. `crates/backend_core/tests/git_safety.rs`:
     - In `fetch_repo_with_auth_does_not_double_retry_auth_failure`, replace the `assert!(observed <= 1, ...)` check with `assert_eq!(observed, 1, ...)` so `observed == 0` (server never contacted) fails the test and `observed > 1` (double retry) fails the test.

Must still work:
  - All existing tests in `credential_hygiene` and `git_safety` pass under parallel `cargo test --workspace` execution without flakiness.
  - Cross-platform compilation under Linux, macOS, and Windows with `-D warnings` (no unused imports or dead-code warnings).

Drops: none

Tests:
  - `vault_ssh_key_is_used_from_memory_and_ssh_cache_is_never_created` and `vault_only_manager_does_not_fall_back_to_global_keyring_store` in `credential_hygiene.rs`: run concurrently in the same test binary while holding `CONFIG_DIR_ENV_LOCK` -> both pass without seeing each other's `NEBULOUS_CONFIG_DIR`.
  - `fetch_repo_with_auth_does_not_double_retry_auth_failure` in `git_safety.rs`: runs `fetch_repo_with_auth` against the local 401 mock HTTP listener -> `result.is_err()` and `assert_eq!(observed, 1, ...)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'static CONFIG_DIR_ENV_LOCK' crates/backend_core/tests/credential_hygiene.rs && grep -qE 'observed, 1' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 55B: Add `allow_strip_passphrase` policy variants to `KeyPairManager::import_ssh_key_file` and `TrackerStorage::import_ssh_keypair` (`BUG-0042`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55B: Add `KeyPairManager::import_ssh_key_file_with_policy` and `TrackerStorage::import_ssh_keypair_with_policy` so every SSH import entry point supports `allow_strip_passphrase` policy gating (`BUG-0042`). (Advances: BUG-0042)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/crypto/keys.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/keys.rs:126-210 (KeyPairManager::import_ssh_keypair, import_ssh_keypair_with_policy, import_ssh_key_file)
  - crates/backend_core/src/crypto/keys.rs:380-424 (TrackerStorage::keypair_manager, import_ssh_keypair, delete_ssh_keypair)
  - crates/backend_core/tests/credential_hygiene.rs:537-620 (import_ssh_keypair_with_policy_guards_passphrase_stripping)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change the signatures or default behavior of existing `import_ssh_keypair` or `import_ssh_key_file` methods.

[PRE_GATE]
grep -qE 'static CONFIG_DIR_ENV_LOCK' crates/backend_core/tests/credential_hygiene.rs

[MUTATION_SPEC]
Goal: Expose policy-guarded SSH key import variants on both `KeyPairManager` (file path) and `TrackerStorage` (project-bound credential account) with identical passphrase-stripping semantics to `KeyPairManager::import_ssh_keypair_with_policy`.

Contract & Behavior:
  1. `crates/backend_core/src/crypto/keys.rs`:
     - Add `pub fn import_ssh_key_file_with_policy(&self, account: &str, private_key_path: impl AsRef<Path>, passphrase: Option<&str>, allow_strip_passphrase: bool) -> Result<SshKeyPairRecord>` on `KeyPairManager`:
       - Reads `private_key_path` into `Zeroizing<String>` (returning `TrackerError::Io { path, source }` on read failure) and delegates to `self.import_ssh_keypair_with_policy(account, &raw, passphrase, allow_strip_passphrase)`.
     - Update `KeyPairManager::import_ssh_key_file` to delegate to `self.import_ssh_key_file_with_policy(account, private_key_path, passphrase, true)` (preserving existing signature and behavior).
     - Add `pub fn import_ssh_keypair_with_policy(&self, private_key_openssh: &str, passphrase: Option<&str>, allow_strip_passphrase: bool) -> Result<SshKeyPairRecord>` on `TrackerStorage`:
       - Resolves `account = self.require_credential_account()?` and `manager = self.keypair_manager()?`, then delegates to `manager.import_ssh_keypair_with_policy(&account, private_key_openssh, passphrase, allow_strip_passphrase)`.
     - Update `TrackerStorage::import_ssh_keypair` to delegate to `self.import_ssh_keypair_with_policy(private_key_openssh, passphrase, true)` (preserving existing signature and behavior).
  2. Policy invariants (inherited from `KeyPairManager::import_ssh_keypair_with_policy`):
     - Encrypted OpenSSH key with `allow_strip_passphrase == false` returns `Err(TrackerError::ValidationError(_))` mentioning `allow_strip_passphrase` and does not persist anything to the vault/keyring.
     - Encrypted OpenSSH key with `allow_strip_passphrase == true` and valid passphrase decrypts, persists, and returns `Ok(record)` with `record.passphrase_stripped == true`.
     - Unencrypted OpenSSH key with `allow_strip_passphrase == false` succeeds with `record.passphrase_stripped == false`.

Must still work:
  - Existing `KeyPairManager::import_ssh_key_file`, `KeyPairManager::import_ssh_keypair`, `KeyPairManager::import_ssh_keypair_with_policy`, and `TrackerStorage::import_ssh_keypair` callers and tests remain untouched and green.
  - `TrackerStorage::import_ssh_keypair_with_policy` tests must isolate `NEBULOUS_CONFIG_DIR` under `CONFIG_DIR_ENV_LOCK` and clean up any stored test account via `delete_ssh_keypair()` so host keyrings are never polluted.

Drops: none

Tests:
  - `import_ssh_key_file_with_policy_guards_passphrase_stripping` in `crates/backend_core/tests/credential_hygiene.rs`: writes an encrypted OpenSSH key and an unencrypted OpenSSH key to a `TempDir`, calls `KeyPairManager::vault_only(...).import_ssh_key_file_with_policy(...)` -> rejects encrypted key when `allow_strip_passphrase == false` (`ValidationError`, `!has_ssh_keypair`), accepts encrypted key when `allow_strip_passphrase == true` (`passphrase_stripped == true`), and accepts unencrypted key when `allow_strip_passphrase == false` (`passphrase_stripped == false`).
  - `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping` in `crates/backend_core/tests/credential_hygiene.rs`: under `CONFIG_DIR_ENV_LOCK` with `NEBULOUS_CONFIG_DIR` pointing at a `TempDir`, binds a reserved test account (`testuser/policy_storage`), calls `storage.import_ssh_keypair_with_policy(...)` -> rejects encrypted key with `allow_strip_passphrase == false` (`ValidationError`, key not persisted), accepts encrypted key with `allow_strip_passphrase == true` (`passphrase_stripped == true`), accepts unencrypted key with `allow_strip_passphrase == false` (`passphrase_stripped == false`), and deletes the test keypair on cleanup.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub fn import_ssh_key_file_with_policy\(' crates/backend_core/src/crypto/keys.rs && grep -qE 'pub fn import_ssh_keypair_with_policy\(' crates/backend_core/src/crypto/keys.rs && grep -qE 'fn import_ssh_key_file_with_policy_guards_passphrase_stripping' crates/backend_core/tests/credential_hygiene.rs && grep -qE 'fn tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 55C: Share `storage::atomic::is_temp_atomic_path` between `git_sync` and `workflow::assist` (`BUG-0047`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55C: Move `is_temp_atomic_path` into `storage::atomic` as a shared `pub(crate)` helper and use it in `workflow::assist::infer_scope_from_git_dirty_files` instead of `norm.contains(".tmp.")` (`BUG-0047`). (Advances: BUG-0047)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/atomic.rs
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/workflow/assist.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/atomic.rs:182-223 (create_unique_temp_file temp filename format)
  - crates/backend_core/src/git_sync/mod.rs:610-645 (is_temp_atomic_path, temp_atomic_filter)
  - crates/backend_core/src/git_sync/mod.rs:2346-2359 (is_temp_atomic_path_only_matches_atomic_temp_suffix)
  - crates/backend_core/src/workflow/assist.rs:886-937 (infer_scope_from_git_dirty_files)
  - crates/backend_core/tests/workflow_integration.rs:1672-1775 (test_infer_scope_from_context_all_priority_levels)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change atomic temp filename generation in `create_unique_temp_file` or touch `watcher/mod.rs`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure legitimate workspace files containing `.tmp.` (such as `crates/backend_core/src/foo.tmp.rs`) participate in git-based scope inference while Nebulous atomic write temps (`.<name>.tmp.<pid>.<seq>`) are still skipped using one shared matcher.

Contract & Behavior:
  1. `crates/backend_core/src/storage/atomic.rs`:
     - Export `pub(crate) fn is_temp_atomic_path(path: &str) -> bool` with the exact predicate matching Nebulous atomic temp basenames (`.tmp.<digits>.<digits>` at the end of the basename, handling both `/` and `\` separators; rejecting non-atomic names like `src/foo.tmp.rs`, `src/notes.tmp.txt`, `.tmp.abc.def`).
  2. `crates/backend_core/src/git_sync/mod.rs`:
     - Remove the duplicate private `fn is_temp_atomic_path` definition and import `crate::storage::atomic::is_temp_atomic_path`.
     - Keep all existing callers (`temp_atomic_filter`, status/staging checks) and the existing unit test `is_temp_atomic_path_only_matches_atomic_temp_suffix` passing unchanged.
  3. `crates/backend_core/src/workflow/assist.rs`:
     - Import `crate::storage::atomic::is_temp_atomic_path`.
     - In `infer_scope_from_git_dirty_files`, replace `norm.contains(".tmp.")` with `is_temp_atomic_path(&norm)` so legitimate `.tmp.` workspace files are matched against scopes while Nebulous atomic temp files are skipped.

Must still work:
  - `test_infer_scope_from_context_all_priority_levels` and `whats_next_inferred_scope_matches_infer_scope_from_context` in `workflow_integration.rs`.
  - `is_temp_atomic_path_only_matches_atomic_temp_suffix` in `git_sync/mod.rs`.
  - `.tracker` and `.tracker/...` paths remain ignored by `infer_scope_from_git_dirty_files`.

Drops: none

Tests:
  - `infer_scope_includes_non_atomic_tmp_files_and_skips_atomic_temp_files` in `crates/backend_core/tests/workflow_integration.rs`: initializes a git-backed tracker with two non-inbox scopes (`backend_core` targeting `crates/backend_core` and `cli_app` targeting `crates/cli_app`, clean initial commit); creates only `crates/backend_core/src/foo.tmp.rs` -> `storage.infer_scope_from_context(None)` returns `"backend_core"`; removes `foo.tmp.rs` and creates only an atomic temp file `crates/backend_core/.item.toml.tmp.1234.5` -> `storage.infer_scope_from_context(None)` skips it and returns `"inbox"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub\(crate\) fn is_temp_atomic_path\(' crates/backend_core/src/storage/atomic.rs && grep -qE 'is_temp_atomic_path' crates/backend_core/src/workflow/assist.rs && grep -qE 'fn infer_scope_includes_non_atomic_tmp_files_and_skips_atomic_temp_files' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 55D: Add `HEAD` CAS protection and surface doc-rollback errors in `git_commit_documented` (`BUG-0041`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55D: Replace unconditional force ref update in `git_commit_documented` (`auto_append_to_desc`) with `HEAD` compare-and-swap protection and surface rollback errors if restoring `.tracker/` fails (`BUG-0041`). (Advances: BUG-0041)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/tests/git_safety.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:2081-2251 (TrackerStorage::git_commit_documented)
  - crates/backend_core/src/workflow/lifecycle.rs:639-668 (rollback_close_and_commit error-surfacing pattern)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `DocumentedCommitInput`, `DocumentedCommitOutcome`, or non-auto-append commit semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Prevent `git_commit_documented` (when `auto_append_to_desc` is enabled) from silently overwriting concurrent commits on the branch or detached `HEAD`, and surface any `.tracker/` rollback errors instead of discarding them.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs` — `HEAD` compare-and-swap in `git_commit_documented`:
     - Capture the initial `HEAD` symbolic target (`Option<String>`) alongside `parent_commit` before writing commits.
     - Extract a testable helper (e.g., `advance_head_cas`) used by the `auto_append_to_desc` path when advancing the ref to `doc_commit_oid`:
       - Re-read `HEAD` and verify its symbolic target still matches the initial target; if `HEAD` switched branches or toggled attached/detached state, return `Err(TrackerError::GitError(_))` without modifying any ref.
       - When `expected_parent_oid` is `Some(parent_oid)`: atomically update the target ref (`symbolic` branch ref, or `"HEAD"` when detached) using `repo.reference_matching(target_ref, new_oid, true, parent_oid, log_message)`; if the ref moved concurrently, fail with `TrackerError::GitError` and leave the concurrent commit intact.
       - When `expected_parent_oid` is `None` (unborn branch): require a symbolic branch target and create it with `repo.reference(symbolic, new_oid, false, log_message)` (`force = false`) so a concurrently created branch is never overwritten.
  2. `crates/backend_core/src/git_sync/mod.rs` — rollback error surfacing on `doc_result` failure:
     - Extract a testable helper (e.g., `rollback_documented_fix`) invoked in the `Err(err)` arm of `doc_result`.
     - Restore `item.toml`/`desc.md` (`write_item_detail`) and parent indexes (`sync_parent_indexes_for_item`), collecting any errors from either call instead of discarding them with `let _ =`.
     - If both rollback steps succeed, return the original `err`. If either rollback step fails, return `TrackerError::GitError` containing both the original error message and every rollback error message (matching the pattern in `lifecycle.rs::rollback_close_and_commit`).

Must still work:
  - Normal `git_commit_documented` commits with `auto_append_to_desc = true` on symbolic branches, detached `HEAD`, and unborn initial repositories.
  - All existing `git_safety` and `workflow_integration` documented-commit tests.

Drops: none

Tests:
  - `advance_head_cas_rejects_concurrent_head_move_and_branch_switch` in `crates/backend_core/src/git_sync/mod.rs` (`mod tests`): exercises the CAS helper against a real `git2::Repository` for (a) concurrent commit on same branch -> returns `Err` and leaves the concurrent commit at `HEAD`, (b) `HEAD` switched to another branch -> returns `Err` and leaves both branches untouched, (c) unborn branch already created concurrently -> returns `Err` and preserves the existing branch commit, and (d) matching symbolic branch, matching detached `HEAD`, and matching unborn branch -> all succeed and advance `HEAD`.
  - `rollback_documented_fix_surfaces_rollback_errors` in `crates/backend_core/src/git_sync/mod.rs` (`mod tests`): initializes a tracker with an item, replaces `.tracker` with a regular file (deterministic across OSes and root), calls the doc rollback helper with a simulated `TrackerError::GitError` -> returned `TrackerError::GitError` includes the original error and both rollback errors (item detail + parent index sync).
  - `git_commit_documented_rolls_back_doc_edit_when_ref_update_fails` in `crates/backend_core/tests/git_safety.rs`: creates a lockfile at `<git_dir>/<symbolic_head_ref>.lock` (resolved dynamically from `HEAD`, never hardcoding `main`/`master`) so ref update fails inside `doc_result` after `write_item_detail`, calls `storage.git_commit_documented(...)` with `auto_append_to_desc = true` and a linked `item_id` -> returns `Err`, `HEAD` is unchanged, and `item.toml` (`history.previous_fixes`) plus `desc.md` match the pre-call snapshot.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'reference_matching' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn advance_head_cas_rejects_concurrent_head_move_and_branch_switch' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn rollback_documented_fix_surfaces_rollback_errors' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn git_commit_documented_rolls_back_doc_edit_when_ref_update_fails' crates/backend_core/tests/git_safety.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 55E: Skip `.tracker/` rollback in `close_item_and_commit` when `HEAD` already advanced (`BUG-0043`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55E: Guard `close_item_and_commit` rollback on whether `HEAD` actually changed so post-commit index sync failures never revert `.tracker/` on disk behind a committed `HEAD` (`BUG-0043`). (Advances: BUG-0043)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/workflow/lifecycle.rs
READ_ONLY_REFS:
  - crates/backend_core/src/workflow/lifecycle.rs:567-668 (close_item_and_commit, rollback_close_and_commit)
  - crates/backend_core/src/workflow/lifecycle.rs:1170-1297 (init_git_tracker, close_item_and_commit tests)
  - crates/backend_core/src/git_sync/mod.rs:2081-2251 (git_commit_documented, sync_user_index_paths call)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `close_item_and_commit`'s public signature or alter rollback behavior when `HEAD` did not advance.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure `close_item_and_commit` never leaves `.tracker/` on disk rolled back to `open` while `HEAD` already contains the closing commit(s) if a post-commit step such as `sync_user_index_paths` fails.

Contract & Behavior:
  1. `crates/backend_core/src/workflow/lifecycle.rs` (`TrackerStorage::close_item_and_commit`):
     - Inside `self.with_write_lock`, after `validate_documented_commit` succeeds and before mutating `.tracker/` or calling `git_commit_documented`, record `head_before: Option<git2::Oid>` from the discovered repository (`repo.head().ok().and_then(|h| h.peel_to_commit().ok()).map(|c| c.id())`).
     - When `commit_result` returns `Err(commit_err)`:
       - Re-read `head_after: Option<git2::Oid>` from the repository.
       - If `head_after != head_before` (including unborn `None` -> `Some(oid)`):
         - Do **not** call `rollback_close_and_commit`; preserve the closed/merged `.tracker/` state on disk and keep the stopped timer stopped so disk matches `HEAD`.
         - Return `Err(TrackerError::GitError(_))` stating that `HEAD` already advanced (including the new short SHA when available), `.tracker/` on disk was preserved rather than rolled back, and including the underlying `commit_err` message.
       - If `head_after == head_before`:
         - Call `self.rollback_close_and_commit(&loc, &detail_snapshot, timer_snapshot.as_ref(), commit_err)` exactly as before.

Must still work:
  - `close_item_and_commit_waits_for_write_lock` and `close_item_and_commit_surfaces_rollback_failure` in `lifecycle.rs`.
  - Normal `close_item_and_commit` (`neb done -c`) success path and pre-commit rollback path (e.g., validation failure or ref-update failure).

Drops: none

Tests:
  - `close_item_and_commit_preserves_tracker_when_head_already_advanced` in `crates/backend_core/src/workflow/lifecycle.rs` (`mod tests`): uses `init_git_tracker()`, starts a timer on `BUG-0001`, creates `.git/index.lock` so `git_commit_documented` advances `HEAD` and then fails in `sync_user_index_paths`, calls `storage.close_item_and_commit("BUG-0001", "resolve bug after commit", None, false, &[])` -> returns `Err(TrackerError::GitError(msg))` mentioning both `HEAD` advancing and the underlying index failure, `HEAD` has advanced with the closing commit, `BUG-0001` remains `ItemStatus::Closed` on disk, and `read_active_timer()` is `None` (timer not restored).
  - `close_item_and_commit_rolls_back_when_head_did_not_advance` in `crates/backend_core/src/workflow/lifecycle.rs` (`mod tests`): uses `init_git_tracker()`, starts a timer on `BUG-0001`, resolves the current symbolic branch from `HEAD` and creates `<git_dir>/<symbolic_ref>.lock` so `git_commit_documented` fails before advancing `HEAD`, calls `storage.close_item_and_commit(...)` -> returns `Err`, `HEAD` is unchanged, `BUG-0001` is restored to `ItemStatus::Open` on disk, and `read_active_timer()` still returns the active timer on `BUG-0001`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn close_item_and_commit_preserves_tracker_when_head_already_advanced' crates/backend_core/src/workflow/lifecycle.rs && grep -qE 'fn close_item_and_commit_rolls_back_when_head_did_not_advance' crates/backend_core/src/workflow/lifecycle.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 55F: Roll back tracking-item mutations in MCP `tool_record_rolling_update` on manifest write failure (`BUG-0054`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 55F: Persist component dependency and rolling-update changes in one manifest write inside MCP `tool_record_rolling_update` and roll back newly created or edited tracking items if writing the manifest fails (`BUG-0054`). (Advances: BUG-0054)

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/mcp/mod.rs:1879-2005 (McpServer::tool_record_rolling_update)
  - crates/backend_core/src/ingestion/mod.rs:536-649 (read_component_manifest, write_component_manifest)
  - crates/backend_core/src/ingestion/mod.rs:800-828 (record_component_rolling_update)
  - crates/backend_core/tests/mcp_protocol.rs:977-1045 (record_rolling_update_does_not_mutate_manifest_when_create_item_fails)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change the MCP `record_rolling_update` JSON schema, tool name, response keys, or `TrackerStorage::record_component_rolling_update` public API.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Guarantee MCP `record_rolling_update` leaves neither an orphaned tracking item (and incremented `project.toml` counter) nor an orphaned `desc.md` append if persisting `nebulous.component.toml` fails after the tracking-item step.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs` (`McpServer::tool_record_rolling_update`, inside `storage.with_write_lock`):
     - Snapshot rollback state before mutating tracking items:
       - Existing `tracked_item_id` branch: snapshot `(loc, original_description_markdown)` before calling `storage.write_item_desc(...)`.
       - `create_tracking_item` branch: snapshot `project.counters` (`storage.read_project()?.counters`) before calling `storage.create_item(...)`, and retain the created `ItemLocation`.
     - Apply both the dependency upsert (insert missing `ComponentDependency` or update existing matching dependency's `current_version = new_ver`) and `manifest.rolling_updates.push(entry)` in memory, then persist with a single `storage.write_component_manifest(&manifest)` call (and read back or normalize `updated_manifest` so the returned JSON matches the persisted manifest identically to before).
     - If persisting the component manifest fails:
       - If a new tracking item was created in this call: remove its item directory (`storage.item_dir(&loc.phase_id, &loc.scope_id, &loc.stub.id)`), restore `project.toml` `counters` to the pre-create snapshot via `storage.write_project`, and run `storage.reconcile_indexes()` so `scope.toml` and `phase.toml` contain zero trace of the rolled-back item.
       - If an existing item's `desc.md` was appended in this call: restore `original_description_markdown` via `storage.write_item_desc(...)`.
       - Collect any rollback failure(s) instead of ignoring them; if rollback also fails, return an error containing both the original manifest-write error and all rollback failure details.

Must still work:
  - `record_rolling_update_does_not_mutate_manifest_when_create_item_fails` in `mcp_protocol.rs` (pre-manifest failure still leaves `nebulous.component.toml` and `project.toml` byte-identical).
  - `record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral` and lock-contention tests in `mcp_protocol.rs`.
  - Response JSON shape (`component_id`, `tracked_item_id`, `item_id`, `rolling_update`, `component`) and existing dependency `current_version` updates on success.

Drops: none

Tests:
  - `record_rolling_update_rolls_back_created_item_when_manifest_write_fails` in `crates/backend_core/tests/mcp_protocol.rs`: registers component `deploy`, replaces `deploy/nebulous.component.toml` with a directory so `read_component_manifest` falls back to `project.toml` while `write_component_manifest` fails deterministically cross-platform; calls MCP `record_rolling_update` (`create_tracking_item: true`) -> returns error, `storage.load_index()` reports zero items, `project.counters` (`bug`, `feature`, `task`) are all `0`, no item directory remains on disk, and `deploy`'s `dependencies` and `rolling_updates` in `project.toml` remain empty.
  - `record_rolling_update_rolls_back_desc_edit_when_manifest_write_fails` in `crates/backend_core/tests/mcp_protocol.rs`: registers component `deploy`, creates `BUG-0001` and captures its `desc.md` bytes, replaces `deploy/nebulous.component.toml` with a directory, calls MCP `record_rolling_update` with `tracked_item_id: "BUG-0001"` -> returns error, `BUG-0001`'s `desc.md` is byte-for-byte identical to the pre-call snapshot, and `deploy`'s `dependencies` and `rolling_updates` remain empty.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn record_rolling_update_rolls_back_created_item_when_manifest_write_fails' crates/backend_core/tests/mcp_protocol.rs && grep -qE 'fn record_rolling_update_rolls_back_desc_edit_when_manifest_write_fails' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 38 Step Contracts

### STEP 56A: Isolate `credential_hygiene.rs` policy storage test from host OS keyring (`BUG-0065`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56A: Set NEBULOUS_DISABLE_KEYRING=1 under CONFIG_DIR_ENV_LOCK in tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping so policy import tests stay isolated to the tempdir vault (Advances: BUG-0065).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/mod.rs:347-374 (SecureStorage::with_config_dir)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify production crypto/keyring code or weaken existing policy assertions.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Running `cargo test` on a host with an active OS keyring never writes or deletes `ssh_priv:testuser/policy_storage` or `ssh_pub:testuser/policy_storage` in the real host keyring.

Contract & Behavior:
  1. `ConfigDirEnvGuard` (`crates/backend_core/tests/credential_hygiene.rs`):
     - Keep `ConfigDirEnvGuard::set(value)` preserving its existing `NEBULOUS_CONFIG_DIR` synchronization under `CONFIG_DIR_ENV_LOCK`.
     - Add `ConfigDirEnvGuard::set_vault_only(value: impl AsRef<std::ffi::OsStr>) -> Self` that holds `CONFIG_DIR_ENV_LOCK`, saves both prior `NEBULOUS_CONFIG_DIR` and prior `NEBULOUS_DISABLE_KEYRING`, sets `NEBULOUS_CONFIG_DIR` to `value` and `NEBULOUS_DISABLE_KEYRING` to `"1"`, and restores/removes both variables in `Drop`.
  2. `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping`:
     - Switch its guard from `ConfigDirEnvGuard::set(&cfg_dir)` to `ConfigDirEnvGuard::set_vault_only(&cfg_dir)`.
     - Immediately after constructing `storage` and binding `"testuser/policy_storage"`, assert `!storage.keypair_manager().expect("keypair_manager").storage().uses_keyring()` so the test fails if keyring isolation ever regresses.
     - Retain `KeypairCleanupGuard` and all existing refusal, stripped-import, unencrypted-import, and cleanup assertions.

Must still work:
  - `vault_only_manager_does_not_fall_back_to_global_keyring_store` and all other tests in `crates/backend_core/tests/credential_hygiene.rs`.
  - Clean restoration of `NEBULOUS_CONFIG_DIR` and `NEBULOUS_DISABLE_KEYRING` even if a test panics (via `Drop`).

Drops: none

Tests:
  - `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping`: uses `ConfigDirEnvGuard::set_vault_only(&cfg_dir)`, asserts `!storage.keypair_manager().unwrap().storage().uses_keyring()`, and verifies refused/stripped/unencrypted `import_ssh_keypair_with_policy` flows operate exclusively against the tempdir vault.
  - `config_dir_env_guard_set_vault_only_restores_disable_keyring`: captures pre-existing `NEBULOUS_DISABLE_KEYRING` under the guard lifecycle, verifies `NEBULOUS_DISABLE_KEYRING == "1"` and `!SecureStorage::new().unwrap().uses_keyring()` while the guard is live, and verifies `NEBULOUS_DISABLE_KEYRING` is restored to its exact prior state after drop.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'NEBULOUS_DISABLE_KEYRING' crates/backend_core/tests/credential_hygiene.rs && grep -qE 'fn config_dir_env_guard_set_vault_only_restores_disable_keyring' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 56B: Tighten `is_temp_atomic_path` and share it with `watcher::mod` (`BUG-0063`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56B: Require a leading dot and non-empty filename stem in storage::atomic::is_temp_atomic_path and reuse it in watcher::mod so non-hidden and empty-name .tmp.<digits>.<digits> files are never ignored (Advances: BUG-0063).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/storage/atomic.rs
  - crates/backend_core/src/watcher/mod.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:400-415,620-630,2401-2413 (is_temp_atomic_path callers and unit test)
  - crates/backend_core/src/workflow/assist.rs:905-925 (infer_scope_from_git_dirty_files)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter create_unique_temp_file's filename format (.<file_name>.tmp.<pid>.<seq>).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Only genuine Nebulous atomic temp files matching `.<name>.tmp.<pid>.<seq>` (leading `.` and non-empty `<name>`) are skipped by `git_sync`, `workflow::assist`, and `watcher`, while regular workspace files such as `src/report.tmp.2026.01`, `data.tmp.1.2`, and `.tmp.1.2` are never ignored.

Contract & Behavior:
  1. `crates/backend_core/src/storage/atomic.rs`:
     - Tighten `pub(crate) fn is_temp_atomic_path(path: &str) -> bool`:
       - Extract `basename` after the last `/` or `\`.
       - Split off `.<seq>` and `.<pid>` from the right; both `pid` and `seq` must be non-empty ASCII digits.
       - Require the remaining `prefix` to start with `.`, end with `.tmp`, and contain a non-empty `<name>` between the leading `.` and `.tmp` (for example, `prefix.strip_prefix('.').and_then(|s| s.strip_suffix(".tmp")).is_some_and(|name| !name.is_empty())`).
       - Dotfiles written atomically (e.g., `..gitignore.tmp.12.3`, where `<name>` is `.gitignore`) must still return `true`.
       - Non-hidden files (e.g., `src/report.tmp.2026.01`, `data.tmp.1.2`) and empty-name files (e.g., `.tmp.1.2`, `dir/.tmp.99.1`) must return `false`.
     - Add cross-platform unit tests in a `#[cfg(test)]` module (not gated by `#[cfg(all(test, unix))]`) so they compile and run on Linux, macOS, and Windows.
  2. `crates/backend_core/src/watcher/mod.rs`:
     - Update `is_atomic_temp_file(path: &Path) -> bool` to extract `path.file_name().and_then(|n| n.to_str())` and delegate to `crate::storage::atomic::is_temp_atomic_path` instead of `name.contains(".tmp.")`.
     - Add a cross-platform `#[cfg(test)]` unit test (outside `#[cfg(all(test, unix))] mod echo_path_tests`) proving `is_atomic_temp_file` matches only the strict format.
  3. `crates/backend_core/tests/workflow_integration.rs`:
     - Add an integration test proving `TrackerStorage::infer_scope_from_context` still maps dirty `report.tmp.2026.01` and `.tmp.1.2` workspace files to their owning scope while skipping real `.item.toml.tmp.1234.5` atomic temp files.

Must still work:
  - `git_sync::tests::is_temp_atomic_path_only_matches_atomic_temp_suffix`, all `git_sync` staging/status filters, `watcher_integration` tests, and existing `workflow_integration` scope-inference tests.

Drops: none

Tests:
  - `is_temp_atomic_path_requires_leading_dot_and_non_empty_name` (in `crates/backend_core/src/storage/atomic.rs`, cross-platform `#[cfg(test)]`): checks `true` for `.item.toml.tmp.1234.5`, `.tracker/.project.toml.tmp.99.1`, `.tracker\.project.toml.tmp.99.1`, `..gitignore.tmp.12.3`, and `false` for `src/report.tmp.2026.01`, `data.tmp.1.2`, `.tmp.1.2`, `dir/.tmp.12.3`, `.tmp.abc.def`, `src/foo.tmp.rs`.
  - `watcher_atomic_temp_file_matches_only_nebulous_temp_format` (in `crates/backend_core/src/watcher/mod.rs`, cross-platform `#[cfg(test)]`): checks `is_atomic_temp_file` returns `true` for `.item.toml.tmp.42.7` and `..gitignore.tmp.42.7`, and `false` for `report.tmp.2026.01`, `.tmp.42.7`, and `notes.tmp.txt`.
  - `infer_scope_from_context_keeps_non_hidden_and_empty_name_tmp_digit_files` (in `crates/backend_core/tests/workflow_integration.rs`): initializes a git repo with scope `backend_core` targeting `crates/backend_core`; creates dirty `crates/backend_core/src/report.tmp.2026.01` -> `infer_scope_from_context(None)` returns `"backend_core"`; replaces it with `crates/backend_core/src/.tmp.1.2` -> returns `"backend_core"`; replaces it with `crates/backend_core/.item.toml.tmp.1234.5` -> returns `"inbox"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'is_temp_atomic_path' crates/backend_core/src/watcher/mod.rs && grep -qE 'fn is_temp_atomic_path_requires_leading_dot_and_non_empty_name' crates/backend_core/src/storage/atomic.rs && grep -qE 'fn watcher_atomic_temp_file_matches_only_nebulous_temp_format' crates/backend_core/src/watcher/mod.rs && grep -qE 'fn infer_scope_from_context_keeps_non_hidden_and_empty_name_tmp_digit_files' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 56C: Route `git_commit_documented`'s `else` branch and `stage_and_commit_tracker` through `advance_head_cas` (`BUG-0064`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56C: Use advance_head_cas in git_commit_documented's else branch and stage_and_commit_tracker so concurrent branch switches pointing at the same parent commit are rejected instead of advancing the wrong branch (Advances: BUG-0064).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/git_safety.rs:550-720 (documented commit integration tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public signatures of stage_and_commit_tracker or TrackerStorage::git_commit_documented.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Neither `stage_and_commit_tracker` nor `git_commit_documented` (whether `auto_append_to_desc` is true or false, or `item_id` is `None`) can silently advance a concurrently switched branch that points to the same parent commit.

Contract & Behavior:
  1. `stage_and_commit_tracker` (`crates/backend_core/src/git_sync/mod.rs`):
     - Read `head_ref = repo.find_reference("HEAD")?`, capture `initial_head_symbolic = head_ref.symbolic_target()?.map(str::to_string)` and `parent_commit = head_ref.peel_to_commit().ok()` before building the staging tree.
     - Build the commit object with `repo.commit(None, &sig, &sig, commit_msg, &tree, &parents)?` (never `Some("HEAD")`), then advance `HEAD` through `advance_head_cas(&repo, initial_head_symbolic.as_deref(), parent_commit.as_ref().map(git2::Commit::id), commit_oid, commit_msg)?` before calling `sync_user_index_paths`.
  2. `TrackerStorage::git_commit_documented` `else` branch (`auto_append_to_desc == false` or `item_id == None`):
     - Build the commit object with `repo.commit(None, &sig, &sig, &commit_message, &tree, &parents)?` (never `Some("HEAD")`), then advance `HEAD` through `advance_head_cas(&repo, initial_head_symbolic.as_deref(), parent_commit.as_ref().map(git2::Commit::id), commit_oid, &commit_message)?` before calling `sync_user_index_paths`.
  3. Testability without sleeps:
     - Delegate public `stage_and_commit_tracker` and `git_commit_documented` through private helper(s) taking a pre-advance hook `impl FnOnce(&Repository)` invoked immediately before `advance_head_cas` (passed `|_| {}` in the public entry points) so unit tests can deterministically switch `HEAD` to a sibling branch at the same parent commit without timing races.

Must still work:
  - Unborn branch initial commits, normal symbolic branch commits, and detached `HEAD` commits in both `stage_and_commit_tracker` and `git_commit_documented`.
  - `auto_append_to_desc == true` path in `git_commit_documented`, `rollback_documented_fix`, `git_sync`, and all `git_safety` tests.

Drops: none

Tests:
  - `git_commit_documented_else_branch_rejects_concurrent_branch_switch` (in `crates/backend_core/src/git_sync/mod.rs`): repo on initial branch at `C1` with branch `other` also pointing at `C1`, dirty `.tracker/`, `auto_append_to_desc = false` (and `item_id = None`), pre-advance hook runs `repo.set_head("refs/heads/other")` -> returns `Err(TrackerError::GitError(_))` containing `"HEAD changed concurrently"`, and both the initial branch and `refs/heads/other` remain at `C1`.
  - `stage_and_commit_tracker_rejects_concurrent_branch_switch` (in `crates/backend_core/src/git_sync/mod.rs`): repo on initial branch at `C1` with branch `other` also pointing at `C1` and dirty `.tracker/`, pre-advance hook runs `repo.set_head("refs/heads/other")` -> returns `Err(TrackerError::GitError(_))` containing `"HEAD changed concurrently"`, and both branches remain at `C1`.
  - `stage_and_commit_tracker_and_else_branch_succeed_on_unborn_symbolic_and_detached_head` (in `crates/backend_core/src/git_sync/mod.rs`): verifies `stage_and_commit_tracker` creates commits cleanly on an unborn repo, a symbolic branch, and detached `HEAD`, and `git_commit_documented` (`auto_append_to_desc = false`) creates commits cleanly on symbolic and detached `HEAD`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn git_commit_documented_else_branch_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn stage_and_commit_tracker_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn stage_and_commit_tracker_and_else_branch_succeed_on_unborn_symbolic_and_detached_head' crates/backend_core/src/git_sync/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 56D: Report actual `HEAD` advancement from `git_commit_documented` into `close_item_and_commit` (`BUG-0061`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56D: Have git_commit_documented report whether it actually advanced HEAD and update close_item_and_commit to roll back .tracker/ whenever its own commit did not land on HEAD, even if HEAD moved externally (Advances: BUG-0061).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
  - crates/backend_core/src/workflow/lifecycle.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/commands/mod.rs:1335-1350 (close_item_and_commit caller)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change public signatures of TrackerStorage::git_commit_documented or TrackerStorage::close_item_and_commit.

[PRE_GATE]
grep -qE 'fn git_commit_documented_else_branch_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs

[MUTATION_SPEC]
Goal: `close_item_and_commit` skips `.tracker/` rollback ONLY when its own `git_commit_documented` call actually installed its commit on `HEAD`, and always rolls back `.tracker/` (status, `previous_fixes`, `desc.md`, indexes, and active timer) when any failure occurs before `advance_head_cas` succeeds—even if an external Git operation concurrently moved `HEAD`.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Define `pub(crate) struct DocumentedCommitError` containing:
       - `pub(crate) error: TrackerError`
       - `pub(crate) advanced_head_sha: Option<String>`
     - Add `pub(crate) fn git_commit_documented_reporting_head(&self, input: DocumentedCommitInput) -> std::result::Result<DocumentedCommitOutcome, DocumentedCommitError>` on `TrackerStorage`.
     - Strict invariant: `advanced_head_sha` is `Some(final_commit_sha)` if and only if THIS call's `advance_head_cas` succeeded and a subsequent step (`sync_user_index_paths`) failed. Every error before or inside `advance_head_cas` (validation, staging, doc-update/rollback, CAS mismatch, ref lock) returns `advanced_head_sha: None`.
     - Keep `pub fn git_commit_documented(&self, input: DocumentedCommitInput) -> Result<DocumentedCommitOutcome>` delegating to `self.git_commit_documented_reporting_head(input).map_err(|e| e.error)`.
  2. `crates/backend_core/src/workflow/lifecycle.rs`:
     - Refactor `TrackerStorage::close_item_and_commit` to delegate to a private helper `close_item_and_commit_with` that accepts the commit step closure `FnOnce(&Self, DocumentedCommitInput) -> std::result::Result<DocumentedCommitOutcome, DocumentedCommitError>`, with `close_item_and_commit` passing `|storage, input| storage.git_commit_documented_reporting_head(input)`.
     - Remove the `head_before` / `head_after` OID comparison in `close_item_and_commit`.
     - Errors inside the pre-commit preparation closure (`read_project`, `write_item_manifest`) map to `DocumentedCommitError { error, advanced_head_sha: None }`.
     - When `commit_result` returns `Err(DocumentedCommitError { error: commit_err, advanced_head_sha: Some(short_sha) })`: skip `rollback_close_and_commit` and return `Err(TrackerError::GitError(format!("HEAD already advanced to {short_sha}; .tracker/ on disk was preserved rather than rolled back: {commit_err}")))`.
     - When `commit_result` returns `Err(DocumentedCommitError { error: commit_err, advanced_head_sha: None })`: always run `rollback_close_and_commit(&loc, &detail_snapshot, timer_snapshot.as_ref(), commit_err)`.

Must still work:
  - `close_item_and_commit_preserves_tracker_when_head_already_advanced` (`.git/index.lock` held -> `HEAD` advanced by this call -> item stays `Closed`, timer stays stopped, error contains `"HEAD already advanced to <sha>"` and index/lock cause).
  - `close_item_and_commit_rolls_back_when_head_did_not_advance`, `close_item_and_commit_surfaces_rollback_failure`, `close_item_and_commit_waits_for_write_lock`.
  - CLI `neb done -c` (`crates/nebulous_cli/src/commands/mod.rs:1341`).

Drops: none

Tests:
  - `git_commit_documented_reporting_head_distinguishes_pre_and_post_advance_failures` (in `crates/backend_core/src/git_sync/mod.rs`): tests both `auto_append_to_desc = true` and `false`; when the branch ref lock blocks `advance_head_cas`, returns `Err` with `advanced_head_sha == None`; when `.git/index.lock` blocks `sync_user_index_paths` after `advance_head_cas`, returns `Err` with `advanced_head_sha == Some(head_short_sha)` matching the new `HEAD` commit.
  - `close_item_and_commit_rolls_back_when_external_head_moves_before_commit_fails` (in `crates/backend_core/src/workflow/lifecycle.rs`): initializes a git tracker with `auto_append_to_desc = true`, seeds `BUG-0001` with a prior `PreviousFix` entry and starts an active timer; calls `close_item_and_commit_with` whose commit closure advances `HEAD` with an unrelated external commit `B`, locks the branch ref so `storage.git_commit_documented_reporting_head(input)` genuinely fails before advancing `HEAD`, and returns that `Err` -> returned error does NOT mention `"HEAD already advanced"`, `HEAD` stays at external commit `B`, `BUG-0001` is rolled back to `ItemStatus::Open` with its seeded `previous_fixes` intact, and the active timer on `BUG-0001` is restored.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn git_commit_documented_reporting_head' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn git_commit_documented_reporting_head_distinguishes_pre_and_post_advance_failures' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn close_item_and_commit_rolls_back_when_external_head_moves_before_commit_fails' crates/backend_core/src/workflow/lifecycle.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 56E: Roll back `nebulous.component.toml` on partial `write_component_manifest` failure and fix MCP rollback error variant (`BUG-0062`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56E: Roll back nebulous.component.toml when write_project fails inside TrackerStorage::write_component_manifest and return TrackerError::RawIo instead of ValidationError on combined MCP rolling-update rollback failure (Advances: BUG-0062).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/ingestion/mod.rs
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
READ_ONLY_REFS:
  - crates/backend_core/src/storage/mod.rs:758-841 (write_versioned, read_project, write_project)
  - crates/backend_core/src/error.rs:8-97 (TrackerError)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change MCP tool schemas, JSON response keys, or TrackerError public enum variants.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: A partial failure in `write_component_manifest` (where `nebulous.component.toml` succeeds and `.tracker/project.toml` fails) never leaves `nebulous.component.toml` diverged from `project.toml` (including inside MCP `record_rolling_update`), and combined rollback failures in `tool_record_rolling_update` are reported as persistence I/O errors rather than `ValidationError`.

Contract & Behavior:
  1. `crates/backend_core/src/ingestion/mod.rs` (`TrackerStorage::write_component_manifest`):
     - Keep `validate_identifier("Component", &manifest.id)?` and file/path containment checks first so invalid inputs fail before reading or touching disk.
     - Call `let mut project = self.read_project()?;` before writing `nebulous.component.toml` so an unreadable/missing `project.toml` fails without mutating the component file.
     - Before calling `write_component_file_only(&normalized)`, resolve `manifest_path = self.component_manifest_path(&normalized.relative_path)?` and capture `previous_bytes: Option<Vec<u8>>`:
       - If `fs::symlink_metadata(&manifest_path)` returns `Ok(meta)` with `meta.is_file()`, read its exact bytes (`Some(fs::read(&manifest_path)?)`, mapped to `TrackerError::Io`).
       - If `NotFound` or a non-file entry (e.g., a blocking directory that `write_component_file_only` will reject cleanly), capture `None`.
       - Propagate other metadata errors as `TrackerError::Io`.
     - After `let path = self.write_component_file_only(&normalized)?;`, upsert `normalized` into `project.components` and call `self.write_project(&project)`.
     - If `self.write_project(&project)` fails with `project_err`:
       - When `previous_bytes` is `Some(bytes)`, restore `path` atomically via `atomic_write_bytes(&path, &bytes)`.
       - When `previous_bytes` is `None`, remove `path` via `fs::remove_file(&path)` (ignoring `ErrorKind::NotFound`).
       - If rollback succeeds, return `Err(project_err)`.
       - If rollback fails with `rollback_err`, return `Err(TrackerError::Io { path, source: std::io::Error::other(format!("{project_err}; rollback also failed: {rollback_err}")) })`.
  2. `crates/backend_core/src/mcp/mod.rs` (`tool_record_rolling_update`):
     - When `storage.write_component_manifest(&manifest)` fails and `rollback_errors` is non-empty, return `Err(TrackerError::RawIo(std::io::Error::other(format!("{manifest_err}; rollback also failed: {}", rollback_errors.join("; ")))))` instead of `TrackerError::ValidationError(...)`.

Must still work:
  - Existing `record_rolling_update_rolls_back_created_item_when_manifest_write_fails`, `record_rolling_update_rolls_back_desc_edit_when_manifest_write_fails`, and `record_rolling_update_does_not_mutate_manifest_when_create_item_fails` in `mcp_protocol.rs`.
  - All `write_component_manifest` callers in `storage_integration.rs`, `path_containment.rs`, `ingestion/mod.rs`, `mcp/mod.rs`, and `nebulous_cli`.

Drops: none

Tests:
  - `write_component_manifest_rolls_back_existing_and_new_files_when_project_write_fails` (in `crates/backend_core/src/ingestion/mod.rs`, `#[cfg(test)]`):
    - Existing file case: writes `deploy/nebulous.component.toml`, snapshots its bytes; inside `storage.with_write_lock` warms `read_project()`, replaces `.tracker/project.toml` with a non-empty directory, and calls `write_component_manifest` with an added dependency -> returns `Err` (not `ValidationError`), and `deploy/nebulous.component.toml` is byte-for-byte identical to the snapshot.
    - New file case: restores `.tracker/project.toml`, creates empty directory `fresh/`, inside `storage.with_write_lock` warms `read_project()`, replaces `.tracker/project.toml` with a non-empty directory, and calls `write_component_manifest` for `fresh` -> returns `Err`, and `fresh/nebulous.component.toml` does not exist on disk.
  - `record_rolling_update_restores_component_manifest_and_desc_when_project_write_fails` (in `crates/backend_core/tests/mcp_protocol.rs`): registers `deploy` component, creates `BUG-0001`, snapshots `deploy/nebulous.component.toml` and `BUG-0001/desc.md`; inside `storage.with_write_lock` warms `read_project()`, replaces `.tracker/project.toml` with a non-empty directory, and invokes MCP `record_rolling_update` with `tracked_item_id: "BUG-0001"` -> returns `Err` (not `ValidationError`), and both `deploy/nebulous.component.toml` and `BUG-0001/desc.md` are byte-for-byte identical to their pre-call snapshots.
  - `record_rolling_update_combined_rollback_failure_is_not_validation_error` (in `crates/backend_core/tests/mcp_protocol.rs`): registers `deploy`, replaces `deploy/nebulous.component.toml` with a directory, and creates an unregistered `.tracker/phases/bad_phase/phase.toml` whose `[phase] id = "../invalid"` so `load_index` and `create_item` succeed while `write_component_manifest` fails and `reconcile_indexes()` fails during `CreatedItem` rollback -> MCP `record_rolling_update` (`create_tracking_item: true`) returns `Err(TrackerError::RawIo(_))` (not `ValidationError`) containing `"rollback also failed"` and `"reconcile indexes"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn write_component_manifest_rolls_back_existing_and_new_files_when_project_write_fails' crates/backend_core/src/ingestion/mod.rs && grep -qE 'fn record_rolling_update_restores_component_manifest_and_desc_when_project_write_fails' crates/backend_core/tests/mcp_protocol.rs && grep -qE 'fn record_rolling_update_combined_rollback_failure_is_not_validation_error' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 56F: Update `CHANGELOG.md` `[Unreleased]` for Phase 37–38 hardening fixes

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 56F: Document Phase 37–38 SSH passphrase policy variants, HEAD CAS and rollback hardening, component manifest rollback, and shared atomic-temp path filtering in CHANGELOG.md [Unreleased].

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/keys.rs:300-460 (import_ssh_key_file_with_policy, import_ssh_keypair_with_policy)
  - crates/backend_core/src/git_sync/mod.rs:918-965,2067-2265 (stage_and_commit_tracker, git_commit_documented, advance_head_cas)
  - crates/backend_core/src/workflow/lifecycle.rs:575-675 (close_item_and_commit)
  - crates/backend_core/src/ingestion/mod.rs:610-665 (write_component_manifest)
  - crates/backend_core/src/mcp/mod.rs:2010-2080 (tool_record_rolling_update)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify the [0.1.0] release section or introduce non-neutral terms rejected by scripts/check-neutral.sh.

[PRE_GATE]
grep -qE 'fn config_dir_env_guard_set_vault_only_restores_disable_keyring' crates/backend_core/tests/credential_hygiene.rs && grep -qE 'fn is_temp_atomic_path_requires_leading_dot_and_non_empty_name' crates/backend_core/src/storage/atomic.rs && grep -qE 'fn stage_and_commit_tracker_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn close_item_and_commit_rolls_back_when_external_head_moves_before_commit_fails' crates/backend_core/src/workflow/lifecycle.rs && grep -qE 'fn record_rolling_update_combined_rollback_failure_is_not_validation_error' crates/backend_core/tests/mcp_protocol.rs

[MUTATION_SPEC]
Goal: `CHANGELOG.md` `[Unreleased]` accurately reflects the user-visible and API-visible Phase 37–38 hardening changes ahead of the `v0.2.0` release.

Contract & Behavior:
  1. Keep all existing `## [Unreleased]` and `## [0.1.0]` entries intact.
  2. Add concise, neutral bullets to `## [Unreleased]`:
     - Under `### Added`: `allow_strip_passphrase` policy variants `KeyPairManager::import_ssh_key_file_with_policy` and `TrackerStorage::import_ssh_keypair_with_policy`.
     - Under `### Fixed`:
       - `HEAD` compare-and-swap protection across `git_commit_documented` (documented and plain branches) and `stage_and_commit_tracker`, doc-rollback error surfacing, and accurate `close_item_and_commit` rollback when an external `HEAD` move causes commit failure (preserving `.tracker/` only when `close_item_and_commit` itself advanced `HEAD`).
       - Atomic rollback of `nebulous.component.toml` when `.tracker/project.toml` write fails in `write_component_manifest`, plus single-write manifest updates with full tracking-item rollback and persistence error reporting in MCP `record_rolling_update`.
       - Unified strict `is_temp_atomic_path` filtering (`.<name>.tmp.<pid>.<seq>`) across `git_sync`, `workflow::assist`, and `watcher`.
  3. Keep wording neutral so `scripts/check-neutral.sh` exits 0.

Must still work:
  - Keep a Changelog format, existing `[Unreleased]` bullets, `[0.1.0]` section, and `scripts/check-neutral.sh`.

Drops: none

Tests:
  - Static gate verification via `scripts/check-neutral.sh`, workspace tests, and `CHANGELOG.md` marker greps in `[POST_GATE]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && scripts/check-neutral.sh && grep -qE 'import_ssh_key_file_with_policy' CHANGELOG.md && grep -qE 'write_component_manifest' CHANGELOG.md && grep -qE 'stage_and_commit_tracker' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```


---

## Phase 39: Phase 38 Review Follow-ups & Changelog Sync

### STEP 57A: Strengthen `config_dir_env_guard_set_vault_only_restores_disable_keyring` (`TASK-0196`)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0196`

```text
[STEP_ID]
STEP 57A: Strengthen `config_dir_env_guard_set_vault_only_restores_disable_keyring` so it holds `CONFIG_DIR_ENV_LOCK` continuously and proves restoration from distinct non-`"1"` prior values (unset and `"0"`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/crypto/mod.rs:1-80 (SecureStorage::new, uses_keyring, NEBULOUS_DISABLE_KEYRING)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter production library code or weaken any existing credential hygiene assertions.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `config_dir_env_guard_set_vault_only_restores_disable_keyring` proves that `ConfigDirEnvGuard::set_vault_only` mutates `NEBULOUS_DISABLE_KEYRING` to `"1"` and restores or removes it on `Drop`, even when the test runner starts with `NEBULOUS_DISABLE_KEYRING=1` already set in the ambient environment.

Contract & Behavior:
  1. `crates/backend_core/tests/credential_hygiene.rs`:
     - Factor the env-var save/set/restore logic of `ConfigDirEnvGuard` (lines 29-78) so `ConfigDirEnvGuard::set` and `ConfigDirEnvGuard::set_vault_only` keep their exact existing signatures and locking behavior, while a lock-borrowing or lock-free inner helper allows a test holding `CONFIG_DIR_ENV_LOCK` continuously to exercise the exact same vault-only save/set/restore logic without releasing the lock or deadlocking.
     - Update `config_dir_env_guard_set_vault_only_restores_disable_keyring` so it acquires `CONFIG_DIR_ENV_LOCK` once and installs an outer RAII restore guard for the ambient `NEBULOUS_CONFIG_DIR` and `NEBULOUS_DISABLE_KEYRING` values (guaranteeing restoration even on panic).
     - Under that single lock acquisition, exercise at least two distinct non-`"1"` prior states for `NEBULOUS_DISABLE_KEYRING`:
       a. Unset (`None`): verify `NEBULOUS_DISABLE_KEYRING` becomes `Some("1")`, `NEBULOUS_CONFIG_DIR` becomes the temp `cfg_dir`, and `!SecureStorage::new().expect(...).uses_keyring()` while the inner vault-only guard is live; after drop, verify `NEBULOUS_DISABLE_KEYRING` is `None` (removed) and `NEBULOUS_CONFIG_DIR` is restored to its prior state.
       b. Set to `"0"` (`Some("0")`): verify `NEBULOUS_DISABLE_KEYRING` becomes `Some("1")` and `!SecureStorage::new().expect(...).uses_keyring()` while live; after drop, verify `NEBULOUS_DISABLE_KEYRING` is restored to `Some("0")`.
     - After releasing the outer guard/lock, also smoke-check `ConfigDirEnvGuard::set_vault_only(&cfg_dir)` directly (asserting `NEBULOUS_DISABLE_KEYRING == Some("1")` and `!SecureStorage::new().expect(...).uses_keyring()`) so the locking entry point remains directly covered.

Must still work:
  - All existing tests in `crates/backend_core/tests/credential_hygiene.rs` (including `tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping`) continue to pass in parallel without deadlocks or env-var races, whether `NEBULOUS_DISABLE_KEYRING` is unset, `"0"`, or `"1"` in the runner environment.

Drops: none

Tests:
  - `config_dir_env_guard_set_vault_only_restores_disable_keyring`: under a single `CONFIG_DIR_ENV_LOCK` acquisition with an outer ambient-env restore guard, runs both unset (`None`) and `"0"` prior `NEBULOUS_DISABLE_KEYRING` cases through the vault-only guard -> proves transition to `"1"`, `!uses_keyring()`, and exact restoration/removal on `Drop`, then smoke-checks `ConfigDirEnvGuard::set_vault_only`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn config_dir_env_guard_set_vault_only_restores_disable_keyring' crates/backend_core/tests/credential_hygiene.rs && grep -qE '"0"' crates/backend_core/tests/credential_hygiene.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 57B: Route `pull_repo_with_auth` normal-merge commit through `advance_head_cas` (`BUG-0066`)

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0066`

```text
[STEP_ID]
STEP 57B: Route `pull_repo_with_auth`'s normal-merge commit path through `repo.commit(None, ...)` + `advance_head_cas` so a concurrent branch switch or `HEAD` move cannot advance the wrong branch.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/git_safety.rs:620-865 (existing pull_repo_with_auth rollback and reconcile tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change the public signature of `pull_repo_with_auth` or alter fast-forward pull, dirty-worktree collision checks, or derived-index conflict resolution semantics.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: During a 3-way merge pull in `pull_repo_with_auth`, `HEAD` is advanced only via `advance_head_cas` against the checked-out symbolic branch `refs/heads/{head_branch}` and `local_commit.id()`; a concurrent branch switch or `HEAD` move fails closed and triggers `rollback_merge_checkout`.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs`:
     - Keep `pub fn pull_repo_with_auth(repo_path: impl AsRef<Path>, remote_name: &str, branch: &str, auth: GitAuthMaterial) -> Result<bool>` with its exact signature and behavior on normal runs, delegating to a private helper `pull_repo_with_auth_with_pre_advance_hook(repo_path: &Path, remote_name: &str, branch: &str, auth: GitAuthMaterial, before_advance: impl FnOnce(&Repository)) -> Result<bool>` (matching `stage_and_commit_tracker_with_pre_advance_hook`).
     - In the `analysis.is_normal()` branch (currently lines 1407-1530), replace the direct `repo.commit(Some("HEAD"), &sig, &sig, &msg, &final_tree, &[&local_commit, &remote_commit])?` call with:
       a. Creating the merge commit detached via `repo.commit(None, &sig, &sig, &msg, &final_tree, &[&local_commit, &remote_commit])?`.
       b. Invoking `before_advance(&repo)` immediately before advancing the ref.
       c. Advancing `HEAD` via `advance_head_cas(&repo, Some(refname.as_str()), Some(local_commit.id()), merge_commit_oid, &msg)?`.
     - Because this runs inside the existing `commit_result` closure, any `advance_head_cas` failure (concurrent branch switch, detached `HEAD`, or concurrent tip advance) flows into `rollback_merge_checkout`, restoring the working tree to `local_tree` and returning `Err(TrackerError::GitError(...))` (combining rollback errors if rollback also fails).
     - After this change, no production call site in `crates/backend_core/src/git_sync/mod.rs` calls `repo.commit(Some("HEAD"), ...)`.

Must still work:
  - Fast-forward pulls, normal 3-way merge pulls (with and without `.tracker/` derived-index conflicts), dirty-worktree conflict refusal, and post-checkout rollback on reconcile failure (`crates/backend_core/tests/git_safety.rs`).

Drops: none

Tests:
  - `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` (unit test in `crates/backend_core/src/git_sync/mod.rs` `mod tests`): sets up a local repo and bare `origin` remote with diverged `main` commits (`c_local` editing `local.txt` and `origin/main` `c_remote` editing `remote.txt`) plus a sibling branch `other` pointing at `c_local`; calls `pull_repo_with_auth_with_pre_advance_hook` with a hook that switches `HEAD` to `refs/heads/other` -> returns `Err(TrackerError::GitError)` mentioning concurrent `HEAD` change, neither `refs/heads/main` nor `refs/heads/other` advances past `c_local`, `remote.txt` is rolled back (absent), and `local.txt` retains its `c_local` content; then switches `HEAD` back to `refs/heads/main` and calls `pull_repo_with_auth` -> returns `Ok(true)`, advances `refs/heads/main` to a 2-parent merge commit `[c_local, c_remote]`, and both `local.txt` and `remote.txt` are present.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn pull_repo_with_auth_with_pre_advance_hook' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 57C: Roll back written component manifests on partial failure in `ingest_project_directory` (`BUG-0067`)

* **Recommended Command:** `/goal`
* **Advances:** `BUG-0067`

```text
[STEP_ID]
STEP 57C: Snapshot and roll back already-written `nebulous.component.toml` files in `TrackerStorage::ingest_project_directory` when a later component manifest write or `write_project` fails.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/ingestion/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/storage_integration.rs:1800-1960 (ingestion integration tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `IngestionOptions`, `IngestionReport`, discovery ordering, or `write_component_manifest` behavior.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: When `TrackerStorage::ingest_project_directory` runs with `options.write_manifests == true` and fails either while writing a subsequent component's `nebulous.component.toml` or while persisting `.tracker/project.toml`, every earlier `nebulous.component.toml` modified or created during that call is rolled back to its exact prior on-disk state.

Contract & Behavior:
  1. `crates/backend_core/src/ingestion/mod.rs`:
     - In `TrackerStorage::ingest_project_directory` (under `self.with_write_lock`), when `options.write_manifests` is `true`, track a rollback journal of `(PathBuf, Option<Vec<u8>>)` for each manifest written in the loop:
       - Before writing a component's manifest via `self.write_component_file_only(&manifest)`, resolve its target path via `self.component_manifest_path(&manifest.relative_path)` and snapshot `previous_bytes` via `fs::symlink_metadata` (existing regular file -> `Some(fs::read(...))`; `NotFound` or non-file -> `None`; other metadata/read errors fail and trigger rollback of prior entries).
       - After `self.write_component_file_only(&manifest)` succeeds, record `(written_path, previous_bytes)` in the rollback journal and push `written_path` to `manifests_written`.
     - If any manifest snapshot/write fails mid-loop OR if `self.write_project(&project)` fails after the loop:
       - Roll back every recorded entry in reverse order: restore `Some(bytes)` via `atomic_write_bytes(&path, &bytes)`, and remove `None` via `fs::remove_file(&path)` (ignoring `ErrorKind::NotFound`).
       - Attempt rollback for all recorded entries even if one rollback fails, collecting any rollback error strings.
       - If all rollbacks succeed, return the original persistence error unchanged.
       - If one or more rollbacks fail, return `TrackerError::Io` whose message preserves both the original error and the rollback failure detail(s) (matching `write_component_manifest`'s `"{err}; rollback also failed: ..."` convention).
     - When `options.write_manifests` is `false`, do not snapshot or write any `nebulous.component.toml` files (existing behavior unchanged).
     - Note: `promote_all` runs after `self.write_project(&project)?` has already succeeded and is outside this manifest/project atomicity boundary.

Must still work:
  - Normal `ingest_project_directory` runs with `write_manifests: false`, `write_manifests: true`, `subpath`, and `promote_all: true`.
  - Existing `write_component_manifest` rollback behavior and tests.

Drops: none

Tests:
  - `ingest_project_directory_rolls_back_manifests_on_partial_failure` (unit test in `crates/backend_core/src/ingestion/mod.rs` `mod tests`):
    1. `write_project` failure case: creates two Cargo component directories `alpha/` (with pre-existing `alpha/nebulous.component.toml`) and `beta/` (without a manifest); under `with_write_lock`, warms `read_project()` and replaces `.tracker/project.toml` with a non-empty directory, then calls `ingest_project_directory(IngestionOptions { write_manifests: true, ..Default::default() })` -> returns non-`ValidationError` `Err`, `alpha/nebulous.component.toml` matches its pre-ingest bytes byte-for-byte, and `beta/nebulous.component.toml` does not exist.
    2. Mid-loop manifest write failure case: restores `.tracker/project.toml`, adds a third Cargo component directory `gamma/` whose `gamma/nebulous.component.toml` is a non-empty directory (causing `write_component_file_only` to fail on `gamma` after `alpha` and `beta` are written), then calls `ingest_project_directory(IngestionOptions { write_manifests: true, ..Default::default() })` -> returns non-`ValidationError` `Err`, `alpha/nebulous.component.toml` still matches its pre-ingest bytes byte-for-byte, `beta/nebulous.component.toml` does not exist, and `.tracker/project.toml` still has no `alpha`/`beta`/`gamma` components persisted.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'fn ingest_project_directory_rolls_back_manifests_on_partial_failure' crates/backend_core/src/ingestion/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 57D: Update `CHANGELOG.md` `[Unreleased]` for Phase 39 hardening fixes

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 57D: Document Phase 39 `pull_repo_with_auth` normal-merge `HEAD` CAS protection and `ingest_project_directory` partial-failure manifest rollback in `CHANGELOG.md` `[Unreleased]`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - crates/backend_core/src/git_sync/mod.rs:1405-1535 (pull_repo_with_auth normal-merge CAS)
  - crates/backend_core/src/ingestion/mod.rs:475-535 (ingest_project_directory manifest rollback)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify the `[0.1.0]` release section or introduce non-neutral terms rejected by `scripts/check-neutral.sh`.

[PRE_GATE]
grep -qE 'fn config_dir_env_guard_set_vault_only_restores_disable_keyring' crates/backend_core/tests/credential_hygiene.rs && grep -qE 'fn pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn ingest_project_directory_rolls_back_manifests_on_partial_failure' crates/backend_core/src/ingestion/mod.rs

[MUTATION_SPEC]
Goal: `CHANGELOG.md` `[Unreleased]` accurately reflects the Phase 39 hardening fixes ahead of the `v0.2.0` release.

Contract & Behavior:
  1. Keep all existing `## [Unreleased]` and `## [0.1.0]` entries intact.
  2. Update `### Fixed` under `## [Unreleased]` to document:
     - `HEAD` compare-and-swap protection on `pull_repo_with_auth` normal-merge commits (alongside `git_commit_documented` and `stage_and_commit_tracker`), rolling back the merge checkout on concurrent `HEAD` movement.
     - Atomic rollback of already-written `nebulous.component.toml` files in `ingest_project_directory` when a later manifest write or `.tracker/project.toml` write fails (alongside `write_component_manifest`).
  3. Keep wording neutral so `scripts/check-neutral.sh` exits 0.

Must still work:
  - Keep a Changelog format, existing `[Unreleased]` bullets, `[0.1.0]` section, and `scripts/check-neutral.sh`.

Drops: none

Tests:
  - Static gate verification via `scripts/check-neutral.sh`, workspace tests, and `CHANGELOG.md` marker greps in `[POST_GATE]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && scripts/check-neutral.sh && grep -qE 'pull_repo_with_auth' CHANGELOG.md && grep -qE 'ingest_project_directory' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 40 Step Contracts

### STEP 58A: Fix Windows CI `core.autocrlf` failure in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 58A: Set `core.autocrlf = "false"` in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` and add a cross-platform `core.autocrlf = "true"` regression test so `windows-latest` CI passes before `v0.2.0`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/git_sync/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/tests/workflow_integration.rs:918-977 (core.autocrlf = false precedent in git tests)
  - crates/backend_core/src/git_sync/mod.rs:1417-1645 (pull_repo_with_auth normal-merge path and rollback_merge_checkout)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify production code outside `#[cfg(test)] mod tests` in `crates/backend_core/src/git_sync/mod.rs`, do not weaken assertions in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch`, and never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE 'fn pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch' crates/backend_core/src/git_sync/mod.rs

[MUTATION_SPEC]
Goal: `cargo test --workspace` passes on `windows-latest` (where global `core.autocrlf=true` converts checked-out LF blobs to CRLF) as well as Linux and macOS, while preserving strict LF assertions in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` and adding cross-platform regression coverage for `core.autocrlf = "true"`.

Contract & Behavior:
  1. `crates/backend_core/src/git_sync/mod.rs` (`mod tests`, `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch`):
     - In the `local_repo.config()` block alongside `user.name` and `user.email`, set `core.autocrlf` to `"false"` (matching `crates/backend_core/tests/workflow_integration.rs:923-924, 971`) with a concise comment noting that Windows CI runners set `core.autocrlf=true` globally while this test compares checked-out LF bytes.
     - Keep every existing assertion in `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch` unchanged (including exact `"local content\n"` and `"remote content\n"` checks).
  2. `crates/backend_core/src/git_sync/mod.rs` (`mod tests`, new unit test `pull_repo_with_auth_normal_merge_handles_autocrlf_true`):
     - Add an unconditional cross-platform unit test (runs on Linux, macOS, and Windows without `#[cfg(windows)]`) using the same bare-remote + diverged `main` (`base.txt`, `local.txt`, `remote.txt`) fixture with reserved placeholder identity (`Test User` / `testuser@example.com`), except `local_repo.config()` explicitly sets `core.autocrlf` to `"true"` to reproduce the `windows-latest` runner environment on all platforms.
     - Verify both failure/rollback and clean recovery:
       a. `pull_repo_with_auth_with_pre_advance_hook` switching `HEAD` to `refs/heads/other` returns `Err(TrackerError::GitError(_))` containing `"HEAD changed concurrently"`, leaves `refs/heads/main` and `refs/heads/other` at `c_local`, removes `remote.txt` from disk, and keeps `local.txt` (normalized `\r\n` -> `\n` equals `"local content\n"`).
       b. Switching `HEAD` back to `refs/heads/main` and calling `pull_repo_with_auth` returns `Ok(true)`, advances `refs/heads/main` to a 2-parent merge commit with parents `(c_local, c_remote)`, stores exact LF blob bytes `b"remote content\n"` for `remote.txt` in the merge commit tree, and checks out `remote.txt` and `local.txt` whose contents after normalizing `\r\n` -> `\n` equal `"remote content\n"` and `"local content\n"`.
     - Test-only helper extraction inside `mod tests` is permitted to avoid duplicating the bare-remote/diverged-branch setup, provided no production code or public signatures change.
  3. Zero changes outside `#[cfg(test)] mod tests`.

Must still work:
  - All existing `git_sync` unit tests, `git_safety`, and `workflow_integration` tests across Linux, macOS, and Windows, plus `scripts/check-neutral.sh`.

Drops: none

Tests:
  - `pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch`: `local_repo` configures `core.autocrlf = "false"`, runs concurrent branch switch via `pull_repo_with_auth_with_pre_advance_hook` then clean `pull_repo_with_auth` -> exact LF strings `"local content\n"` and `"remote content\n"` match on disk regardless of host global git config.
  - `pull_repo_with_auth_normal_merge_handles_autocrlf_true`: `local_repo` explicitly configures `core.autocrlf = "true"`, runs concurrent branch switch via `pull_repo_with_auth_with_pre_advance_hook` then clean `pull_repo_with_auth` -> branch switch fails closed and rolls back `remote.txt`, clean retry produces 2-parent merge commit `(c_local, c_remote)` with `remote.txt` tree blob `b"remote content\n"` and CRLF-normalized working-tree `remote.txt` / `local.txt` equal to `"remote content\n"` / `"local content\n"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'core\.autocrlf' crates/backend_core/src/git_sync/mod.rs && grep -qE 'fn pull_repo_with_auth_normal_merge_handles_autocrlf_true' crates/backend_core/src/git_sync/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 41 Step Contracts

### STEP 59A: Un-yank `serde` (`1.0.229` -> `>= 1.0.230`) in `Cargo.lock` and prune unused licenses in `deny.toml`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 59A: Advance yanked `serde`, `serde_core`, and `serde_derive` (`1.0.229` -> `>= 1.0.230`) in `Cargo.lock` and remove unmatched license entries from `deny.toml` so `cargo deny` passes with zero advisory errors and zero license warnings.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.lock
  - deny.toml
READ_ONLY_REFS:
  - Cargo.toml:1-25
  - .github/workflows/ci.yml:51-68
  - .github/workflows/security.yml:1-23
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Cargo.toml or any Rust source files. Do not add advisory ignores or `[bans].skip` entries to `deny.toml`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Resolve the CI-blocking `error[yanked]` failure on `serde`/`serde_core`/`serde_derive` `1.0.229` and eliminate the 2 `warning[license-not-encountered]` warnings in `deny.toml`.

Contract & Behavior:
  1. `Cargo.lock`: run `cargo update -p serde` so `serde`, `serde_core`, and `serde_derive` resolve to a non-yanked `>= 1.0.230` release without bumping unrelated crates.
  2. `deny.toml`: remove `"Unicode-DFS-2016"` and `"WTFPL"` from `[licenses].allow`. Keep `[advisories]` (`unmaintained = "workspace"`, `yanked = "deny"`, `ignore = []`), `[bans]` (`multiple-versions = "warn"`, `wildcards = "deny"`, no `skip` entries), `[sources]`, and all other allowed licenses unchanged.

Must still work:
  - Locked workspace builds and tests (`cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`).
  - Serialization/deserialization across `backend_core` and `nebulous_cli` (`toml` and `serde_json`).

Drops: none

Tests:
  - Lockfile check: verify `serde`, `serde_core`, and `serde_derive` in `Cargo.lock` have no `1.0.229` version and all 3 packages are present -> passes.
  - Supply-chain gate: `cargo deny check advisories bans licenses sources` -> exits 0 with zero `error[yanked]` and zero `warning[license-not-encountered]`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace && awk '/^\[\[package\]\]/{n="";v=""} /^name = /{n=$3;gsub(/"/,"",n)} /^version = /{v=$3;gsub(/"/,"",v); if(n=="serde"||n=="serde_core"||n=="serde_derive"){if(v=="1.0.229") exit 1; c++}} END{if(c<3) exit 1}' Cargo.lock && ! grep -qE '"(Unicode-DFS-2016|WTFPL)"' deny.toml && cargo deny check advisories bans licenses sources

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 59B: Upgrade workspace `thiserror` `1.0` -> `2` and format `TrackerError` `PathBuf` variants

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 59B: Upgrade `thiserror` from `1.0` to `2` in workspace `Cargo.toml` and update `PathBuf` `#[error(...)]` attributes in `crates/backend_core/src/error.rs` to eliminate duplicate active `thiserror` and `thiserror-impl` dependencies.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - crates/backend_core/src/error.rs
READ_ONLY_REFS:
  - crates/backend_core/Cargo.toml:1-43
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter `TrackerError` variant names, fields, or user-visible error message text. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Deduplicate `thiserror` and `thiserror-impl` in the active workspace dependency graph to a single `2.x` version while preserving every `TrackerError` `Display` message verbatim.

Contract & Behavior:
  1. `Cargo.toml`: change `[workspace.dependencies]` `thiserror = "1.0"` to `thiserror = "2"`.
  2. `crates/backend_core/src/error.rs`: update the 5 `PathBuf`-bearing `#[error(...)]` attributes on `TrackerError` (`Io`, `TrackerRootNotFound`, `NoWorkspaceForTui`, `LockTimeout`, `UnsupportedSchema`) to format paths explicitly via `.display()` (required by `thiserror 2`), keeping the rendered `Display` string for every variant character-for-character identical to the current format.
  3. `Cargo.lock`: refresh lockfile so the active workspace dependency graph (`cargo tree --offline --workspace`) resolves only `thiserror 2.x` and zero `thiserror 1.x` / `thiserror-impl 1.x` entries (disabled optional `ratatui-termwiz` entries in `Cargo.lock` are ignored by Cargo/rustc).

Must still work:
  - All existing `TrackerError` unit tests (`toml_deserialize_error_keeps_message`, `unsupported_schema_display_mentions_nebulous_not_cli_binary`) and every `backend_core` / `nebulous_cli` error assertion across the workspace.

Drops: none

Tests:
  - `pathbuf_error_variants_preserve_display_format` (unit test in `crates/backend_core/src/error.rs`): instantiate `TrackerError::Io`, `TrackerRootNotFound`, `NoWorkspaceForTui`, `LockTimeout`, and `UnsupportedSchema` with a synthetic `PathBuf` (e.g. `example/tracker.toml`) and assert each `.to_string()` matches the exact expected text -> passes.
  - Active dependency check: `cargo tree --offline --workspace` has zero `thiserror v1.` / `thiserror-impl v1.` entries and resolves `thiserror v2.` -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^thiserror = "2"' Cargo.toml && grep -qE 'fn pathbuf_error_variants_preserve_display_format' crates/backend_core/src/error.rs && ! cargo tree --offline --workspace --prefix none --format '{p}' | grep -qE '^thiserror(-impl)? v1\.' && cargo tree --offline --workspace --prefix none --format '{p}' | grep -qE '^thiserror v2\.'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 59C: Align `backend_core` RustCrypto (`aes-gcm 0.11`, `sha2 0.11`) with `ssh-key` (`TASK-0111`)

* **Recommended Command:** `/goal`
* **Restaged:** 2

```text
[STEP_ID]
STEP 59C: Upgrade `aes-gcm` (`0.10` -> `0.11`) and `sha2` (`0.10` -> `0.11`) in `backend_core` to align with `ssh-key` and eliminate 14 duplicate RustCrypto crates from the active workspace dependency graph (advances `TASK-0111`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/Cargo.toml
  - Cargo.lock
  - crates/backend_core/src/crypto/mod.rs
READ_ONLY_REFS:
  - crates/backend_core/src/lib.rs:435-465 (crypto round-trip tests)
  - crates/backend_core/tests/credential_hygiene.rs:1-120
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not remove `rand` in this step (handled in STEP 59D). Do not change `VAULT_HEADER_MAGIC`, `VAULT_KDF_CONTEXT`, `derive_key_sha256`, `encrypt_aes256_gcm`, or `decrypt_aes256_gcm` signatures or wire format. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Eliminate the 14 duplicate RustCrypto crates (`aead`, `aes`, `aes-gcm`, `block-buffer`, `cipher`, `cpufeatures`, `crypto-common`, `ctr`, `digest`, `ghash`, `inout`, `polyval`, `sha2`, `universal-hash`) from the active workspace dependency graph while keeping `vault.enc` encryption and SHA-256 KDF byte-for-byte compatible with existing vaults.

Contract & Behavior:
  1. `crates/backend_core/Cargo.toml`: upgrade `aes-gcm = "0.10"` -> `aes-gcm = "0.11"` and `sha2 = "0.10"` -> `sha2 = "0.11"`.
  2. `crates/backend_core/src/crypto/mod.rs`:
     - Migrate `encrypt_aes256_gcm` and `decrypt_aes256_gcm` to `aes-gcm 0.11` (`Nonce::from([u8; GCM_NONCE_LEN])` instead of `Nonce::from_slice`, converting the 12-byte slice on decrypt without `.unwrap()`/`.expect()`).
     - Keep `VAULT_HEADER_MAGIC` (`b"NEBV\x01"`), `VAULT_KDF_CONTEXT`, `derive_key_sha256`, `encrypt_aes256_gcm`, and `decrypt_aes256_gcm` public signatures, error variants (`TrackerError::KeyringError`), and output wire format unchanged.
  3. `Cargo.lock`: refresh lockfile so all 14 RustCrypto crates have zero active duplicates in `cargo tree --offline -d --workspace`, and the 9 non-`ratatui-termwiz` crates (`aead`, `aes`, `aes-gcm`, `cipher`, `ctr`, `ghash`, `inout`, `polyval`, `universal-hash`) have exactly 1 entry each in `Cargo.lock`.

Must still work:
  - Decryption of existing `NEBV\x01` and legacy headerless AES-256-GCM vault payloads, tampered-tag rejection, wrong-key rejection, and all `SecureStorage` / `credential_hygiene` tests.

Drops: none

Tests:
  - `aes256_gcm_and_sha256_kdf_preserve_wire_format_vector` (unit test in `crates/backend_core/src/crypto/mod.rs`): verify `derive_key_sha256(b"test-secret", b"test-context")` produces the exact deterministic 32-byte SHA-256 digest of `b"test-context\x00test-secret"`, verify `decrypt_aes256_gcm` decrypts a fixed known-good `NEBV\x01 || 12B nonce || ciphertext+16B tag` vector produced under AES-256-GCM, and verify `encrypt_aes256_gcm` output begins with `b"NEBV\x01"` and has length `5 + 12 + plaintext.len() + 16` -> passes.
  - Active dependency & lockfile check: `cargo tree --offline -d --workspace` shows zero duplicates across all 14 RustCrypto crates and the 9 non-`ratatui-termwiz` crates appear once each in `Cargo.lock` -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^aes-gcm = "0\.11"' crates/backend_core/Cargo.toml && grep -qE '^sha2 = "0\.11"' crates/backend_core/Cargo.toml && grep -qE 'fn aes256_gcm_and_sha256_kdf_preserve_wire_format_vector' crates/backend_core/src/crypto/mod.rs && ! cargo tree --offline -d --workspace --depth 0 --prefix none --format '{p}' | grep -qE '^(aead|aes|aes-gcm|block-buffer|cipher|cpufeatures|crypto-common|ctr|digest|ghash|inout|polyval|sha2|universal-hash) ' && for c in aead aes aes-gcm cipher ctr ghash inout polyval universal-hash; do [ "$(grep -c "^name = \"$c\"$" Cargo.lock)" -eq 1 ] || exit 1; done

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 59D: Replace `rand = "0.8"` (`OsRng`) with `getrandom = "0.4"` across `backend_core` (`TASK-0111`)

* **Recommended Command:** `/boost`
* **Restaged:** 2

```text
[STEP_ID]
STEP 59D: Remove `rand = "0.8"` (used solely for `OsRng`) in favor of `getrandom = "0.4"` across `backend_core` to eliminate active `getrandom` and `rand_core` duplicates and drop unused `rand`/`rand_chacha`/`ppv-lite86` crates from the active build graph (advances `TASK-0111`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/Cargo.toml
  - Cargo.lock
  - crates/backend_core/src/crypto/mod.rs
  - crates/backend_core/src/crypto/keys.rs
  - crates/backend_core/src/storage/id.rs
  - crates/backend_core/tests/credential_hygiene.rs
READ_ONLY_REFS:
  - crates/backend_core/src/error.rs:1-97
  - crates/backend_core/src/lib.rs:600-710 (SSH keypair tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not introduce `.unwrap()` or `.expect()` on CSPRNG calls in production code (`src/`). Do not change `SshKeyPairRecord`, `KeyPairManager`, `SecureStorage`, or `TrackerStorage::allocate_next_id` public signatures. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE '^aes-gcm = "0\.11"' crates/backend_core/Cargo.toml && grep -qE '^sha2 = "0\.11"' crates/backend_core/Cargo.toml

[MUTATION_SPEC]
Goal: Remove the unused `rand 0.8` PRNG dependency tree (`rand`, `rand_chacha`, `ppv-lite86`) and deduplicate `getrandom` (`0.4.x`) and `rand_core` (`0.10.x`) in the active workspace build graph while keeping OS CSPRNG error propagation clean and panic-free.

Contract & Behavior:
  1. `crates/backend_core/Cargo.toml`: remove `rand = "0.8"` and add `getrandom = "0.4"`.
  2. `crates/backend_core/src/crypto/mod.rs`: replace `OsRng.fill_bytes(...)` in `encrypt_aes256_gcm` and `load_or_create_vault_master_key` with `getrandom::fill(...)`, mapping errors to `TrackerError::KeyringError(...)`. Update doc comments referencing `OsRng` if needed.
  3. `crates/backend_core/src/crypto/keys.rs`: replace `OsRng.fill_bytes(&mut *seed)` in `generate_ed25519_keypair` with `getrandom::fill(&mut *seed)`, mapping errors to `TrackerError::KeyringError(...)`.
  4. `crates/backend_core/src/storage/id.rs`: replace `OsRng.next_u32()` in `allocate_next_id` with `getrandom::u32()` without panicking on CSPRNG errors (e.g., propagate CSPRNG `Result` via `allocate_hash_id` or a fallible draw closure returning `Result<u32>` mapped to `TrackerError::ValidationError`), updating unit tests in `id.rs` accordingly while preserving all existing hash-ID redraw and max-attempt behavior.
  5. `crates/backend_core/tests/credential_hygiene.rs`: update `TestCryptoRng` (`ssh_key::rand_core::TryRng` impls) to source bytes/u32/u64 via `getrandom::u32()`, `getrandom::u64()`, and `getrandom::fill(dst)` instead of `rand::rngs::OsRng`.
  6. `Cargo.lock`: refresh lockfile so `rand`, `rand_chacha`, and `ppv-lite86` are absent from the active workspace graph (`cargo tree --offline --workspace`), and `getrandom` (`0.4.x`) and `rand_core` (`0.10.x`) have zero active duplicates in `cargo tree --offline -d --workspace`.

Must still work:
  - Vault key generation, AES-256-GCM nonce randomness, Ed25519 SSH keypair generation and passphrase-strip guard tests (`credential_hygiene.rs`), and sequential/hash ID allocation (`storage/id.rs`).

Drops: none

Tests:
  - `allocate_hash_id_propagates_rng_error` (unit test in `crates/backend_core/src/storage/id.rs`): invoke `allocate_hash_id` with a failing draw closure -> returns `Err(TrackerError::ValidationError(_))` without panicking.
  - Existing `allocate_hash_id_redraws_all_digit_and_taken_ids`, `allocate_hash_id_fails_after_max_attempts_on_repeated_invalid_draws`, and `credential_hygiene.rs` SSH key tests -> all pass.
  - Active dependency check: `rand`, `rand_chacha`, and `ppv-lite86` are absent from `cargo tree --offline --workspace`, `getrandom` and `rand_core` have zero duplicates in `cargo tree --offline -d --workspace`, and `getrandom v0.4.` is resolved -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^getrandom = "0\.4"' crates/backend_core/Cargo.toml && ! grep -qE '^rand\s*=' crates/backend_core/Cargo.toml && grep -qE 'fn allocate_hash_id_propagates_rng_error' crates/backend_core/src/storage/id.rs && ! cargo tree --offline --workspace --prefix none --format '{p}' | grep -qE '^(rand|rand_chacha|ppv-lite86) ' && ! cargo tree --offline -d --workspace --depth 0 --prefix none --format '{p}' | grep -qE '^(getrandom|rand_core) ' && cargo tree --offline --workspace --prefix none --format '{p}' | grep -qE '^getrandom v0\.4\.'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 59E: Upgrade `notify` `6` -> `8` (`backend_core`) and disable unused `arboard` `image-data` feature (`nebulous_cli`)

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 59E: Upgrade `notify` from `6` to `8` in `backend_core` and set `default-features = false` on both `arboard` declarations in `nebulous_cli` to eliminate `bitflags`, `mio`, and `miniz_oxide` duplicates plus the legacy `windows-sys 0.48.0` tree and unused image codecs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/Cargo.toml
  - crates/nebulous_cli/Cargo.toml
  - Cargo.lock
  - crates/backend_core/src/watcher/mod.rs
READ_ONLY_REFS:
  - crates/nebulous_cli/src/clipboard.rs:1-146
  - crates/backend_core/src/error.rs:120-124
  - crates/backend_core/tests/workflow_integration.rs:730-775
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not remove Linux `wayland-data-control` from `arboard`. Do not alter `TrackerWatcher` public API or event-filtering semantics. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Remove unused `arboard` image-decoding dependencies (`image`, `png`, `tiff`, `flate2`, `miniz_oxide`) and the legacy `notify 6` stack (`inotify 0.9`, `bitflags 1.3.2`, `mio 0.8.11`, `windows-sys 0.48.0`, and `windows-* 0.48.5`), while keeping filesystem watching and cross-platform text clipboard copy (including Linux Wayland `wayland-data-control`) working identically.

Contract & Behavior:
  1. `crates/backend_core/Cargo.toml`: upgrade `notify = "6"` -> `notify = "8"`.
  2. `crates/backend_core/src/watcher/mod.rs`: adapt any minor `notify 8` import/type differences if needed (zero behavior changes to `TrackerWatcher`, atomic-temp filtering, debounce, or shutdown).
  3. `crates/nebulous_cli/Cargo.toml`: set `default-features = false` on **both** `arboard` declarations (`[dependencies]` `arboard = { version = "3", default-features = false }` and `[target.'cfg(target_os = "linux")'.dependencies]` `arboard = { version = "3", default-features = false, features = ["wayland-data-control"] }`) so Cargo feature unification does not re-enable `image-data` on Linux.
  4. `Cargo.lock`: refresh lockfile so `bitflags` has zero active duplicates and zero `bitflags v1.` entries in `cargo tree --offline --workspace` (disabled optional `jiff`/`ratatui-termwiz` `Cargo.lock` entries are ignored by Cargo/rustc), and `Cargo.lock` has `mio` == 1, `miniz_oxide` == 0, `image` == 0, and no `windows-sys 0.48.0` entry.

Must still work:
  - `TrackerWatcher` live-reload integration tests in `crates/backend_core/tests/workflow_integration.rs` and unit tests in `crates/backend_core/src/watcher/mod.rs`.
  - `nebulous_cli` text clipboard copy (`arboard::Clipboard::new().and_then(|mut cb| cb.set_text(...))`) and OSC 52 fallback tests in `crates/nebulous_cli/src/clipboard.rs`.

Drops: none

Tests:
  - Existing `TrackerWatcher` tests (`crates/backend_core/src/watcher/mod.rs` and `workflow_integration.rs`) and `clipboard.rs` tests -> all pass.
  - Active dependency & lockfile check: `bitflags` has zero active duplicates and zero `bitflags v1.` entries in `cargo tree --offline --workspace`, and `Cargo.lock` has `mio` == 1, `miniz_oxide` == 0, `image` == 0, and zero `windows-sys 0.48.0` entries -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '^notify = "8"' crates/backend_core/Cargo.toml && [ "$(grep -cE '^arboard = .*default-features = false' crates/nebulous_cli/Cargo.toml)" -eq 2 ] && ! cargo tree --offline -d --workspace --depth 0 --prefix none --format '{p}' | grep -qE '^bitflags ' && ! cargo tree --offline --workspace --prefix none --format '{p}' | grep -qE '^bitflags v1\.' && [ "$(grep -c '^name = "mio"$' Cargo.lock)" -eq 1 ] && [ "$(grep -c '^name = "miniz_oxide"$' Cargo.lock)" -eq 0 ] && [ "$(grep -c '^name = "image"$' Cargo.lock)" -eq 0 ] && awk '/^\[\[package\]\]/{n="";v=""} /^name = /{n=$3;gsub(/"/,"",n)} /^version = /{v=$3;gsub(/"/,"",v); if(n=="windows-sys" && v=="0.48.0") exit 1}' Cargo.lock

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 59F: Update `CHANGELOG.md` `[Unreleased]` for Phase 41 and run full `--locked` + `cargo deny` gate

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 59F: Record Phase 41 supply-chain remediation in `CHANGELOG.md` `[Unreleased]` and verify full CI parity (`--locked` clippy/tests and `cargo deny check advisories bans licenses sources`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - Cargo.toml:1-25
  - crates/backend_core/Cargo.toml:1-43
  - crates/nebulous_cli/Cargo.toml:1-34
  - deny.toml:1-42
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter released `## [0.2.0]` or `## [0.1.0]` sections. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE '^thiserror = "2"' Cargo.toml && grep -qE '^aes-gcm = "0\.11"' crates/backend_core/Cargo.toml && grep -qE '^getrandom = "0\.4"' crates/backend_core/Cargo.toml && grep -qE '^notify = "8"' crates/backend_core/Cargo.toml && [ "$(grep -cE '^arboard = .*default-features = false' crates/nebulous_cli/Cargo.toml)" -eq 2 ]

[MUTATION_SPEC]
Goal: Document Phase 41 supply-chain and dependency-hygiene improvements under `CHANGELOG.md` `## [Unreleased]` and verify the full workspace passes locked builds, tests, neutrality checks, and `cargo deny`.

Contract & Behavior:
  1. `CHANGELOG.md`: under `## [Unreleased]`, add concise entries (under `### Changed` and/or `### Security`) covering:
     - Updating yanked `serde` (`1.0.229` -> `>= 1.0.230`) and removing unused license entries from `deny.toml`.
     - Aligning `backend_core` on `thiserror 2`, `aes-gcm 0.11`, `sha2 0.11`, `getrandom 0.4` (replacing `rand 0.8`), and `notify 8`.
     - Disabling `arboard`'s unused default `image-data` feature in `nebulous_cli`.
  2. Keep all released sections (`## [0.2.0]`, `## [0.1.0]`) untouched and respect `scripts/check-neutral.sh`.

Must still work:
  - `scripts/check-neutral.sh`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, and `cargo deny check advisories bans licenses sources`.

Drops: none

Tests:
  - Full CI parity verification: `cargo fmt --all -- --check`, locked `clippy`/`test`, `bash scripts/check-neutral.sh`, and `cargo deny check advisories bans licenses sources` -> all exit 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace && bash scripts/check-neutral.sh && cargo deny check advisories bans licenses sources && grep -qE 'serde.*1\.0\.230|serde.*yanked' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 42 Step Contracts

### STEP 60A: Add `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options` (`complete_previous`) in `backend_core`

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 60A: Add `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options(phase_id, complete_previous)` in `backend_core` so switching active stages can optionally mark the superseded stage `completed` and reopen previously completed target stages (`FEAT-0009`, `FEAT-0008`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/workflow/lifecycle.rs
  - crates/backend_core/src/workflow/mod.rs
  - crates/backend_core/src/lib.rs
  - crates/backend_core/tests/workflow_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/models/phase.rs:11-186 (CANONICAL_PHASES, resolve_phase_alias, canonical_phase_title, PhaseStatus, PhaseMetadata)
  - crates/backend_core/src/storage/mod.rs:421-430 (ensure_canonical_phase_if_missing)
  - crates/backend_core/src/workflow/lifecycle.rs:871-886 (set_active_phase)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change the signature or return type of `TrackerStorage::set_active_phase`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Provide a write-locked backend API (`TrackerStorage::set_active_phase_with_options`) returning `ActivePhaseChange` so CLI and MCP callers can switch active stages, optionally mark the superseded active stage `completed` (recording `end_date`), and cleanly reopen a `completed` target stage to `in_progress`.

Contract & Behavior:
  1. `crates/backend_core/src/workflow/lifecycle.rs`:
     - Define `#[derive(Debug, Clone, PartialEq)] pub struct ActivePhaseChange` with public fields (`Eq` is omitted because `ProjectManifest` transitively contains `f64` in `MetricsConfig::target_daily_hours`):
       - `pub project: ProjectManifest`
       - `pub previous_phase: String`
       - `pub active_phase: String`
       - `pub active_phase_title: String`
       - `pub active_phase_status: PhaseStatus`
       - `pub completed_previous_phase: Option<String>`
     - Add `pub fn set_active_phase_with_options(&self, phase_id: &str, complete_previous: bool) -> Result<ActivePhaseChange>` on `TrackerStorage`, running inside a single `self.with_write_lock(|_| { ... })`:
       a. Resolve `resolved = self.ensure_canonical_phase_if_missing(phase_id)?` and read `mut target_manifest = self.read_phase(&resolved)?` BEFORE mutating any existing phase or `project.toml` (so an invalid identifier or missing non-canonical phase returns `Err(ValidationError | NotFound)` with zero side effects on the current stage or `project.toml`).
       b. Read `mut project = self.read_project()?` and capture `previous_phase = project.project.active_phase.clone()`.
       c. When `complete_previous && previous_phase != resolved` and `self.phase_toml_path(&previous_phase)?.is_file()`: read `previous_phase`'s `PhaseManifest` BEFORE writing anything; if its status is not already `PhaseStatus::Completed`, set `status = PhaseStatus::Completed` and `end_date = Some(today_date_string())`, write `previous_phase`'s `phase.toml`, and record `completed_previous_phase = Some(previous_phase.clone())`. If `previous_phase == resolved`, missing on disk, or already `PhaseStatus::Completed`, leave it untouched and set `completed_previous_phase = None`.
       d. If `target_manifest.phase.status` is `PhaseStatus::Planned` or `PhaseStatus::Completed`, set `target_manifest.phase.status = PhaseStatus::InProgress`, clear `target_manifest.phase.end_date = None`, and write `resolved`'s `phase.toml`. Leave `PhaseStatus::InProgress` and `PhaseStatus::Blocked` unchanged.
       e. Set `project.project.active_phase = resolved.clone()`, write `project.toml`, and return `ActivePhaseChange`.
     - Update `pub fn set_active_phase(&self, phase_id: &str) -> Result<ProjectManifest>` to delegate to `self.set_active_phase_with_options(phase_id, false).map(|change| change.project)`.
  2. `crates/backend_core/src/workflow/mod.rs` and `crates/backend_core/src/lib.rs`:
     - Re-export `ActivePhaseChange` alongside `StartedWork` and `StatusChange` in `workflow/mod.rs` and the crate root `lib.rs`.

Must still work:
  - All existing `set_active_phase` callers (including canonical aliases `pre`/`prod`/`post`/`1`/`2`/`3`, custom phases, and unknown-key preservation in `project.toml` verified in `storage_integration.rs`).
  - Existing `workflow_integration.rs` cross-stage tests.

Drops: none

Tests:
  - `set_active_phase_with_options_completes_previous_and_reopens_completed` in `crates/backend_core/tests/workflow_integration.rs`: `TrackerStorage::init_standard` (`pre_production` active, `InProgress`) -> `set_active_phase_with_options("prod", true)` returns `previous_phase == "pre_production"`, `active_phase == "production"`, `active_phase_status == PhaseStatus::InProgress`, `completed_previous_phase == Some("pre_production")`, and `read_phase("pre_production")` has `status == PhaseStatus::Completed` and `end_date.is_some()`; calling `set_active_phase_with_options("prod", true)` again returns `completed_previous_phase == None` and keeps `production` `InProgress`; calling `set_active_phase_with_options("pre", false)` reopens `pre_production` to `PhaseStatus::InProgress` with `end_date == None` while keeping `production` `InProgress`.
  - `set_active_phase_with_options_unknown_phase_leaves_previous_unchanged` in `crates/backend_core/tests/workflow_integration.rs`: calling `set_active_phase_with_options("no_such_stage", true)` returns `Err(TrackerError::NotFound { .. })`, leaves `project.active_phase == "pre_production"`, and leaves `pre_production` at `PhaseStatus::InProgress` with `end_date == None`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'pub struct ActivePhaseChange' crates/backend_core/src/workflow/lifecycle.rs && grep -qE 'pub fn set_active_phase_with_options\(' crates/backend_core/src/workflow/lifecycle.rs && grep -qE 'ActivePhaseChange' crates/backend_core/src/lib.rs && grep -qE 'fn set_active_phase_with_options_completes_previous_and_reopens_completed' crates/backend_core/tests/workflow_integration.rs && grep -qE 'fn set_active_phase_with_options_unknown_phase_leaves_previous_unchanged' crates/backend_core/tests/workflow_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 60B: Add `--complete-previous` flag to `neb stage` and `neb phase use` in `nebulous_cli`

* **Recommended Command:** `/goal`
* **Restaged:** 1

```text
[STEP_ID]
STEP 60B: Add `--complete-previous` to `neb stage <STAGE>` and `neb phase use <ID>`, reporting the completed previous stage in text and `--json` output and rejecting `--complete-previous` without a target stage (`FEAT-0009`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/nebulous_cli/src/args.rs
  - crates/nebulous_cli/src/commands/mod.rs
  - crates/nebulous_cli/src/lib.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/workflow/lifecycle.rs:871-925 (ActivePhaseChange, set_active_phase_with_options)
  - crates/nebulous_cli/src/args.rs:200-204,418-446 (Commands::Stage, PhaseCommand)
  - crates/nebulous_cli/src/commands/mod.rs:191-203,1935-2053 (Commands::Stage dispatch, PhaseMutationOutputJson, handle_phase)
  - crates/nebulous_cli/src/lib.rs:197-205,306-312 (CLI parse tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter `neb stage` (list mode) output schema or `neb phase add --json` keys. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE 'pub fn set_active_phase_with_options\(' crates/backend_core/src/workflow/lifecycle.rs

[MUTATION_SPEC]
Goal: Allow users to pass `--complete-previous` to `neb stage <STAGE>` (and `neb phase use <ID>`) so advancing lifecycle stages marks the superseded stage `completed` in `phase.toml` and reflects the change in CLI text and JSON output.

Contract & Behavior:
  1. `crates/nebulous_cli/src/args.rs`:
     - Add `#[arg(long = "complete-previous")] complete_previous: bool` to both `Commands::Stage` and `PhaseCommand::Use`.
  2. `crates/nebulous_cli/src/commands/mod.rs`:
     - In `Commands::Stage { stage, complete_previous }`:
       - When `stage` is `None` (or trims empty) and `*complete_previous` is `true`, return `Err(TrackerError::ValidationError("--complete-previous requires a target stage (e.g. `neb stage prod --complete-previous`)".to_string()))` without mutating `.tracker/`.
       - When `stage` is `Some(target_stage)`, dispatch to `handle_phase(&storage, &PhaseCommand::Use { id: target_stage.to_string(), complete_previous: *complete_previous }, cli.json)`.
       - When `stage` is `None` and `!complete_previous`, keep `PhaseCommand::List`.
     - In `PhaseMutationOutputJson`, add two optional fields with `#[serde(skip_serializing_if = "Option::is_none")]`:
       - `previous_phase: Option<String>`
       - `completed_previous_phase: Option<String>`
       Keep both `None` on `PhaseCommand::Add` so `neb phase add --json` emits the exact same JSON keys as before.
     - In `PhaseCommand::Use { id, complete_previous }`:
       - Call `let change = storage.set_active_phase_with_options(id, *complete_previous)?;`.
       - In JSON mode, emit `action: "use"`, `phase_id: change.active_phase`, `title: change.active_phase_title`, `active_phase: change.project.project.active_phase`, `previous_phase: Some(change.previous_phase)`, `completed_previous_phase: change.completed_previous_phase`.
       - In text mode, emit `"Switched active phase to '{}' ({})"` when `completed_previous_phase` is `None` (preserving existing text output), and `"Switched active phase to '{}' ({}); marked '{}' completed"` when `completed_previous_phase` is `Some(prev)`.
  3. `crates/nebulous_cli/src/lib.rs`:
     - Update the `Commands::Stage` pattern match in the existing parse test and add unit test `parses_stage_and_phase_use_complete_previous`.

Must still work:
  - `neb stage` (list mode), `neb stage prod` (without `--complete-previous`), `neb phase list`, `neb phase add`, and `neb phase use <id>` (text and `--json`).

Drops: none

Tests:
  - `parses_stage_and_phase_use_complete_previous` in `crates/nebulous_cli/src/lib.rs`: parses `["neb", "stage", "prod", "--complete-previous"]` and `["neb", "phase", "use", "post", "--complete-previous"]` with `complete_previous == true`, and verifies defaults are `false` when omitted.
  - `stage_complete_previous_marks_superseded_stage_completed_and_rejects_list_mode` in `crates/nebulous_cli/tests/cli_integration.rs`: in a freshly initialized workspace (`pre_production` active), runs `neb stage prod --complete-previous --json` and asserts `active_phase == "production"`, `previous_phase == "pre_production"`, `completed_previous_phase == "pre_production"`, and `neb stage --json` reports `pre_production` status `"completed"` and `production` status `"in_progress"`; runs `neb stage post --complete-previous` (text mode) and asserts stdout contains `"marked 'production' completed"` and `neb stage --json` reports `production` status `"completed"`; runs `neb stage --complete-previous` (no stage argument) and asserts non-zero exit with `--complete-previous requires a target stage` in stderr and `active_phase` unchanged (`"post_production"`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE 'complete_previous' crates/nebulous_cli/src/args.rs && grep -qE 'completed_previous_phase' crates/nebulous_cli/src/commands/mod.rs && grep -qE 'fn parses_stage_and_phase_use_complete_previous' crates/nebulous_cli/src/lib.rs && grep -qE 'fn stage_complete_previous_marks_superseded_stage_completed_and_rejects_list_mode' crates/nebulous_cli/tests/cli_integration.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 60C: Expose `list_stages`, `set_active_stage`, and `move_item_stage` MCP tools in `McpServer`

* **Recommended Command:** `/boost`
* **Restaged:** 1

```text
[STEP_ID]
STEP 60C: Add `list_stages`, `set_active_stage`, and `move_item_stage` tools to `McpServer` (`24 -> 27` tools) with strict `deny_unknown_fields`, reserved `orrery` acceptance, JSON Schema 2020-12 compliance, and read-only `dry_run: true` defaults on stage mutations (`FEAT-0008`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - crates/backend_core/src/mcp/mod.rs
  - crates/backend_core/tests/mcp_protocol.rs
  - crates/nebulous_cli/tests/cli_integration.rs
READ_ONLY_REFS:
  - crates/backend_core/src/workflow/lifecycle.rs:871-925,1026-1130 (ActivePhaseChange, set_active_phase_with_options, move_item_to_phase)
  - crates/backend_core/src/models/phase.rs:11-60 (CANONICAL_PHASES, resolve_phase_alias, canonical_phase_title)
  - crates/backend_core/src/storage/mod.rs:421-430,1344-1370 (ensure_canonical_phase_if_missing, validate_identifier)
  - crates/backend_core/src/mcp/mod.rs:680-764,908-958,1510-1586,3142-3212 (tools_list, tool_handler, tool_list_projects, tool_switch_project, unit tests)
  - crates/backend_core/tests/mcp_protocol.rs:483-520 (all_mcp_tools_reject_unknown_fields_and_accept_orrery)
  - crates/nebulous_cli/tests/cli_integration.rs:1293-1331 (CLI MCP tools/list test)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not weaken JSON Schema 2020-12 keyword validation or unknown-field rejection tests, and do not change any existing MCP tool's name, schema, or behavior. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE 'pub fn set_active_phase_with_options\(' crates/backend_core/src/workflow/lifecycle.rs

[MUTATION_SPEC]
Goal: Enable MCP-connected agents to inspect lifecycle stages, preview or execute active-stage transitions (with optional `complete_previous`), and preview or execute moving carryover items across stages via `list_stages`, `set_active_stage`, and `move_item_stage`.

Contract & Behavior:
  1. `crates/backend_core/src/mcp/mod.rs`:
     - Add 3 `McpToolDefinition` entries to `McpServer::tools_list()` (using only the 7 JSON Schema 2020-12 keywords enforced by `every_input_schema_is_an_object_schema_with_2020_12_keywords`) and wire them in `McpServer::tool_handler()` (raising total tool count from `24` to `27`):
       a. `list_stages` (read-only):
          - `Args`: `#[serde(deny_unknown_fields)]` accepting only optional reserved `orrery: Option<Value>` (`{}` and `null` accepted).
          - Loads active storage index via `self.resolve_active_storage()?.load_index()?` and returns JSON:
            `{ "active_phase": <String>, "total": <usize>, "phases": [{ "id", "title", "active", "status", "start_date", "end_date", "scopes_count", "total_items", "completed_items" }] }`.
       b. `set_active_stage` (mutating, `dry_run: true` default):
          - `Args`: `#[serde(deny_unknown_fields)]` with `stage: String` (`#[serde(alias = "phase", alias = "phase_id", alias = "id")]`), `complete_previous: bool` (default `false`), `dry_run: bool` (default `true`), and optional reserved `orrery: Option<Value>`.
          - Rejects empty/whitespace `stage` with `TrackerError::ValidationError`, resolves canonical aliases (`pre`/`prod`/`post`/`1`/`2`/`3`) via `resolve_phase_alias`, and validates identifier safety via `crate::storage::validate_identifier("Phase", &resolved)`.
          - When `dry_run` is `true`: performs ZERO disk writes (must NOT call `ensure_canonical_phase_if_missing` or create directories). Reads target phase manifest if present on disk; if absent and `canonical_phase_title(&resolved)` is `Some(title)`, uses `title` with `would_create_canonical_phase: true`; otherwise returns `Err(TrackerError::NotFound { kind: "Phase", id: resolved })`. Reads `project.project.active_phase` as `previous_phase`, computes `would_complete_previous_phase: Option<String>` (`Some(previous_phase)` iff `complete_previous && previous_phase != resolved` and `previous_phase` exists on disk with `status != PhaseStatus::Completed`), and returns:
            `{ "dry_run": true, "previous_phase", "active_phase": previous_phase, "would_switch_to": resolved, "title", "complete_previous", "would_complete_previous_phase", "would_create_canonical_phase" }`.
          - When `dry_run` is `false`: calls `storage.set_active_phase_with_options(&resolved, parsed.complete_previous)?` and returns:
            `{ "dry_run": false, "previous_phase", "active_phase", "title", "status", "completed_previous_phase" }`.
       c. `move_item_stage` (mutating, `dry_run: true` default):
          - `Args`: `#[serde(deny_unknown_fields)]` with `item_id: String` (`#[serde(alias = "id")]`), `target_stage: String` (`#[serde(alias = "stage", alias = "phase", alias = "phase_id", alias = "to")]`), `dry_run: bool` (default `true`), and optional reserved `orrery: Option<Value>`.
          - Rejects empty/whitespace `item_id` or `target_stage` with `TrackerError::ValidationError`, resolves `target_stage` via `resolve_phase_alias`, and validates identifier safety via `crate::storage::validate_identifier("Phase", &resolved_target)`.
          - Locates item via `let prev_loc = storage.locate_item(item_id)?` FIRST so a missing `item_id` always fails with `NotFound` before any phase lookup or canonical phase creation.
          - Checks that `storage.phase_toml_path(&resolved_target)?.is_file() || canonical_phase_title(&resolved_target).is_some()`, returning `Err(TrackerError::NotFound { kind: "Phase", id: resolved_target })` otherwise.
          - When `dry_run` is `true`: performs ZERO disk writes and returns:
            `{ "dry_run": true, "id": prev_loc.stub.id, "item_id": prev_loc.stub.id, "from_phase": prev_loc.phase_id, "to_phase": resolved_target, "scope_id": prev_loc.scope_id, "would_move": prev_loc.phase_id != resolved_target }`.
          - When `dry_run` is `false`: calls `storage.move_item_to_phase(&prev_loc.stub.id, &resolved_target)?` and returns:
            `{ "dry_run": false, "id": detail.manifest.item.id, "item_id": detail.manifest.item.id, "from_phase": prev_loc.phase_id, "to_phase": new_loc.phase_id, "scope_id": new_loc.scope_id, "status": detail.manifest.item.status, "updated_at": detail.manifest.item.updated_at }`.
     - Update `every_listed_tool_has_a_handler_and_names_are_unique` in `crates/backend_core/src/mcp/mod.rs` to assert `tools.len() == 27`.
  2. `crates/backend_core/tests/mcp_protocol.rs`:
     - Update `all_mcp_tools_reject_unknown_fields_and_accept_orrery` to assert `tools.len() == 27` and include `"list_stages"` in the empty/null/`orrery` acceptance loop.
     - Add integration test `mcp_list_stages_set_active_stage_and_move_item_stage_flow`.
  3. `crates/nebulous_cli/tests/cli_integration.rs`:
     - Add `"list_stages"`, `"set_active_stage"`, and `"move_item_stage"` to the expected tool list in the stdio `tools/list` integration test.

Must still work:
  - All 24 existing MCP tools, `tools/list` JSON Schema 2020-12 compliance, strict unknown-field rejection, explicit `--root` preservation, and Orrery step-context tests (`mcp_orrery_context.rs`).

Drops: none

Tests:
  - `mcp_list_stages_set_active_stage_and_move_item_stage_flow` in `crates/backend_core/tests/mcp_protocol.rs`: initializes a standard project (`pre_production` active) with a `TASK-0001` item in `pre_production`, and exercises the JSON-RPC `tools/call` path:
    1. `list_stages` returns `active_phase == "pre_production"`, `total == 3`, and `pre_production` `total_items == 1`.
    2. `set_active_stage` with `{ "stage": "prod", "complete_previous": true }` (omitting `dry_run` -> defaults `true`) returns `dry_run == true`, `would_switch_to == "production"`, `would_complete_previous_phase == "pre_production"`, and leaves `project.active_phase == "pre_production"` and `pre_production` `status == InProgress` on disk.
    3. `set_active_stage` with `{ "stage": "no_such_stage" }` (default `dry_run: true`) returns `NotFound` (`isError: true`).
    4. `set_active_stage` with `{ "stage": "prod", "complete_previous": true, "dry_run": false }` switches `active_phase` to `"production"`, returns `completed_previous_phase == "pre_production"`, and `list_stages` shows `pre_production` status `"completed"` and `production` `active == true`.
    5. `move_item_stage` with `{ "item_id": "TASK-0001", "target_stage": "prod" }` (default `dry_run: true`) returns `dry_run == true`, `from_phase == "pre_production"`, `to_phase == "production"`, `would_move == true`, and leaves `TASK-0001` in `pre_production` on disk; unknown `item_id` and unknown `target_stage` both return `NotFound` (`isError: true`).
    6. `move_item_stage` with `{ "item_id": "TASK-0001", "target_stage": "prod", "dry_run": false }` moves `TASK-0001` to `"production"` and `list_stages` reflects `pre_production` `total_items == 0` and `production` `total_items == 1`.
  - Updated `all_mcp_tools_reject_unknown_fields_and_accept_orrery` and `every_listed_tool_has_a_handler_and_names_are_unique` verify all 27 tools.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && grep -qE '"list_stages"' crates/backend_core/src/mcp/mod.rs && grep -qE '"set_active_stage"' crates/backend_core/src/mcp/mod.rs && grep -qE '"move_item_stage"' crates/backend_core/src/mcp/mod.rs && grep -qE 'fn mcp_list_stages_set_active_stage_and_move_item_stage_flow' crates/backend_core/tests/mcp_protocol.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 60D: Update `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, and `CHANGELOG.md` for Phase 42 lifecycle stage features

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 60D: Document `neb stage --complete-previous` and the 3 new MCP lifecycle stage tools (`24 -> 27` tools) across `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, and `CHANGELOG.md` `[Unreleased]`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
  - docs/USAGE.md
  - docs/ARCHITECTURE.md
  - CHANGELOG.md
READ_ONLY_REFS:
  - crates/nebulous_cli/src/args.rs:200-210,418-450 (Commands::Stage, PhaseCommand::Use)
  - crates/backend_core/src/mcp/mod.rs:680-790 (tools_list definitions for list_stages, set_active_stage, move_item_stage)
  - scripts/check-neutral.sh:1-80 (neutrality token check)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter released `## [0.2.0]` or `## [0.1.0]` sections in `CHANGELOG.md`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qE 'complete_previous' crates/nebulous_cli/src/args.rs && grep -qE '"move_item_stage"' crates/backend_core/src/mcp/mod.rs

[MUTATION_SPEC]
Goal: Keep user-facing documentation, architecture reference, and the unreleased changelog accurate with the new `--complete-previous` CLI flag and the 27-tool MCP surface (`list_stages`, `set_active_stage`, `move_item_stage`).

Contract & Behavior:
  1. `README.md`:
     - Update the `neb mcp` bullet from `24 tools` to `27 tools`.
     - Add an example showing `neb stage prod --complete-previous` alongside `neb stage prod` in Quick Start.
  2. `docs/USAGE.md`:
     - Under §1 (`neb init`, `neb stage`, `neb move`), add a `neb stage prod --complete-previous` example explaining it marks the superseded active stage `completed`.
     - Under Part 3 (`neb mcp`), add a `### Lifecycle Stage MCP Tools (\`list_stages\`, \`set_active_stage\`, \`move_item_stage\`)` subsection documenting each tool's purpose, arguments (`stage`, `complete_previous`, `item_id`, `target_stage`, `dry_run` default `true` on mutations), and canonical alias support (`pre`/`prod`/`post`/`1`/`2`/`3`).
  3. `docs/ARCHITECTURE.md`:
     - Update the `mcp` bullet from `24 tools` to `27 tools` and note lifecycle stage management (`list_stages`, `set_active_stage`, `move_item_stage`).
     - Note `--complete-previous` in the CLI subcommands bullet.
  4. `CHANGELOG.md`:
     - Under `## [Unreleased]`, add a `### Added` section with concise entries for:
       - `--complete-previous` on `neb stage` and `neb phase use` (backed by `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options`), marking the superseded active stage `completed` with `end_date` and reopening previously completed target stages to `in_progress`.
       - MCP lifecycle stage tools `list_stages`, `set_active_stage`, and `move_item_stage` (`27` tools total, with `dry_run: true` defaults on stage mutations).
     - Keep all released sections (`## [0.2.0]`, `## [0.1.0]`) untouched and ensure `bash scripts/check-neutral.sh` passes.

Must still work:
  - `scripts/check-neutral.sh` exits 0 with zero allowlisted hits.
  - Full workspace formatting, clippy, and tests remain green.

Drops: none

Tests:
  - Static and neutrality verification: `bash scripts/check-neutral.sh` and full workspace Base gate exit 0, and anchored doc greps confirm all four updated files contain the new CLI/MCP contract entries.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && grep -qE '27 tools' README.md && grep -qE -- '--complete-previous' README.md && grep -qE 'list_stages' docs/USAGE.md && grep -qE '27 tools' docs/ARCHITECTURE.md && grep -qE 'move_item_stage' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 43 Step Contracts

### STEP 61A: Harden `deny.toml` for full transitive RUSTSEC coverage (`unmaintained = "all"`, `unsound = "all"`)

* **Recommended Command:** `/goal`
* **Advances:** `TASK-0212`

```text
[STEP_ID]
STEP 61A: Upgrade `deny.toml` `[advisories]` to transitive enforcement (`unmaintained = "all"`, `unsound = "all"`) and verify zero RUSTSEC/yanked/unmatched-license findings against the locked dependency graph.

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml
READ_ONLY_REFS:
  - .phased/interfaces/phase-43.md (§1, §4, §5)
  - deny.toml:1-39
  - Cargo.toml:1-25
  - crates/backend_core/Cargo.toml:1-43
  - crates/nebulous_cli/Cargo.toml:1-34
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Cargo.toml, Cargo.lock, any Rust source files, or GitHub workflow files. Do not add advisory `ignore` entries or `[[bans.skip]]` suppressions to `deny.toml`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Enforce transitive RUSTSEC unmaintained and unsound checks in `deny.toml` and verify zero advisory errors and zero `license-not-encountered` warnings (confirming `TASK-0212` `"BSD-2-Clause"` removal from `ca59b97`).

Contract & Behavior:
  1. `deny.toml`: update `[advisories]` per `.phased/interfaces/phase-43.md` §1 (`unmaintained = "all"`, add `unsound = "all"`, keep `db-urls`, `yanked = "deny"`, and `ignore = []`) and update the inline comment above `unmaintained` so it accurately describes full direct + transitive enforcement.
  2. `deny.toml`: keep `[graph]`, `[bans]` (zero `skip` entries), `[licenses]` (10 active SPDX entries, zero `"BSD-2-Clause"`), and `[sources]` unchanged per `.phased/interfaces/phase-43.md` §1 and §4.
  3. Halt rule: if `cargo deny` surfaces any transitive unmaintained or unsound advisory, halt and report the advisory ID and `cargo tree -i <crate>` chain rather than adding any `ignore` entry.

Must still work:
  - Locked workspace builds and tests (`cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`).
  - Existing `cargo deny check advisories bans licenses sources` invocations in `.github/workflows/{ci,security,release}.yml`.
  - `scripts/check-neutral.sh` exits 0 with zero allowlisted lines.

Drops: none

Tests:
  - Transitive RUSTSEC + license hygiene check: run `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` against the workspace -> exits 0 with `advisories ok, bans ok, licenses ok, sources ok` and zero `license-not-encountered` warnings.
  - Config key verification: verify `unmaintained = "all"`, `unsound = "all"`, `yanked = "deny"`, `ignore = []`, and absence of `"BSD-2-Clause"` and `[[bans.skip]]` in `deny.toml` -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace && bash scripts/check-neutral.sh && grep -qE '^unmaintained = "all"$' deny.toml && grep -qE '^unsound = "all"$' deny.toml && grep -qE '^yanked = "deny"$' deny.toml && grep -qE '^ignore = \[\]$' deny.toml && ! grep -qE '"BSD-2-Clause"|^\[\[bans\.skip' deny.toml && cargo deny --locked check -D license-not-encountered advisories bans licenses sources

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 61B: Harden `.github/workflows/release.yml` (SemVer hyphen prerelease detection + `scripts/check-neutral.sh`) and verify workflow parity

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 61B: Switch `.github/workflows/release.yml` `prerelease` detection from `startsWith(v0.)` to SemVer hyphen (`contains(github.ref_name, '-')`), add `bash scripts/check-neutral.sh` to `build-linux-x86_64`, and verify SHA-pinning and Rust static-gate parity across `ci.yml`, `security.yml`, and `release.yml`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/release.yml
READ_ONLY_REFS:
  - .phased/interfaces/phase-43.md (§2.1, §2.2, §4)
  - .github/workflows/release.yml:1-234
  - .github/workflows/ci.yml:1-68
  - .github/workflows/security.yml:1-31
  - scripts/check-neutral.sh:1-80
  - scripts/release-check.sh:1-90
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.github/workflows/ci.yml`, `.github/workflows/security.yml`, `scripts/release-check.sh`, or any Rust source files. Do not unpin any GitHub Action commit SHA or alter workflow permissions, `.tar.gz`/`.mcpb` packaging, or `publish-registry` OIDC/cosign steps. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Ensure tagged stable `v0.x.y` releases (such as `v0.2.1`) publish as non-prerelease GitHub Releases (`Latest`) and fail fast on any distro-specific neutrality violation, with verified SHA-pinning and static-gate parity across all three workflows.

Contract & Behavior:
  1. `.github/workflows/release.yml`: implement §2.1 of `.phased/interfaces/phase-43.md`:
     - In `jobs.build-linux-x86_64.steps`, insert `Neutrality check (no distro-specific names)` running `bash scripts/check-neutral.sh` immediately after `Checkout repository` and before `Release guard`.
     - In `jobs.publish.steps` (`softprops/action-gh-release`), replace `prerelease: ${{ startsWith(github.ref_name, 'v0.') }}` with `prerelease: ${{ contains(github.ref_name, '-') }}`.
  2. Cross-workflow verification: confirm `.github/workflows/ci.yml`, `.github/workflows/security.yml`, and `.github/workflows/release.yml` satisfy all §2.2 parity invariants (every `uses:` pinned to a 40-char lowercase hex commit SHA, `cargo-deny-action` runs `check advisories bans licenses sources` in all three workflows, and `ci.yml` + `release.yml` both run `bash scripts/check-neutral.sh`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace`).

Must still work:
  - Release build, archive/checksum packaging, `install.sh` smoke test, `.mcpb` packing, `server.json` rendering, MCP `initialize` smoke test, and `publish-registry` verification steps in `.github/workflows/release.yml`.
  - `scripts/release-check.sh` and `scripts/check-neutral.sh` remain unchanged and exit 0.

Drops: none

Tests:
  - Neutrality & prerelease expression check: verify `release.yml` contains `run: bash scripts/check-neutral.sh` and `prerelease: ${{ contains(github.ref_name, '-') }}` and no longer contains `startsWith(github.ref_name, 'v0.')` -> passes.
  - Workflow SHA-pinning & static-gate parity check: verify every `uses:` line across `.github/workflows/{ci,security,release}.yml` ends with `@[0-9a-f]{40}` (plus optional comment) and all required `cargo-deny`/`fmt`/`clippy`/`test`/`check-neutral` commands are present -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && grep -qE '^[[:space:]]+run:[[:space:]]+bash scripts/check-neutral\.sh$' .github/workflows/release.yml && grep -qE '^[[:space:]]+run:[[:space:]]+bash scripts/check-neutral\.sh$' .github/workflows/ci.yml && grep -qF "prerelease: \${{ contains(github.ref_name, '-') }}" .github/workflows/release.yml && ! grep -qF "startsWith(github.ref_name, 'v0.')" .github/workflows/release.yml && ! grep -nE '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+' .github/workflows/ci.yml .github/workflows/security.yml .github/workflows/release.yml | grep -vE '@[0-9a-f]{40}([[:space:]]+#|$)' && grep -qF 'command: check advisories bans licenses sources' .github/workflows/ci.yml && grep -qF 'command: check advisories bans licenses sources' .github/workflows/security.yml && grep -qF 'command: check advisories bans licenses sources' .github/workflows/release.yml && grep -qF 'cargo fmt --all -- --check' .github/workflows/release.yml && grep -qF 'cargo clippy --locked --workspace --all-targets -- -D warnings' .github/workflows/release.yml && grep -qF 'cargo test --locked --workspace' .github/workflows/release.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 61C: Reconcile `.rocket/` component metadata (`scripts.toml`, `scripts.md`, `backend_core.md`) and verify `rktb audit --strict`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 61C: Sync `.rocket/components/scripts.toml`, `.rocket/components/scripts.md`, and `.rocket/components/backend_core.md` with `.github/workflows/security.yml` and the 27-tool MCP server, and verify `rktb audit --strict` with zero `HierarchyDrift` warnings.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .rocket/components/scripts.toml
  - .rocket/components/scripts.md
  - .rocket/components/backend_core.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-43.md (§3.1, §3.2, §3.3, §3.4, §4)
  - .rocket/project.toml:1-32
  - .rocket/components/scripts.toml:1-46
  - .rocket/components/scripts.md:1-12
  - .rocket/components/backend_core.md:1-11
  - crates/backend_core/tests/mcp_protocol.rs:485-500 (tools.len() == 27)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `.rocket/project.toml`, any other `.rocket/components/*` file, `.tracker/`, or any Rust/workflow files. Do not alter `id`, `name`, `kind`, `position`, `features`, or `external_tasks` in `scripts.toml`. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Bring Rocket Bench blueprints into exact parity with the repository's `.github/workflows/security.yml` workflow and 27-tool MCP server while preserving clean `rktb audit --strict` status.

Contract & Behavior:
  1. `.rocket/components/scripts.toml`: per `.phased/interfaces/phase-43.md` §3.1, add `".github/workflows/security.yml",` to `files = [...]` alongside `ci.yml` and `release.yml`, keeping all other metadata, grid coordinates (`col = 0, row = 2`), `features`, and `external_tasks` intact.
  2. `.rocket/components/scripts.md`: per `.phased/interfaces/phase-43.md` §3.2, update line 9 to list `.github/workflows/{ci.yml,security.yml,release.yml}` alongside `deny.toml`.
  3. `.rocket/components/backend_core.md`: per `.phased/interfaces/phase-43.md` §3.3, update line 7 from `24-tool JSON-RPC 2.0` to `27-tool JSON-RPC 2.0`.
  4. Rocket Bench hierarchy invariant: per `.phased/interfaces/phase-43.md` §3.4 and the `rocket-bench` skill, preserve the dual sub-component invariant (`parent_id` in child `.toml` matched by a `kind = "contains"` edge in `.rocket/project.toml`, zero partial hierarchy) and unique `[position]` grid coordinates inside `[grid] cols = 8 / rows = 6`.

Must still work:
  - `rktb --path . audit --strict` exits 0 with zero `[ERROR]` findings and zero `[WARN] HierarchyDrift` warnings.
  - `scripts/check-neutral.sh` exits 0 across all tracked `.rocket/**` files.

Drops: none

Tests:
  - Blueprint audit: run `rktb --path . audit --strict` -> exits 0 with `No audit findings.` and zero `HierarchyDrift` lines.
  - Content & neutrality checks: verify `.github/workflows/security.yml` appears in `.rocket/components/scripts.toml` and `security.yml` in `.rocket/components/scripts.md`, `27-tool JSON-RPC 2.0` appears in `.rocket/components/backend_core.md` (no `24-tool`), and `bash scripts/check-neutral.sh` exits 0 -> passes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && rktb --path . audit --strict && ! rktb --path . audit --strict 2>&1 | grep -q 'HierarchyDrift' && grep -qF '".github/workflows/security.yml"' .rocket/components/scripts.toml && grep -qF 'security.yml' .rocket/components/scripts.md && grep -qF '27-tool JSON-RPC 2.0' .rocket/components/backend_core.md && ! grep -qF '24-tool' .rocket/components/backend_core.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 44 Step Contracts

### STEP 62A: Align `README.md` with documentation standards

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 62A: Align `README.md` with documentation standards (canonical `TheInfoMoose` CI/Security/Release badges, navigation index, explicit starting points/`$PATH`/validation steps, single-unit code blocks, and TUI key parity).

[SCOPE_LOCK]
ALLOWED_FILES:
  - README.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-44.md (§1, §2, §6)
  - README.md:1-159
  - scripts/install.sh:53-187 (usage, --user/--system/--prefix/--skip-build/--uninstall, PATH note)
  - .github/workflows/ci.yml:31-42 (Linux build prerequisites)
  - .github/workflows/security.yml:1-31 (security workflow filename)
  - crates/nebulous_cli/src/tui/state.rs:835-917 (handle_key: arrow pane cycling, Ctrl+C quit)
  - scripts/check-neutral.sh:12-34 (banned tokens)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `docs/`, `CHANGELOG.md`, `scripts/`, `Cargo.toml`, `Cargo.lock`, or any Rust source files. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Make `README.md` a concise, operationally clear entry point that satisfies `documentation-policy.md` and matches live badges, install options, TUI keybindings, and 27-tool MCP details.

Contract & Behavior:
  1. `README.md`: update badges, documentation navigation index (`docs/ARCHITECTURE.md`, `docs/USAGE.md`, `CHANGELOG.md`), overview, installation flows, `$PATH` instructions, separate copyable post-install and MCP validation steps, single-unit code blocks, unmistakable placeholders (`<tag>`, `<repo-path>`, `<prefix-dir>`) with substitution notes, and TUI keybindings parity (`←`/`→`, `Ctrl+C`) per `.phased/interfaces/phase-44.md` §1 and §2.
  2. Enforce one execution unit per fenced code block across every install path and usage quick-start example (no multi-command or mutually-exclusive alternative bundles in a single block).
  3. Preserve factual, hype-free prose with zero color-palette-as-headline framing, zero `vi`/`vim`/`nvim` references, zero sensitive host data, and zero banned distro tokens per `scripts/check-neutral.sh`.

Must still work:
  - `.github/workflows/release.yml` packaging of `README.md`.
  - Relative links (`docs/ARCHITECTURE.md`, `docs/USAGE.md`, `CHANGELOG.md`, `LICENSE`, `crates/backend_core`, `crates/nebulous_cli`) resolve to existing repository paths.
  - `bash scripts/check-neutral.sh` exits 0 with zero allowlisted lines.

Drops: none

Tests:
  - Badge, navigation, `$PATH`, validation & key-parity checks: verify canonical `TheInfoMoose/Nebulous` badges for `ci.yml`, `security.yml`, and `release.yml` (zero lowercase `theinfomoose/Nebulous`), relative links to `docs/ARCHITECTURE.md`, `docs/USAGE.md`, and `CHANGELOG.md`, `export PATH=`, `neb --version`, `Ctrl+C`, and absence of `/abs/path/to/your/repo` -> passes.
  - Neutrality & workspace gate: run `Base gate` and `bash scripts/check-neutral.sh` -> exits 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && grep -qF 'https://github.com/TheInfoMoose/Nebulous/actions/workflows/ci.yml' README.md && grep -qF 'https://github.com/TheInfoMoose/Nebulous/actions/workflows/security.yml' README.md && grep -qF 'https://github.com/TheInfoMoose/Nebulous/actions/workflows/release.yml' README.md && ! grep -qF 'theinfomoose/Nebulous' README.md && grep -qF 'CHANGELOG.md' README.md && grep -qF 'docs/ARCHITECTURE.md' README.md && grep -qF 'docs/USAGE.md' README.md && grep -qF 'export PATH=' README.md && grep -qF 'neb --version' README.md && grep -qF 'Ctrl+C' README.md && ! grep -qF '/abs/path/to/your/repo' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 62B: Align `docs/USAGE.md` with documentation standards & live CLI/TUI/MCP parity

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 62B: Align `docs/USAGE.md` with documentation standards (remove palette-as-headline framing, enforce single-unit code blocks with starting points/transitions/validation steps and explicit placeholders) and bring CLI flags, TUI keys, and all 27 MCP tools to live parity.

[SCOPE_LOCK]
ALLOWED_FILES:
  - docs/USAGE.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-44.md (§1, §3, §6)
  - docs/USAGE.md:1-397
  - crates/nebulous_cli/src/args.rs:14-742 (Cli, Commands and all subcommand flags)
  - crates/nebulous_cli/src/tui/state.rs:835-917 (handle_key shortcuts)
  - crates/backend_core/src/mcp/mod.rs:28-32,573-999 (SUPPORTED_MCP_PROTOCOL_VERSIONS, 27-tool catalog)
  - scripts/check-neutral.sh:12-34 (banned tokens)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `README.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, or any Rust/script files. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Bring `docs/USAGE.md` into full compliance with `documentation-policy.md` and complete parity with live `neb` CLI flags, TUI keybindings, and all 27 `neb mcp` tools.

Contract & Behavior:
  1. `docs/USAGE.md`: remove "Retro Amber" / color-palette headline framing from the title, intro, Part 2 heading, and Part 2 layout list per `.phased/interfaces/phase-44.md` §1 and §3.1 (retaining CRT phosphor amber-on-black only as a concise secondary styling detail).
  2. `docs/USAGE.md`: add explicit starting points, prerequisites (`$PATH` for `~/.local/bin`, TTY `>= 64x20` for TUI), brief step transitions, separate copyable validation commands, and unmistakable placeholders (`<repo-path>`, `<subdir>`, `<tag>`, `<project-folder>`, `<tool-name>`) with substitution notes, and split every multi-command or mutually-exclusive code block into one execution unit per block per `.phased/interfaces/phase-44.md` §1 and §3.2.
  3. `docs/USAGE.md`: document all live CLI flags listed in `.phased/interfaces/phase-44.md` §3.3, update the TUI shortcuts table (`←`/`→`, `1`–`9`, `Ctrl+C`) per §3.4, and add the complete 27-tool MCP reference across all 4 suites per §3.5 while preserving the detailed Lifecycle Stage, `plan_import`, `.mcpb`, protocol-version, and Orrery step-context subsections.

Must still work:
  - `.github/workflows/release.yml` packaging of `docs/USAGE.md`.
  - Neutral `Orbit` examples and zero banned distro tokens (`bash scripts/check-neutral.sh` exits 0).
  - Zero `vi`/`vim`/`nvim` references and zero sensitive host data.

Drops: none

Tests:
  - Palette-headline & placeholder cleanup check: verify zero `Retro Amber` or `P3 Phosphor Amber-on-Black Palette` headline strings and zero stale `/path/to/repo`, `/abs/path/to/workspace`, `/abs/path/to/repo`, or `<that folder>` placeholders in `docs/USAGE.md` -> passes.
  - CLI/TUI/27-tool MCP parity check: verify `export PATH=`, `Ctrl+C`, `←`, all listed CLI flags (`--phase-id`, `--dry-run`, `--copy=`, `--commit-changes`, `--pat-stdin`, `--tracker-only`, `--no-restore`, `--no-use`, `--complete-previous`), and all 27 MCP tool names appear in `docs/USAGE.md` -> passes.
  - Neutrality & workspace gate: run `Base gate` and `bash scripts/check-neutral.sh` -> exits 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && ! grep -qi 'retro amber' docs/USAGE.md && ! grep -qF 'P3 Phosphor Amber-on-Black Palette' docs/USAGE.md && ! grep -qE '/path/to/repo|/abs/path/to/workspace|/abs/path/to/repo|<that folder>' docs/USAGE.md && grep -qF 'export PATH=' docs/USAGE.md && grep -qF 'Ctrl+C' docs/USAGE.md && grep -qF '←' docs/USAGE.md && grep -qF -- '--phase-id' docs/USAGE.md && grep -qF -- '--dry-run' docs/USAGE.md && grep -qF -- '--copy=' docs/USAGE.md && grep -qF -- '--commit-changes' docs/USAGE.md && grep -qF -- '--pat-stdin' docs/USAGE.md && grep -qF -- '--tracker-only' docs/USAGE.md && grep -qF -- '--no-restore' docs/USAGE.md && grep -qF -- '--no-use' docs/USAGE.md && grep -qF -- '--complete-previous' docs/USAGE.md && for t in get_active_task list_items get_item_context list_crate_boundaries create_item update_item_status close_item_with_fix record_regression list_projects switch_project list_stages set_active_stage move_item_stage ingest_project_directory upsert_component_manifest promote_component_to_scope plan_import record_rolling_update record_verification_run pin_stable_release rollback_to_pinned_release git_status git_fetch git_pull git_push git_commit_documented git_sync; do grep -qF "$t" docs/USAGE.md || exit 1; done

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 62C: Reconcile `docs/ARCHITECTURE.md` & `.rocket/components/docs.md` parity and backfill `CHANGELOG.md` `[Unreleased]`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 62C: Fix live-code drifts in `docs/ARCHITECTURE.md`, remove palette-headline phrasing from `.rocket/components/docs.md`, and backfill `CHANGELOG.md` `[Unreleased]` with all post-`v0.2.0` security fixes and Phase 43 hardening ahead of `v0.2.1`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - docs/ARCHITECTURE.md
  - CHANGELOG.md
  - .rocket/components/docs.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-44.md (§1, §4.1, §4.2, §4.3, §6)
  - docs/ARCHITECTURE.md:1-130
  - CHANGELOG.md:1-82
  - .rocket/components/docs.md:1-10
  - crates/backend_core/src/lib.rs:1-28 (public modules including error)
  - crates/backend_core/src/storage/compat.rs:8-18 (MAX_*_SCHEMA_VERSION)
  - crates/backend_core/src/models/item.rs:51-80 (MAX_ITEM_SCHEMA_VERSION)
  - crates/backend_core/src/workflow/lifecycle.rs:506-530 (close_item_reporting)
  - crates/backend_core/src/watcher/mod.rs:76-85,371-375 (is_atomic_temp_file)
  - crates/nebulous_cli/src/tui/state.rs:90-157 (CreateModalState, CloseModalState, MoveModalState, ActiveModal)
  - scripts/bump-version.sh:43-65 (CHANGELOG.md Unreleased preconditions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not stamp `## [0.2.1]` in `CHANGELOG.md` (deferred to STEP 62D) and do not rewrite historical `[0.2.0]` or `[0.1.0]` sections. Do not modify `.rocket/project.toml`, `.rocket/components/*.toml`, `Cargo.toml`, `Cargo.lock`, or any Rust files. Never touch /srv/devshare/NovOS.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Achieve exact live-code parity in `docs/ARCHITECTURE.md` and `.rocket/components/docs.md` and ensure `CHANGELOG.md` `[Unreleased]` accurately records every post-`v0.2.0` change before `scripts/bump-version.sh 0.2.1` stamps the release.

Contract & Behavior:
  1. `docs/ARCHITECTURE.md`: apply all 6 code-parity corrections per `.phased/interfaces/phase-44.md` §4.1 (remove `O_NOFOLLOW` from `SecureStorage` while keeping it on `storage`, add `error` module, state `MAX_PROJECT/PHASE/SCOPE_SCHEMA_VERSION = 1` and `MAX_ITEM_SCHEMA_VERSION = 2`, include `close_item_reporting` and `set_active_phase_with_options`/`ActivePhaseChange`, clarify `is_atomic_temp_file` delegating to `storage::atomic::is_temp_atomic_path`, and update modal struct names to `CreateModalState`, `CloseModalState`, `MoveModalState`).
  2. `.rocket/components/docs.md`: update line 5 from `Amber-on-Black TUI scaling locks` to `responsive TUI layout and scaling locks` per `.phased/interfaces/phase-44.md` §4.2, preserving `.rocket/` dual sub-component hierarchy invariants (`parent_id` + matching `kind = "contains"` edges; zero partial hierarchy) and unique grid coordinates.
  3. `CHANGELOG.md`: backfill `## [Unreleased]` per `.phased/interfaces/phase-44.md` §4.3 (adding `.github/workflows/security.yml`, `serde_json` `1.0.157`, `release.yml` SemVer hyphen prerelease + `check-neutral.sh`, `bump-version.sh` PR-first instructions, Phase 44 documentation alignment, `git2` `0.22.0` / `RUSTSEC-2026-0706`, `pin-project-lite` `0.2.19` + `"BSD-2-Clause"` prune, and `deny.toml` `unmaintained = "all"` / `unsound = "all"`), keeping all existing `[Unreleased]` items and leaving `[0.2.0]` / `[0.1.0]` unchanged and zero `## [0.2.1]` heading.

Must still work:
  - `bash scripts/bump-version.sh --dry-run 0.2.1` exits 0 (proves single non-empty `## [Unreleased]` and no existing `## [0.2.1]`).
  - `rktb --path . audit --strict` exits 0 with zero `[ERROR]` findings and zero `[WARN] HierarchyDrift` warnings.
  - `bash scripts/check-neutral.sh` exits 0 with zero allowlisted entries.

Drops: none

Tests:
  - Architecture & Rocket Bench parity check: verify all 6 `docs/ARCHITECTURE.md` markers (`CreateModalState`, `CloseModalState`, `MoveModalState`, `MAX_ITEM_SCHEMA_VERSION`, `close_item_reporting`, `set_active_phase_with_options`, `is_atomic_temp_file`, `error.rs`, zero `SecureStorage.*O_NOFOLLOW`, zero backticked `CreateModal`/`CloseModal`/`MoveModal`), updated `.rocket/components/docs.md`, and `rktb --path . audit --strict` with zero `HierarchyDrift` -> passes.
  - Changelog & bump pre-check: verify all backfilled `[Unreleased]` tokens (`RUSTSEC-2026-0706`, `0.22.0`, `pin-project-lite`, `BSD-2-Clause`, `unmaintained = "all"`, `unsound = "all"`, `security.yml`, `serde_json`, `contains(github.ref_name`) and `bash scripts/bump-version.sh --dry-run 0.2.1` -> exits 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && bash scripts/check-neutral.sh && rktb --path . audit --strict && ! rktb --path . audit --strict 2>&1 | grep -q 'HierarchyDrift' && ! grep -E 'SecureStorage.*O_NOFOLLOW' docs/ARCHITECTURE.md && grep -qF 'error.rs' docs/ARCHITECTURE.md && grep -qF 'MAX_ITEM_SCHEMA_VERSION' docs/ARCHITECTURE.md && grep -qF 'close_item_reporting' docs/ARCHITECTURE.md && grep -qF 'set_active_phase_with_options' docs/ARCHITECTURE.md && grep -qF 'is_atomic_temp_file' docs/ARCHITECTURE.md && grep -qF 'CreateModalState' docs/ARCHITECTURE.md && grep -qF 'CloseModalState' docs/ARCHITECTURE.md && grep -qF 'MoveModalState' docs/ARCHITECTURE.md && ! grep -qE '`(Create|Close|Move)Modal`' docs/ARCHITECTURE.md && ! grep -qF 'Amber-on-Black TUI scaling locks' .rocket/components/docs.md && grep -qF 'RUSTSEC-2026-0706' CHANGELOG.md && grep -qF '0.22.0' CHANGELOG.md && grep -qF 'pin-project-lite' CHANGELOG.md && grep -qF 'BSD-2-Clause' CHANGELOG.md && grep -qF 'unmaintained = "all"' CHANGELOG.md && grep -qF 'unsound = "all"' CHANGELOG.md && grep -qF 'security.yml' CHANGELOG.md && grep -qF 'serde_json' CHANGELOG.md && grep -qF "contains(github.ref_name, '-')" CHANGELOG.md && bash scripts/bump-version.sh --dry-run 0.2.1

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 62D: Bump workspace to `0.2.1` via `scripts/bump-version.sh 0.2.1` and verify release & supply-chain gates

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 62D: Run `scripts/bump-version.sh 0.2.1` to update `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` (`## [0.2.1] - YYYY-MM-DD`) and verify `scripts/release-check.sh v0.2.1`, `Base gate`, `--locked` checks, neutrality, and `cargo deny`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
READ_ONLY_REFS:
  - .phased/interfaces/phase-44.md (§5, §6)
  - scripts/bump-version.sh:1-151 (version bump & release-check staging)
  - scripts/release-check.sh:1-90 (tag/Cargo.toml/CHANGELOG verification)
  - Cargo.toml:9-17 ([workspace.package].version, backend_core workspace dep)
  - mcpb/manifest.json:1-10 (0.0.0 template — must stay untouched)
  - server.json:1-21 (0.0.0 template — must stay untouched)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `mcpb/manifest.json`, `server.json`, `crates/*/Cargo.toml`, `scripts/`, `deny.toml`, or any Rust source files. Do not create git commits or git tags. Never touch /srv/devshare/NovOS.

[PRE_GATE]
grep -qF 'actions/workflows/security.yml' README.md && ! grep -qF 'theinfomoose/Nebulous' README.md && grep -qF 'get_active_task' docs/USAGE.md && ! grep -qi 'retro amber' docs/USAGE.md && grep -qF 'CreateModalState' docs/ARCHITECTURE.md && grep -qF 'RUSTSEC-2026-0706' CHANGELOG.md && bash scripts/bump-version.sh --dry-run 0.2.1

[MUTATION_SPEC]
Goal: Stamp workspace release version `0.2.1` cleanly across `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` and pass every release, static, neutrality, and supply-chain verification gate.

Contract & Behavior:
  1. Execute `CARGO_NET_OFFLINE=true bash scripts/bump-version.sh 0.2.1` from the repository root per `.phased/interfaces/phase-44.md` §5.1–§5.2 (updates `[workspace.package].version` and `[workspace.dependencies].backend_core.version` in `Cargo.toml` to `"0.2.1"`, updates only `backend_core` and `nebulous_cli` workspace entries in `Cargo.lock` to `"0.2.1"`, and stamps `## [0.2.1] - YYYY-MM-DD` under an empty `## [Unreleased]` in `CHANGELOG.md`).
  2. Leave `mcpb/manifest.json` (`"version": "0.0.0"`) and `server.json` (`"version": "0.0.0"`) untouched per `.phased/interfaces/phase-44.md` §5.3.
  3. Do not run `git commit` or `git tag` (printed only as informational `Next` steps by `bump-version.sh`).

Must still work:
  - `bash scripts/release-check.sh v0.2.1` exits 0 and emits the full non-empty `0.2.1` release notes.
  - Locked workspace builds, clippy, and tests (`--locked`) pass with zero external dependency changes in `Cargo.lock`.
  - `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` exits 0 with zero advisory errors or license warnings.
  - `bash scripts/check-neutral.sh` exits 0.

Drops: none

Tests:
  - Release check & manifest verification: run `bash scripts/release-check.sh v0.2.1`, verify `Cargo.toml` workspace/backend_core version is `0.2.1`, verify `Cargo.lock` has `0.2.1` for `backend_core` and `nebulous_cli`, verify dated `## [0.2.1] - YYYY-MM-DD` in `CHANGELOG.md`, and verify `mcpb/manifest.json` and `server.json` still carry `"0.0.0"` -> passes.
  - Static, locked, neutrality & supply-chain gates: run `Base gate`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `bash scripts/check-neutral.sh`, and `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` -> all exit 0.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace && bash scripts/check-neutral.sh && bash scripts/release-check.sh v0.2.1 > /dev/null && grep -qE '^version = "0\.2\.1"$' Cargo.toml && grep -qE '^backend_core = \{ path = "crates/backend_core", version = "0\.2\.1" \}$' Cargo.toml && awk '/^name = "(backend_core|nebulous_cli)"$/ { getline; if ($0 != "version = \"0.2.1\"") exit 1; found++ } END { if (found != 2) exit 1 }' Cargo.lock && grep -qE '^## \[0\.2\.1\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$' CHANGELOG.md && grep -qF '"version": "0.0.0"' mcpb/manifest.json && grep -qF '"version": "0.0.0"' server.json && cargo deny --locked check -D license-not-encountered advisories bans licenses sources

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```
