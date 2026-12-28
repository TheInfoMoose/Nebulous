# Phase 44 Authoritative Interface Reference

**Phase goal:** Align `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `.rocket/components/docs.md`, and `CHANGELOG.md` with documentation standards (`documentation-policy.md`) and live workspace parity, backfill `CHANGELOG.md` `[Unreleased]` for all post-`v0.2.0` security and workflow changes, and bump the workspace to `0.2.1` verified by `scripts/release-check.sh v0.2.1`, `Base gate`, and `cargo deny`.
**Scope:** Documentation & changelog (`.rocket/` component `docs`: `README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `.rocket/components/docs.md`) and workspace version artifacts (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` via `scripts/bump-version.sh`).

## §1 Shared Documentation & Operational Clarity Standards

All documentation edits in Phase 44 MUST satisfy:
1. **Direct, factual prose:** No marketing hype, slogans, or filler.
2. **Color palette is never a headline feature:** Never present "Retro Amber" or the CRT Amber-on-Black palette in document titles, section headings, or top-level feature summaries. Mention the CRT phosphor amber-on-black theme only as a concise secondary styling detail inside `docs/USAGE.md` Part 2.
3. **One execution unit per code block:** Never lump sequential multi-stage commands, mutually exclusive install/config alternatives, or commands that require manual inspection between them into a single fenced code block.
4. **Operational clarity:**
   - State an explicit starting point (working directory, tool/terminal context, and prerequisites) before Step 1 of every workflow or install path.
   - State brief step transitions and expected end states between dependent steps.
   - Present verification/validation commands as distinct, copyable code blocks — never buried inside prose paragraphs.
   - Include explicit `$PATH` instructions (`export PATH="$HOME/.local/bin:$PATH"` / shell profile `~/.bashrc` or `~/.zshrc`, and `target/release` guidance) wherever binaries install outside default `$PATH`.
5. **Placeholders & safety:**
   - Use unmistakable angle-bracket placeholders (`<tag>`, `<repo-path>`, `<subdir>`, `<prefix-dir>`, `<tool-name>`, `<project-folder>`) with explicit substitution notes.
   - Use reserved placeholders only (`example.com`, `192.0.2.0/24`, `testuser`) if synthetic network/user examples appear; zero real IPs, emails, tokens, or host paths.
   - Zero `vi`/`vim`/`nvim` references (`editor-policy.md`).
   - Zero banned distro tokens (`bash scripts/check-neutral.sh` exits `0` with `0` allowlisted entries).

## §2 `README.md` Contract (`STEP 62A`)

1. **Canonical badges (top of `README.md`):**
   - `CI`: `https://github.com/TheInfoMoose/Nebulous/actions/workflows/ci.yml/badge.svg` -> `https://github.com/TheInfoMoose/Nebulous/actions/workflows/ci.yml`
   - `Security`: `https://github.com/TheInfoMoose/Nebulous/actions/workflows/security.yml/badge.svg` -> `https://github.com/TheInfoMoose/Nebulous/actions/workflows/security.yml`
   - `Release`: `https://github.com/TheInfoMoose/Nebulous/actions/workflows/release.yml/badge.svg` -> `https://github.com/TheInfoMoose/Nebulous/actions/workflows/release.yml`
   - `License: MIT` badge preserved.
   - Zero lowercase `theinfomoose/Nebulous` URLs.
2. **Documentation navigation index:**
   - Relative-link menu linking all top-level project docs:
     - `docs/ARCHITECTURE.md`
     - `docs/USAGE.md`
     - `CHANGELOG.md`
3. **Overview & crate table:**
   - Keep `crates/backend_core` and `crates/nebulous_cli` crate table and 3-interface / 4-tier / 3-stage / 27-tool MCP (`2025-11-25`) factual summary accurate with zero palette-as-headline framing.
4. **Installation paths (one execution unit per code block, explicit starting points & prerequisites):**
   - **Prebuilt Release Archive (Linux `x86_64`):** explicit download directory starting point, explicit `<tag>` substitution note (e.g., `v0.2.1`), separate single-unit code blocks for checksum verification (`sha256sum -c`), extraction (`tar xzf`), entering the extracted directory (`cd`), and running `./install.sh --user`.
   - **MCP Bundle & Registry (Linux `x86_64`):** `nebulous-mcp-<tag>-linux-x86_64.mcpb` and MCP Registry ID `io.github.TheInfoMoose/nebulous`.
   - **Install from a Git Checkout:** explicit repository root starting point, prerequisites (Rust stable toolchain; on Linux, C/C++ build tools plus `pkg-config`, `cmake`, `clang`, OpenSSL and D-Bus development headers — e.g. `build-essential`, `pkg-config`, `cmake`, `clang`, `libssl-dev`, `libdbus-1-dev` on apt-based systems, phrased distro-neutrally without banned tokens per `scripts/check-neutral.sh`), separate single-unit code blocks for `--user` (`~/.local/bin`), `--system` (`/usr/local/bin`), `--prefix <prefix-dir>` (optional custom prefix), and `--uninstall`.
   - **Build from Source (Linux, macOS, Windows):** explicit repository root starting point, prerequisites, single-unit `cargo build --workspace --release` block, and explicit handoff note (`target/release/neb` or `./scripts/install.sh --skip-build` on Unix).
   - **`$PATH` configuration:** explicit subsection/step showing how to add `$HOME/.local/bin` (or `target/release`) to `$PATH` in `~/.bashrc` or `~/.zshrc`.
   - **Post-install validation (separate copyable step):** distinct validation blocks for `neb --version` and `neb --help`.
5. **Usage quick-start:**
   - Split all multi-command blocks into single execution units with concise starting-point context and expected outcomes.
   - **TUI keybindings parity:** include `←` / `→` alongside `Tab` / `Shift+Tab` / `h` / `l` for pane cycling, and `Ctrl+C` alongside `q` / `Esc` for quitting (matching `crates/nebulous_cli/src/tui/state.rs`).
   - **MCP quick-start:** replace `/abs/path/to/your/repo` with `<repo-path>` plus a substitution note, preserve strict `--root` explanation, and include a distinct copyable MCP validation step (e.g., `neb mcp --help` or a one-line JSON-RPC `initialize` request piped to `neb mcp`).

## §3 `docs/USAGE.md` Contract (`STEP 62B`)

1. **Title & palette framing cleanup:**
   - Title: `# Nebulous Usage Guide (\`neb\` CLI, Terminal UI & \`neb mcp\` Server)` (zero `Retro Amber` in title, intro, or Part 2 heading).
   - Part 2 heading: `## Part 2: Interactive Terminal UI (\`neb\` / \`neb tui\`)`.
   - In Part 2 layout/architecture subsection: lead with responsive layout breakpoints (`>= 110`, `64..109`, `< 64x20` minimum lock guard), ASCII header scaling, and modal accessibility (`[REQUIRED FIELD LOCK]`, dynamic `1`–`9` stage keys); document the CRT phosphor amber-on-black terminal palette only as a concise secondary styling detail (not as item #1 or a headline feature).
2. **Operational clarity & single-unit code blocks:**
   - Add explicit starting context & prerequisites at the start of Part 1 (repository directory or `--root <repo-path>`, and explicit `$PATH` prerequisite block `export PATH="$HOME/.local/bin:$PATH"` for `--user` installs), Part 2 (interactive TTY terminal `>= 64x20`), and Part 3 (installed `neb` binary on `$PATH`).
   - Split every multi-command code block in Parts 1, 2, and 3 into **one execution unit per code block** (including separating mutually exclusive alternatives like `neb` vs `neb tui`, `claude mcp add --scope user` vs `--scope project`, and `agy mcp add` with vs without `--root`).
   - Add brief step transitions/expected end states where steps depend on prior commands, and include separate copyable validation commands (e.g., `neb stage`, `neb next`, `neb sync-index`, and an MCP `initialize` validation block).
   - Replace all informal placeholders (`/path/to/repo`, `/abs/path/to/workspace`, `/abs/path/to/repo`, `<SUBDIR>`, `vX.Y.Z`, `<that folder>`, `<tool>`) with unmistakable placeholders (`<repo-path>`, `<subdir>`, `<tag>`, `<project-folder>`, `<tool-name>`) and explicit substitution notes.
3. **CLI flag parity (`crates/nebulous_cli/src/args.rs`):**
   - Ensure Part 1 covers all live flags noted as missing (matching exact `clap` definitions in `crates/nebulous_cli/src/args.rs`):
     - `neb init`: `--phase-id`, `--phase-title`, `--name`, `--no-ingest`, `--no-register`
     - `neb start`: `--dry-run`, `--copy=<true|false>` (`require_equals = true`, default `true`)
     - `neb done` / `neb close`: `-m` / `--summary` (alias `--message`), `-c` / `--commit-changes` (`bool`, creates a documented Git commit), `--commit <SHA>` (explicit commit short SHA override, no short flag), `--merged`, `--path` (alias `--paths`, requires `-c` / `--commit-changes`)
     - `neb sync`: `-i`, `-m`, `--path`, `--pat-stdin`, `--commit-only`
     - `neb git commit`: `-i`, `-m`, `--scope`, `--body`, `--path`, `--tracker-only`
     - `neb component init`: `--desc` (plus `--id`, `--name`, `--type`, `--stack`, `--tags`, `--flags`)
     - `neb component pin`: `--commit` (plus `--script`, `--flags`, `--dep`)
     - `neb component rollback`: `--no-restore` (plus `--item`, `--reason`)
     - `neb component promote`: `--phase`, `--files` (plus `--scope`)
     - `neb project add`: `--name`, `--tags` / `--tag`, `--no-use`
     - `neb stage` / `neb phase use`: `--complete-previous`
4. **TUI keyboard shortcut parity (`crates/nebulous_cli/src/tui/state.rs`):**
   - Update the shortcuts table to include `←` / `→` for pane focus cycling, `1`–`9` for dynamic viewed-stage switching, and `Ctrl+C` for quitting alongside `q` / `Esc`.
5. **Complete 27-tool MCP reference (`crates/backend_core/src/mcp/mod.rs:968-997`):**
   - Add a structured reference table in Part 3 documenting **all 27 MCP tools** across the 4 suites with brief purpose and `dry_run: true` default indicator:
     - **Suite 1 — Task & Boundary Management (8):** `get_active_task`, `list_items`, `get_item_context`, `list_crate_boundaries`, `create_item`, `update_item_status`, `close_item_with_fix`, `record_regression`
     - **Suite 2 — Project, Lifecycle Stage, Ingestion & Plan Management (9):** `list_projects`, `switch_project`, `list_stages`, `set_active_stage`, `move_item_stage`, `ingest_project_directory`, `upsert_component_manifest`, `promote_component_to_scope`, `plan_import`
     - **Suite 3 — Release Engineering (4):** `record_rolling_update`, `record_verification_run`, `pin_stable_release`, `rollback_to_pinned_release`
     - **Suite 4 — Policy-Validated Git Operations (6):** `git_status`, `git_fetch`, `git_pull`, `git_push`, `git_commit_documented`, `git_sync`
   - Retain the detailed subsections for Lifecycle Stage tools (`list_stages`, `set_active_stage`, `move_item_stage`), `plan_import`, protocol version negotiation (`2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05`), `.mcpb`, and Orrery step context (`orrery.step_title`).

## §4 `docs/ARCHITECTURE.md`, `.rocket/components/docs.md` & `CHANGELOG.md` Contract (`STEP 62C`)

### §4.1 `docs/ARCHITECTURE.md` Code-Parity Fixes
Correct all 6 live-code drifts while preserving existing structure, Mermaid diagram, neutrality, and zero palette-as-headline framing:
1. **`crypto` (`SecureStorage`, line 54):** Remove the inaccurate `O_NOFOLLOW` attribution from `SecureStorage` (`O_NOFOLLOW` is enforced in `storage/mod.rs` on `.tracker/` opens, not in `crypto/mod.rs`).
2. **`crates/backend_core` modules (lines 50–76):** Add the `error` module (`crates/backend_core/src/error.rs`: structured `TrackerError` and `Result` alias).
3. **`storage::compat` (line 64):** Document explicit schema version limits (`MAX_PROJECT_SCHEMA_VERSION = 1`, `MAX_PHASE_SCHEMA_VERSION = 1`, `MAX_SCOPE_SCHEMA_VERSION = 1`, `MAX_ITEM_SCHEMA_VERSION = 2` for `Task` items).
4. **`workflow::lifecycle` (line 68):** Include `close_item_reporting` alongside `close_item` / `close_item_and_commit`, and include `set_active_phase_with_options` / `ActivePhaseChange` (`--complete-previous` lifecycle transition).
5. **`watcher` (line 76):** Clarify that `TrackerWatcher` filters atomic temp files via `is_atomic_temp_file` delegating to `storage::atomic::is_temp_atomic_path`.
6. **`crates/nebulous_cli` TUI modals (line 84):** Replace stale struct names `CreateModal`, `CloseModal`, `MoveModal` with the live types `CreateModalState`, `CloseModalState`, `MoveModalState` (variants of `ActiveModal`).

### §4.2 `.rocket/components/docs.md` Parity & Hierarchy Invariant
- Update line 5 from `Amber-on-Black TUI scaling locks` to `responsive TUI layout and scaling locks` so `.rocket/components/docs.md` aligns with `docs/ARCHITECTURE.md` and §1.2.
- Preserve `.rocket/project.toml` and all `.rocket/components/*.toml` untouched; verify `rktb --path . audit --strict` exits `0` with zero `[ERROR]` findings and zero `[WARN] HierarchyDrift` warnings.

### §4.3 `CHANGELOG.md` `[Unreleased]` Backfill
- Keep a single `## [Unreleased]` header (required by `scripts/bump-version.sh:43-59`) and **do NOT** add `## [0.2.1]` yet (stamped in `STEP 62D`).
- Keep all existing `[Unreleased]` entries intact (`--complete-previous`, 3 MCP lifecycle stage tools, Phase 41 dependency alignment, `arboard` `image-data` disable, yanked `serde` update) and keep shipped `[0.2.0]` and `[0.1.0]` sections untouched.
- Add missing post-`v0.2.0` entries under Keep-a-Changelog subsections:
  - **`### Added`:**
    - Daily and dependency-lockfile-triggered RustSec supply-chain audit workflow (`.github/workflows/security.yml`).
  - **`### Changed`:**
    - Upgraded workspace `serde_json` to `1.0.157`.
    - Updated `.github/workflows/release.yml` to run `scripts/check-neutral.sh` and detect GitHub prereleases via SemVer hyphen (`contains(github.ref_name, '-')`) so stable `v0.x.y` tags publish as non-prerelease releases.
    - Updated `scripts/bump-version.sh` release instructions for PR-first merges into protected `main`.
    - Aligned `README.md`, `docs/USAGE.md`, and `docs/ARCHITECTURE.md` with operational documentation standards (single-unit command blocks, explicit `$PATH` and validation steps, canonical badges, complete 27-tool MCP reference, and code-parity updates).
  - **`### Security`:**
    - Upgraded `git2` to `0.22.0` (`libgit2-sys` `0.19.0+2.0.0`), resolving `RUSTSEC-2026-0706`.
    - Updated yanked `pin-project-lite` (`0.2.17` -> `0.2.19`) and pruned the unused `"BSD-2-Clause"` license allowance from `deny.toml`.
    - Hardened `deny.toml` `[advisories]` to full transitive enforcement (`unmaintained = "all"`, `unsound = "all"`).

## §5 `v0.2.1` Version Bump & Release Verification Contract (`STEP 62D`)

1. **Command:** Run `CARGO_NET_OFFLINE=true bash scripts/bump-version.sh 0.2.1` from repository root (`CARGO_NET_OFFLINE=true` ensures `cargo update --workspace` executes cleanly offline inside sandboxed containers without network access).
2. **Exact mutated files (`ALLOWED_FILES`):**
   - `Cargo.toml`: `[workspace.package].version = "0.2.1"` and `[workspace.dependencies].backend_core` `version = "0.2.1"`.
   - `Cargo.lock`: workspace entries `backend_core` and `nebulous_cli` updated from `"0.2.0"` to `"0.2.1"` with zero unrelated external dependency churn.
   - `CHANGELOG.md`: empty `## [Unreleased]` followed by dated `## [0.2.1] - YYYY-MM-DD` containing all `[Unreleased]` entries backfilled in `STEP 62C`.
3. **Explicitly untouched release templates:**
   - `mcpb/manifest.json` (`"version": "0.0.0"`) and `server.json` (`"version": "0.0.0"`, all-zero SHA-256 placeholder) MUST remain untouched (filled dynamically by `.github/workflows/release.yml` at tag time).
4. **Verification contract:**
   - `bash scripts/release-check.sh v0.2.1` exits `0` and outputs the non-empty `0.2.1` changelog notes.
   - `Base gate` (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`) exits `0`.
   - Locked parity (`cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace`) exits `0`.
   - `bash scripts/check-neutral.sh` exits `0`.
   - `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` exits `0`.

## §6 Cross-Step Invariants, Ownership Boundaries & Nebulous Traceability

- **Component ownership:**
  - `STEP 62A`, `STEP 62B`, and `STEP 62C` touch `.rocket/` component `docs` files (`README.md`, `docs/USAGE.md`, `docs/ARCHITECTURE.md`, `CHANGELOG.md`, `.rocket/components/docs.md`).
  - `STEP 62D` runs `scripts/bump-version.sh 0.2.1` (component `scripts`, read-only) to mutate workspace release artifacts (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`).
- **Execution dependency order:** `STEP 62A`, `STEP 62B`, and `STEP 62C` are independent (`PRE_GATE: true`) and may run in order without touching Rust source or Cargo manifests. `STEP 62D` depends on `STEP 62A`, `STEP 62B`, and `STEP 62C` so `v0.2.1` is stamped only after all Phase 44 documentation alignment and `CHANGELOG.md` `[Unreleased]` backfill have passed.
- **No Rust source edits:** Zero `.rs` files or `crates/*/Cargo.toml` files change in Phase 44.
- **Post-Phase 44 `[USER]` release separation:** Tagging `v0.2.1`, pushing PR/tag to GitHub, inspecting the released `.mcpb` (`TASK-0107`), approving `publish-registry`, and verifying the live MCP Registry listing (`TASK-0108`) remain in Post-Phase 44 `[USER]` Release & Verification so `phase-review` audits Phase 44 before any public release is cut.

| Roadmap / Nebulous Item | Stage / Scope | Covered By Section(s) | Planned Step(s) / Status |
| :--- | :--- | :--- | :--- |
| Phase 44 item 1 (`README.md` documentation standards alignment) | `post_production` / `docs` | `§1`, `§2`, `§6` | `STEP 62A` |
| Phase 44 item 2 (`docs/USAGE.md` documentation standards & parity) | `post_production` / `docs` | `§1`, `§3`, `§6` | `STEP 62B` |
| Phase 44 item 3 (`docs/ARCHITECTURE.md` + `docs.md` parity & `CHANGELOG.md` backfill) | `post_production` / `docs` | `§1`, `§4`, `§6` | `STEP 62C` |
| Phase 44 item 4 (`scripts/bump-version.sh 0.2.1` + `release-check.sh` + `Base gate` + `cargo deny`) | `post_production` / `scripts` | `§5`, `§6` | `STEP 62D` |
| `TASK-0107` (inspect released `.mcpb`) & `TASK-0108` (verify MCP Registry listing) | `post_production` / `inbox` (`open`) | `§6` | Deferred to Post-Phase 44 `[USER]` release after `phase-review` |
| `TASK-0111` (`ssh-key 0.7.0-rc.11`), `BUG-0068`, `BUG-0069`, `TASK-0220` | `post_production` / `backlog` | `§6` | Intentionally parked per 2026-12-27 recorded decision & Phase 43 review |
