# Changelog

All notable changes to Nebulous are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions: `0.0.x` = alpha, `0.1.x` = beta, `1.0.0` = first stable release.

## [Unreleased]

## [0.2.1] - 2026-12-28

### Added
- `--complete-previous` flag on `neb stage` and `neb phase use` (backed by `ActivePhaseChange` and `TrackerStorage::set_active_phase_with_options`), marking the superseded active stage `completed` with `end_date` and reopening previously completed target stages to `in_progress`.
- MCP lifecycle stage tools `list_stages`, `set_active_stage`, and `move_item_stage` (`27` tools total, with `dry_run: true` defaults on stage mutations).
- Daily and dependency-lockfile-triggered RustSec supply-chain audit workflow (`.github/workflows/security.yml`).

### Changed
- Aligned `backend_core` dependencies on `thiserror` 2, `aes-gcm` 0.11, `sha2` 0.11, `getrandom` 0.4 (replacing `rand` 0.8), and `notify` 8.
- Disabled `arboard`'s unused default `image-data` feature in `nebulous_cli`.
- Upgraded workspace `serde_json` to `1.0.157`.
- Updated `.github/workflows/release.yml` to run `scripts/check-neutral.sh` and detect GitHub prereleases via SemVer hyphen (`contains(github.ref_name, '-')`) so stable `v0.x.y` tags publish as non-prerelease releases.
- Updated `scripts/bump-version.sh` release instructions for PR-first merges into protected `main`.
- Aligned `README.md`, `docs/USAGE.md`, and `docs/ARCHITECTURE.md` with operational documentation standards (single-unit command blocks, explicit `$PATH` and validation steps, canonical badges, complete 27-tool MCP reference, and code-parity updates).

### Security
- Updated yanked `serde` (`1.0.229` -> `>= 1.0.230`) and removed unused license entries from `deny.toml`.
- Upgraded `git2` to `0.22.0` (`libgit2-sys` `0.19.0+2.0.0`), resolving `RUSTSEC-2026-0706`.
- Updated yanked `pin-project-lite` (`0.2.17` -> `0.2.19`) and pruned the unused `"BSD-2-Clause"` license allowance from `deny.toml`.
- Hardened `deny.toml` `[advisories]` to full transitive enforcement (`unmaintained = "all"`, `unsound = "all"`).

## [0.2.0] - 2026-12-04

### Added
- MCP protocol `2025-11-25` support (now the default negotiated version) and Orrery step-context (`orrery.step_title`) resolution on `plan_import`, `update_item_status`, and `close_item`.
- Opt-in `allow_empty_ok` parameter (default `false`) on `git_commit_documented` and MCP `git_commit_documented`.
- Dynamic custom phases and hash-ID column sizing in the TUI, plus footer `[r] Reload` legend and dynamic stage key hints in `MoveModal`.
- MCP bundle: each release attaches `nebulous-mcp-vX.Y.Z-linux-x86_64.mcpb` (Linux x86_64), and the release workflow lists it in the MCP Registry as `io.github.TheInfoMoose/nebulous` once the `mcp-registry` environment approves.
- `allow_strip_passphrase` policy variants `KeyPairManager::import_ssh_key_file_with_policy` and `TrackerStorage::import_ssh_keypair_with_policy` to control whether encrypted SSH keys may have their passphrase stripped on import.

### Changed
- MCP `git_fetch` `dry_run` default aligned to `true`, and `switch_project` now defaults to session-scoped switching rather than mutating the global registry.
- MCP tool responses return workspace-relative paths and enforce strict input validation (`deny_unknown_fields`, strict enums, and phase alias resolution) across all 24 tools.
- `neb done -c` close, commit, and rollback now run under a single `.tracker/.lock` acquisition in `backend_core`.
- `arboard` clipboard calls are bounded by a worker-thread timeout with automatic OSC 52 fallback.
- `scripts/bump-version.sh` validates staged files via `release-check.sh --root` before mutating the repository, and `scripts/install.sh` fixes `--prefix /` and skips rebuilding when `NEBULOUS_BIN_DIR` is set.
- Completed Phase 34 neutrality cleanup: changed `default_rolling_dep_kind` to `"cargo"`, decoupled `TrackerError::UnsupportedSchema` from the `neb` binary name, scrubbed leftover OS/ISO/GUI tokens across source, tests, and docs, and ratcheted `scripts/check-neutral.sh` to zero allowlisted entries.

### Fixed
- TUI `CreateModal` multiline description wrapping, line breaks, and severity highlight display, plus `PanicHookGuard::drop` unwind handling and stage/timer bar compact layout fallback.
- Component rollback (`neb component rollback` and MCP `rollback_to_pinned_release`) validates explicit `--item` / `item_id` before mutating `nebulous.component.toml`.
- Working-tree rollback when post-merge index reconciliation fails during `git pull`, and `move_item_to_phase` cleanup of `TASK-*` stubs.
- TUI responsive footer handling (default footer and active `status_message` branch keep `[q] Quit` unclipped down to `64` columns) and dynamic stage-key hints for custom stage counts.
- MCP `git_commit_documented` `dry_run: true` runs full read-only `validate_documented_commit` checks (explicit `item_id`, `tracker_only`/path rules, path safety/existence, and `[git.commit_policy]`), alongside `rollback_to_pinned_release` explicit `item_id` dry-run validation.
- `neb mcp --root <dir>` preserves the explicit root and returns `TrackerRootNotFound` instead of falling back to the global `active_project` or CWD when `<dir>` lacks `.tracker/`.
- `HEAD` compare-and-swap protection across `git_commit_documented` (documented and plain branches), `stage_and_commit_tracker`, and `pull_repo_with_auth` normal-merge commits (rolling back the merge checkout on concurrent `HEAD` movement), doc-rollback error surfacing, and accurate `close_item_and_commit` rollback when an external `HEAD` move causes commit failure (preserving `.tracker/` only when `close_item_and_commit` itself advanced `HEAD`).
- Atomic rollback of `nebulous.component.toml` when `.tracker/project.toml` write fails in `write_component_manifest` and of already-written `nebulous.component.toml` files in `ingest_project_directory` when a later manifest write or `.tracker/project.toml` write fails, plus single-write manifest updates with full tracking-item rollback and persistence error reporting in MCP `record_rolling_update`.
- Unified strict `is_temp_atomic_path` filtering (`.<name>.tmp.<pid>.<seq>`) across `git_sync`, `workflow::assist`, and `watcher`.

### Security
- Hardened `.tracker/` and vault file safety: reject symlinked `.tracker/` roots, use `O_NOFOLLOW` on Unix opens, mode-aware atomic vault writes, keyring/vault split-brain fix, and `zeroize` for PAT material.
- Pinned `libgit2` HTTPS PAT credentials to the configured remote host and disabled cross-host redirects.
- Sanitized single-line untrusted fields and Unicode bidirectional format characters in `synthesize_bounded_prompt`.
- Updated `url` (`>= 2.5.9`) for `RUSTSEC-2026-0592`.
- Updated `curve25519-dalek` (`>= 5.1.0`) for `RUSTSEC-2026-0620`.

## [0.1.0] - 2026-11-18

First beta (0.1.0).

### Added
- Task items (`TASK-XXXX`): `neb task` and the TUI `t` key.
- `neb plan import` and the MCP `plan_import` tool import roadmap tables from a stepped plan file (dry run by default).
- Opt-in hash item IDs (`id_scheme = "hash"`).
- Schema versions on all four tracker tiers. Unknown keys are preserved, and items written by a newer version are skipped and reported.
- Timer: per-session cap, idempotent stop, and quarantine of a corrupt or orphaned timer file.
- MCP: `dry_run` (default true) on tools that write or use the network, and protocol version negotiation.
- TUI: live reload, wall-clock timer, and clipboard copy with Wayland and OSC 52 fallback.

### Changed
- Every tracker write takes a cross-process lock on `.tracker/.lock`, and vault writes take their own file lock.
- MCP `tools/call` results carry `content`, `structuredContent` and `isError`, and stdio framing recovers from bad frames.
- Dates and times use jiff instead of chrono. Stored formats are unchanged.
- When no item can be inferred, the error suggests `neb next` instead of naming a recommendation.
- CI runs on Linux, macOS and Windows.

### Removed
- The release engine and `neb release` (moved to a separate project).

### Security
- System directories can't be project roots on Linux, macOS (including `/private/...`) or Windows.
- Vault files get user-only permissions on Windows (ACL), as on Unix.
- `cargo deny` passes with zero open RustSec advisories.

Releases v0.0.1–v0.0.4 predate this file; see their GitHub Release notes.
