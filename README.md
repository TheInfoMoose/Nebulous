# Nebulous

[![CI](https://github.com/theinfomoose/Nebulous/actions/workflows/ci.yml/badge.svg)](https://github.com/theinfomoose/Nebulous/actions/workflows/ci.yml)
[![Release](https://github.com/theinfomoose/Nebulous/actions/workflows/release.yml/badge.svg)](https://github.com/theinfomoose/Nebulous/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Nebulous** is a CLI-first, local-first, Git-backed project, bug, and task tracker written in Rust for developers, multi-component codebases, and AI coding agents. All project states are stored in human-readable TOML manifests and Markdown files under `.tracker/`.

## Overview

- **Three Interfaces on One Store**:
  - **`neb` CLI**: Ergonomic command-line workflow with zero-ID shortcuts, predictive scope/item inference, and `--json` output across subcommands.
  - **`neb` / `neb tui`**: Interactive terminal UI with live `.tracker/` reload, stage switching, item filtering, and create/close/move modals.
  - **`neb mcp`**: Built-in JSON-RPC 2.0 `stdio` Model Context Protocol server exposing 27 tools (protocol `2025-11-25`, with `dry_run` defaults on mutating/network calls).
- **4-Tier `.tracker/` Hierarchy**:
  - **Tier 1 (`project.toml`)**: Project metadata, stage registry, component catalog, metrics/timer settings, `[git.commit_policy]`, and sequential (`BUG-XXXX`, `FEAT-XXXX`, `TASK-XXXX`) or opt-in hash IDs (`id_scheme = "hash"`).
  - **Tier 2 (`phases/<stage_id>/phase.toml`)**: Stage status, registered domain scopes, and roll-up completion counts.
  - **Tier 3 (`.../domains/<scope_id>/scope.toml`)**: Scope metadata (`target`, `tech_stack`, `bound_component`, `tracked_files`) and lightweight item stubs for fast indexing.
  - **Tier 4 (`.../items/<ITEM_ID>/item.toml` + `desc.md`)**: Authoritative item metadata, effort logs, fix/recurrence history, and Markdown specification.
- **3-Stage Lifecycle & Cross-Stage Scope Mirroring**: `neb init` scaffolds `pre_production` (`pre`/`1`), `production` (`prod`/`2`), and `post_production` (`post`/`3`). Domain scopes mirror across all registered stages, and items move between stages with `neb move`.
- **Predictive Assist, Plan Import & Enforced Commits**: Infers target scope from CWD, dirty Git files, or active timer; ranks upcoming work via `neb next`; imports Markdown roadmap tables idempotently via `neb plan import`; ingests project components (`nebulous.component.toml`) with release pinning/rollback; exports bounded agent prompts (`neb context`); and enforces `[<ITEM_ID>](<scope>) <summary>` commits via `neb done -c` or `git_commit_documented`.

| Crate | Output | Role |
| :--- | :--- | :--- |
| [`crates/backend_core`](crates/backend_core) | `backend_core` (lib) | 4-tier atomic TOML/Markdown storage, 3-stage lifecycle, predictive assist, directory ingestion & pinning, timer/metrics, bounded agent context, encrypted credential vault & SSH keypairs, `git2` sync, `notify` watcher, and 27-tool MCP server. |
| [`crates/nebulous_cli`](crates/nebulous_cli) | `neb` (bin) | CLI subcommands, interactive `ratatui` TUI (`neb` / `neb tui`), clipboard integration, and `neb mcp` stdio entrypoint. |

---

## Installation

### Prebuilt Release Archive (Linux x86_64)

Download `nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz` and its `.sha256` from the GitHub Releases page:

```bash
sha256sum -c nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz.sha256
tar xzf nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz
cd nebulous-<tag>-x86_64-unknown-linux-gnu

# Installs the prebuilt `neb` binary to ~/.local/bin (no Rust toolchain required)
./install.sh --user
```

### MCP Bundle & Registry (Linux x86_64)

Each GitHub Release attaches `nebulous-mcp-<tag>-linux-x86_64.mcpb`, and releases are listed in the MCP Registry as `io.github.TheInfoMoose/nebulous`.

### Install from a Git Checkout

```bash
# Build and install to ~/.local/bin (default)
./scripts/install.sh --user

# Or install system-wide to /usr/local/bin
./scripts/install.sh --system

# Uninstall
./scripts/install.sh --uninstall
```

### Build from Source (Linux, macOS, Windows)

Prebuilt binaries are published for Linux (`x86_64-unknown-linux-gnu`). On macOS and Windows, build from source with Rust stable:

```bash
cargo build --workspace --release
```

---

## Usage

### 1. Initialize & Capture Items

`neb` operates on the `.tracker/` directory found in the current directory or its ancestors (or pass `--root <PATH>`). Launched outside a workspace, the TUI opens the active project from `projects.toml` (`neb project list` / `neb project switch`).

```bash
# Scaffold pre_production, production, and post_production, ingest components, and register the project
neb init

# Capture bugs, features, and tasks (scope is inferred from CWD or dirty Git files when --scope is omitted)
neb bug "Fix empty array deserialization" --severity high
neb feat "Add bounded agent prompt export" --severity medium
neb task "Extract roadmap parser into planning module"

# Preview or apply roadmap import from a stepped plan file
neb plan import STEPPED_IMPLEMENTATION_PLAN.md
neb plan import STEPPED_IMPLEMENTATION_PLAN.md --write

# Show the ranked "What's Next" queue
neb next
```

### 2. Zero-ID Workflow & Stage Transitions

```bash
# Start the top recommended item (marks in_progress, starts timer, copies bounded agent prompt)
neb start
# Preview selection without modifying state
neb start --dry-run

# Inspect the active item or export its bounded agent prompt
neb show
neb context

# Move the active item across stages and switch the active stage
neb move prod
neb stage prod
# Switch the active stage and mark the superseded active stage completed
neb stage prod --complete-previous

# Close the active item and create a policy-validated commit `[<ID>](<scope>) <summary>`
neb done -m "Handle empty array deserialization in TOML parser" -c
```

### 3. Interactive Terminal UI

```bash
neb
# or explicitly:
neb tui
```

Key bindings:
- `1`–`9`: Switch the viewed stage (`1` Pre-Production, `2` Production, `3` Post-Production, or custom stages; use `neb stage` to change the active stage)
- `Tab` / `Shift+Tab` or `h` / `l`: Cycle pane focus (`Scopes` / `Items` / `Details`) or modal fields
- `j` / `k` or `↑` / `↓`: Move selection or scroll details (`PgUp` / `PgDn` / `J` / `K`)
- `b` / `f` / `t`: Create a new Bug / Feature / Task
- `s`: Start work on the selected/recommended item
- `d`: Close the selected/active item
- `m`: Move the selected item to another stage
- `c`: Copy bounded agent context | `i`: Ingest & promote components | `n`: Jump to `"What's Next"` | `r`: Reload `.tracker/` | `/`: Filter items | `q` / `Esc`: Quit / Cancel

### 4. MCP Server (`neb mcp`)

Run `neb mcp` as a JSON-RPC 2.0 `stdio` server (tested with **Orrery**, **Claude Code**, and **Antigravity** `agy`):

```json
{
  "mcpServers": {
    "nebulous": {
      "command": "neb",
      "args": ["mcp", "--root", "/abs/path/to/your/repo"]
    }
  }
}
```

`--root` is optional when the client launches `neb mcp` from inside the repository; when provided, it is strictly preserved without falling back to the global active project.

---

## Documentation & License

- [**Architecture & 4-Tier Schema (`docs/ARCHITECTURE.md`)**](docs/ARCHITECTURE.md) — Crate internals, 4-tier `.tracker/` layout, atomic storage & locking, credential vault, Git commit policy, and MCP server design.
- [**Full Usage Guide (`docs/USAGE.md`)**](docs/USAGE.md) — Complete CLI subcommand reference, TUI guide, and MCP client configuration snippets.

Released under the [MIT License](LICENSE).
