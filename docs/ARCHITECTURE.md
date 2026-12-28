# Nebulous Architecture & 4-Tier `.tracker/` Schema

Nebulous is architected around a strict separation between **fast top-level indexes** (Tiers 1–3) and **authoritative atomic item storage** (Tier 4), backed by a shared cross-platform Rust library (`backend_core`) consumed by the `neb` CLI and terminal UI (`nebulous_cli`) as well as the `neb mcp` JSON-RPC 2.0 server.

```mermaid
flowchart TD
    subgraph Frontends["Terminal, Agent & CI Frontends"]
        CLI["neb CLI (crates/nebulous_cli)"]
        TUI["neb / neb tui Terminal UI (crates/nebulous_cli::tui)"]
        MCP["neb mcp JSON-RPC 2.0 Server (backend_core::mcp)"]
    end

    subgraph Core["Shared Engine (crates/backend_core)"]
        Models["4-Tier, 3-Stage, Registry & Component Models (models/)"]
        Ingestion["Two-Stage Directory Scanner & Pinning (ingestion/)"]
        Storage["Cross-Platform Atomic I/O, Locking, ID Allocator & Reconciler (storage/)"]
        Workflow["3-Stage Lifecycle, Predictive Assist ('What's Next'), Timer & Metrics (workflow/)"]
        AgentCtx["Bounded Agent Prompt Synthesizer (agent_context/)"]
        Crypto["SecureStorage Keyring + AES-256-GCM Vault & SSH Keys (crypto/)"]
        GitSync["git2 Fetch/Pull/Push, CAS HEAD & Enforced Commit Policy (git_sync/)"]
        Planning["Roadmap Parser & Idempotent source_ref Plan Importer (planning/)"]
        Watcher["notify Filesystem Watcher (watcher/)"]
    end

    subgraph Disk["Global Config & Per-Project .tracker/ Hierarchy"]
        Reg["Global Registry: <config_dir>/nebulous/projects.toml + vault.enc"]
        Comp["Component Manifests: <subdir>/nebulous.component.toml"]
        T1["Tier 1: .tracker/project.toml + .timer.toml + .lock"]
        T2["Tier 2: .tracker/phases/<stage_id>/phase.toml"]
        T3["Tier 3: .../domains/<scope_id>/scope.toml"]
        T4["Tier 4: .../items/<ITEM_ID>/item.toml + desc.md"]
    end

    CLI --> Core
    TUI --> Core
    MCP --> Core
    Storage --> Reg
    Ingestion --> Comp
    Storage --> T1
    Storage --> T2
    Storage --> T3
    Storage --> T4
    T1 --> T2 --> T3 --> T4
```

---

## 1. Crate Responsibilities

### `crates/backend_core`
The foundational library crate with zero UI dependencies:
- **`models`**: Strongly typed Serde structs and enums for all 4 tiers (`ProjectManifest`, `PhaseManifest`, `ScopeManifest`, `ItemManifest`, `ItemDetail`, `ActiveTimer`), canonical 3-stage definitions (`CANONICAL_PHASES`: `pre_production`, `production`, `post_production`, `resolve_phase_alias`), `GlobalProjectRegistry` (`projects.toml`), `ComponentManifest` (`nebulous.component.toml`), and `jiff`-backed UTC timestamps/dates (`models::time`).
- **`error`** (`crates/backend_core/src/error.rs`): Structured `TrackerError` enum and crate-wide `Result` alias.
- **`crypto`**:
  - **`SecureStorage`**: Cross-platform secret storage using native OS keyrings (`linux-native`, `apple-native`, `windows-native`) paired with an authenticated **AES-256-GCM encrypted file vault fallback** (`<config_dir>/nebulous/vault.enc`, `vault.key`, and `vault.lock`). Uses mode-aware atomic writes (`0600` on Unix; user-only ACL via `icacls` with inheritance removed on Windows), split-brain prevention between keyring and vault, and `Zeroize` memory scrubbing for secrets and PATs.
  - **`KeyPairManager`**: Generates, imports, retrieves, and deletes Ed25519 OpenSSH keypairs (`ssh-key`) and HTTPS Personal Access Tokens (PATs) per project/remote, with explicit `allow_strip_passphrase` policy controls (`import_ssh_key_file_with_policy`, `TrackerStorage::import_ssh_keypair_with_policy`).
- **`ingestion`**:
  - **Two-Stage Directory Scanner**: Walks project directories using `ignore::WalkBuilder` (respecting `.gitignore` and skipping `.git/`, `.tracker/`, `target/`, `node_modules/`, `dist/`, `build/`, `__pycache__/`, `.venv/`).
  - Auto-detects ecosystem markers (`Cargo.toml`, `package.json`, `pyproject.toml`, `CMakeLists.txt`, `Makefile`, `Dockerfile`, `nebulous.component.toml`) and functional directories (`scripts/`, `config/`), recording normalized relative file paths (`files = [...]`).
  - Supports writing `nebulous.component.toml`, pinning `last_known_good` release snapshots (`pin_component_release`), rolling back (`rollback_component_to_pinned`, validating explicit `item_id` before mutating the manifest), and promoting components into Tier 3 domain scopes mirrored across all stages (`promote_component_to_scope`).
  - Rolls back newly written `nebulous.component.toml` files atomically if a subsequent manifest write or `.tracker/project.toml` update fails in `write_component_manifest` or `ingest_project_directory`.
- **`storage`**:
  - **Locking & Path Safety (`storage/mod.rs`)**: Serializes every `.tracker/` write behind an exclusive advisory lock (`.tracker/.lock` via `fd-lock`), rejects symlinked `.tracker/` roots, uses `O_NOFOLLOW` on Unix opens, enforces canonical containment (`contained_path`), and blocks unsafe system directories as project roots (`validate_safe_project_root`).
  - **`atomic`**: Mode-aware write-to-temp-plus-rename (`atomic_write_bytes_with_mode`, sibling pattern `.<filename>.tmp.<pid>.<seq>`) with `File::sync_all()` and Unix parent-directory fsync. There is no non-atomic fallback; on Windows, read-only attributes and transient handle locks are retried before returning an error. Unified `is_temp_atomic_path` filtering prevents temp files from being treated as repository state across `git_sync`, `workflow::assist`, and `watcher`.
  - **`compat`**: Per-tier `schema_version` validation (`check_readable`, `stamp`) enforcing `MAX_PROJECT_SCHEMA_VERSION = 1`, `MAX_PHASE_SCHEMA_VERSION = 1`, `MAX_SCOPE_SCHEMA_VERSION = 1`, and `MAX_ITEM_SCHEMA_VERSION = 2` (tasks require schema version 2; bugs and features use 1), unknown-key preservation across read-modify-write cycles (`unknown_keys`, `merge_unknown`), and skipping too-new Tier 4 items during reconciliation so older binaries never corrupt newer manifests.
  - **`id`**: Monotonic sequential ID allocation (`BUG-0001`, `FEAT-0001`, `TASK-0001`) backed by `[counters]` in `project.toml` plus an on-disk high-water mark scan, and opt-in collision-resistant hash IDs (`id_scheme = "hash"` producing `BUG-7F3A2C`, `FEAT-4B19E0`, `TASK-9C04D2`).
  - **`reconcile`**: Full tree walker (`TrackerStorage::reconcile_indexes`) that treats Tier 4 `item.toml` manifests as the single source of truth and rebuilds Tier 3 `scope.toml` stubs, Tier 2 `phase.toml` completion summaries, and Tier 1 `project.toml` counters.
- **`workflow`**:
  - **`lifecycle`**: Item creation, status transitions, automatic cross-stage scope mirroring (`ensure_scope_across_phases`), active-stage switching with optional completion of the superseded stage (`set_active_phase_with_options`, returning `ActivePhaseChange` for `--complete-previous`), single-call item stage movement (`move_item_to_phase`, cleaning up `BUG-*`/`FEAT-*`/`TASK-*` stubs), automated work start (`start_work_item`), closing/merging with automatic timer stop and commit SHA capture (`close_item`, `close_item_reporting`), single-lock close + commit + rollback (`close_item_and_commit`), and reopening with automatic `recurrence_count` and `iteration_count` increments (`reopen_item`).
  - **`assist`**: Predictive context and field inference (`infer_scope_from_context`, `resolve_active_or_inferred_item_id`, `predict_defaults`) and the ranked `"What's Next"` recommendation engine (`compute_whats_next`, `WhatsNextReport`, `NextRecommendation`, `NextActionKind`).
  - **`timer`**: Persistent session timer (`start_timer`, `stop_timer`, `timer_status`, `log_time`) stored in `.tracker/.timer.toml`, with per-session cap (`metrics.max_session_minutes`, default `480`) and quarantine of corrupt/orphaned timer files to `.tracker/.timer.toml.bak`.
  - **`metrics`**: Project-wide effort valuation (`target_daily_hours`), stagnant item detection (`stagnant_item_threshold_days`), item recurrence hotspots, and scope-level bug hotspot aggregation (`compute_metrics`).
- **`agent_context`**: Synthesizes `@file` reference tags and self-contained **Bounded Agent Prompts** (`export_agent_context`, `export_file_refs`, `synthesize_bounded_prompt`) that constrain AI coding assistants to the scope's target directory, surface prior fix attempts, and sanitize single-line untrusted fields and Unicode bidirectional control characters.
- **`git_sync`**: Native `git2` integration supporting `git_fetch`, `git_pull`, `git_push`, `validate_documented_commit`, and `git_commit_documented` enforcing `[git.commit_policy]` (`[<ITEM_ID>](<scope>) <summary>`, opt-in `allow_empty_ok`). Protects ref updates with `HEAD` compare-and-swap (`advance_head_cas`) across commits and normal-merge pulls (rolling back the working tree on concurrent `HEAD` movement or failed post-merge index reconciliation), and pins `libgit2` HTTPS PAT credentials to the configured remote host with cross-host redirects disabled.
- **`mcp`**: Stateful JSON-RPC 2.0 `stdio` Model Context Protocol server (`McpServer`) exposing 27 tools across Task & Boundary Management, Lifecycle Stage Management (`list_stages`, `set_active_stage`, `move_item_stage`), Project & Component Ingestion, Release Engineering, and Policy-Validated Git Operations. Supports protocol versions `2025-11-25` (default), `2025-06-18`, `2025-03-26`, and `2024-11-05`, both newline-delimited JSON and `Content-Length` framing (`8 MiB` max message size), `dry_run: true` defaults on mutating/network tools, strict input validation (`deny_unknown_fields`, strict enums, phase alias resolution), workspace-relative output paths, session-scoped `switch_project` by default, strict `--root` preservation without falling back to the global active project, and Orrery step-context (`orrery.step_title`) resolution on `plan_import`, `update_item_status`, and `close_item_with_fix`. Packaged as a Linux `x86_64` `.mcpb` bundle (`mcpb/manifest.json`) and registered in the MCP Registry (`server.json`, `io.github.TheInfoMoose/nebulous`).
- **`planning`**: Parses `## Step Execution Roadmap` Markdown tables (`parse_roadmap`) and idempotently imports plan steps as `task` items keyed by `source_ref` (`import_plan`, `ImportReport`).
- **`watcher`**: Recursive `notify` filesystem watcher (`TrackerWatcher`) that filters out read-only events and atomic sibling temp files via `is_atomic_temp_file` (delegating to `storage::atomic::is_temp_atomic_path`) and reconciles `.tracker/` indexes on external changes; rescan events trigger a full reconcile, malformed `item.toml` files are skipped and reported, and the TUI subscribes for live reload.

### `crates/nebulous_cli` (`neb` binary)
A CLI-first terminal and agent interface built with `clap`, `ratatui`, and `crossterm`:
- **CLI Subcommands & Zero-ID Shortcuts (`args.rs`, `commands/mod.rs`, `main.rs`)**: Supports one-command `neb init`, zero-ID `neb start`, `neb done`, `neb show`, `neb context`, `neb move`, `neb stage` (including `--complete-previous` on `neb stage` and `neb phase use`), and `neb next`, plus `--json` structured output across every subcommand, zeroized PAT input handling, and `neb mcp` stdio dispatch.
- **Clipboard (`clipboard.rs`)**: Copies exported agent context and prompts via `arboard` on a worker thread with a bounded timeout (`500ms`), falling back to an OSC 52 terminal escape sequence when the system clipboard is unavailable or times out.
- **Interactive TUI (`tui/theme.rs`, `tui/state.rs`, `tui/render.rs`, `tui/mod.rs`)**:
  - **State & Event Loop (`mod.rs`, `state.rs`)**: Subscribes to `TrackerWatcher` for live reload, tracks a wall-clock active timer, supports dynamic custom stage keys (`1`–`9`), hash-ID column sizing, item filtering, and unwind-safe terminal restoration (`PanicHookGuard`).
  - **Responsive Layout & Modals (`render.rs`, `theme.rs`)**: Enforces a 3-pane layout at `width >= 110`, a 2-pane + bottom inspector drawer layout at `64 <= width < 110`, and a minimum-viewport guard below `64×20`. Modals (`CreateModalState`, `CloseModalState`, `MoveModalState`, variants of `ActiveModal`) use `locked_centered_rect`, multiline wrapped descriptions, horizontal cursor-window scrolling (`input_scroll_window`), dynamic stage-key hints, and inline required-field validation.

---

## 2. Global Config & 4-Tier `.tracker/` Directory Hierarchy

```text
<os_config_dir>/nebulous/                             # ~/.config/nebulous (Linux) | ~/Library/Application Support/nebulous (macOS) | %APPDATA%\nebulous (Windows)
├── projects.toml                                     # Global Multi-Project Registry
├── vault.enc                                         # AES-256-GCM encrypted credential vault fallback (0600 on Unix; user-only ACL on Windows)
├── vault.key                                         # Vault master-key seed, base64 (0600 on Unix; user-only ACL on Windows; not used when NEBULOUS_VAULT_MASTER_KEY is set)
└── vault.lock                                        # Advisory lock held during vault read-modify-write and vault.key creation

<workspace_root>/
├── nebulous.component.toml                           # Optional root or per-subdirectory component & pin manifest
└── .tracker/
    ├── .gitignore                                    # Ignores .lock, .timer.toml, and .timer.toml.bak
    ├── .lock                                         # Exclusive advisory write lock (fd-lock)
    ├── project.toml                                  # Tier 1: Global project manifest, counters, [components] & [git.commit_policy]
    ├── .timer.toml                                   # Ephemeral active session timer (when running)
    ├── .timer.toml.bak                               # Backup of a corrupt .timer.toml moved aside on recovery
    └── phases/
        ├── pre_production/                           # Stage 1: Planning & Design (mirrored scopes)
        │   ├── phase.toml
        │   └── domains/
        ├── production/                               # Stage 2: Active Implementation (mirrored scopes)
        │   ├── phase.toml                            # Tier 2: Stage manifest & scope registry
        │   └── domains/
        │       ├── inbox/
        │       │   ├── scope.toml                    # Tier 3: Default unscoped triage inbox
        │       │   └── items/
        │       └── backend_core/
        │           ├── scope.toml                    # Tier 3: Domain scope manifest, bound_component, tracked_files & item stubs
        │           └── items/
        │               ├── BUG-0001/
        │               │   ├── item.toml             # Tier 4: Authoritative item metadata & history
        │               │   └── desc.md               # Tier 4: Markdown specification & Fix Log
        │               ├── FEAT-0001/
        │               │   ├── item.toml
        │               │   └── desc.md
        │               └── TASK-0001/
        │                   ├── item.toml
        │                   └── desc.md
        └── post_production/                          # Stage 3: Verification, Polish & Release (mirrored scopes)
            ├── phase.toml
            └── domains/
```
