# Nebulous

[![CI](https://github.com/TheInfoMoose/Nebulous/actions/workflows/ci.yml/badge.svg)](https://github.com/TheInfoMoose/Nebulous/actions/workflows/ci.yml)
[![Security](https://github.com/TheInfoMoose/Nebulous/actions/workflows/security.yml/badge.svg)](https://github.com/TheInfoMoose/Nebulous/actions/workflows/security.yml)
[![Release](https://github.com/TheInfoMoose/Nebulous/actions/workflows/release.yml/badge.svg)](https://github.com/TheInfoMoose/Nebulous/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Nebulous** is a CLI-first, local-first, Git-backed project, bug, and task tracker written in Rust for developers, multi-component codebases, and AI coding agents. All project state is stored in human-readable TOML manifests and Markdown files under `.tracker/`.

## Documentation

- [**Usage Guide (`docs/USAGE.md`)**](docs/USAGE.md) — Complete `neb` CLI subcommand reference, interactive TUI guide, and 27-tool MCP client configuration.
- [**Architecture & 4-Tier Schema (`docs/ARCHITECTURE.md`)**](docs/ARCHITECTURE.md) — Crate internals, 4-tier `.tracker/` layout, atomic storage and locking, credential vault, Git commit policy, and MCP server design.
- [**Changelog (`CHANGELOG.md`)**](CHANGELOG.md) — Release history and unreleased changes.

## Overview

- **Three Interfaces on One Store**:
  - **`neb` CLI**: Command-line workflow with zero-ID shortcuts, predictive scope/item inference, and `--json` output across subcommands.
  - **`neb` / `neb tui`**: Interactive terminal UI with live `.tracker/` reload, stage switching, item filtering, and create/close/move modals.
  - **`neb mcp`**: Built-in JSON-RPC 2.0 `stdio` Model Context Protocol server exposing 27 tools (protocol `2025-11-25`, with `dry_run` defaults on mutating and network calls).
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

### Prebuilt Release Archive (Linux `x86_64`)

**Starting point:** Open a terminal in the directory where you downloaded `nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz` and its `.sha256` checksum file from the GitHub Releases page. Replace `<tag>` with the release tag you downloaded (for example, `v0.2.1`). No Rust toolchain is required.

1. Verify the archive checksum (expected output ends with `OK`):

```bash
sha256sum -c nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz.sha256
```

2. Extract the archive:

```bash
tar xzf nebulous-<tag>-x86_64-unknown-linux-gnu.tar.gz
```

3. Change into the extracted release directory:

```bash
cd nebulous-<tag>-x86_64-unknown-linux-gnu
```

4. Install the prebuilt `neb` binary to `~/.local/bin`:

```bash
./install.sh --user
```

After installation completes, configure `$PATH` if needed and run the [Post-Install Validation](#post-install-validation) checks below.

### MCP Bundle & Registry (Linux `x86_64`)

Each GitHub Release attaches `nebulous-mcp-<tag>-linux-x86_64.mcpb` (replace `<tag>` with the release tag, such as `v0.2.1`), and releases are listed in the MCP Registry as `io.github.TheInfoMoose/nebulous`.

### Install from a Git Checkout

**Starting point:** Open a terminal at the root of a cloned Nebulous repository.

**Prerequisites:**
- Rust stable toolchain (`rustc` and `cargo`).
- On Linux: C/C++ build tools plus `pkg-config`, `cmake`, `clang`, OpenSSL development headers, and D-Bus development headers (for example, `build-essential`, `pkg-config`, `cmake`, `clang`, `libssl-dev`, and `libdbus-1-dev` on apt-based systems).

Choose one install target (run without `sudo`; `install.sh` invokes `sudo` automatically only when the destination directory is not writable):

- Build and install for the current user (`~/.local/bin`, default):

```bash
./scripts/install.sh --user
```

- Build and install system-wide (`/usr/local/bin`):

```bash
./scripts/install.sh --system
```

- Build and install into a custom prefix (`<prefix-dir>/bin`; replace `<prefix-dir>` with your target directory):

```bash
./scripts/install.sh --prefix <prefix-dir>
```

- Uninstall `neb` from the user prefix (pass `--system` or `--prefix <prefix-dir>` to uninstall from another prefix):

```bash
./scripts/install.sh --uninstall
```

### Build from Source (Linux, macOS, Windows)

**Starting point:** Open a terminal at the root of a cloned Nebulous repository with Rust stable installed (and the Linux native build prerequisites listed above when building on Linux). Prebuilt archives are published for Linux `x86_64`; on macOS and Windows, build from source.

Build the workspace in release mode:

```bash
cargo build --workspace --release
```

The compiled binary is written to `target/release/neb` (`target\release\neb.exe` on Windows). You can run it directly from `target/release`, add `target/release` to `$PATH`, or on Unix install the already-built binary to `~/.local/bin` without rebuilding:

```bash
./scripts/install.sh --skip-build
```

### `$PATH` Configuration

If `neb` was installed with `--user` to `~/.local/bin` and that directory is not on your `$PATH`, export it for the current shell session:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

If you built from source and prefer to run `neb` directly from `target/release`, replace `<repo-path>` with the absolute path to your Nebulous checkout:

```bash
export PATH="<repo-path>/target/release:$PATH"
```

To persist the setting across sessions, append the chosen `export PATH=...` line to `~/.bashrc` or `~/.zshrc` and reload your shell.

### Post-Install Validation

Run both checks in a new or reloaded terminal to confirm `neb` is resolved on `$PATH` and executes cleanly.

1. Verify the installed version:

```bash
neb --version
```

2. Verify the top-level CLI help output:

```bash
neb --help
```

---

## Usage

**Starting point:** Open a terminal inside a Git repository or project directory with `neb` on `$PATH`. `neb` discovers `.tracker/` in the current directory or its ancestors (pass `--root <repo-path>` to target a specific directory). When launched outside a tracked workspace, the TUI opens the active project registered in `projects.toml` (`neb project list` / `neb project switch`).

### 1. Initialize & Capture Items

1. Scaffold `pre_production`, `production`, and `post_production`, ingest project components, and register the workspace (creates `.tracker/`):

```bash
neb init
```

2. Capture a bug (target scope is inferred from CWD or dirty Git files when `--scope` is omitted):

```bash
neb bug "Fix empty array deserialization" --severity high
```

3. Capture a feature:

```bash
neb feat "Add bounded agent prompt export" --severity medium
```

4. Capture a task:

```bash
neb task "Extract roadmap parser into planning module"
```

5. Preview importing roadmap steps from a stepped plan file without modifying `.tracker/`:

```bash
neb plan import STEPPED_IMPLEMENTATION_PLAN.md
```

6. Apply the roadmap import after reviewing the preview:

```bash
neb plan import STEPPED_IMPLEMENTATION_PLAN.md --write
```

7. Validate the ranked "What's Next" work queue:

```bash
neb next
```

### 2. Zero-ID Workflow & Stage Transitions

1. Preview which item `neb start` will select without modifying state:

```bash
neb start --dry-run
```

2. Start the top recommended item (marks it `in_progress`, starts the effort timer, and copies its bounded agent prompt):

```bash
neb start
```

3. Inspect the active item:

```bash
neb show
```

4. Export the active item's bounded agent prompt to stdout:

```bash
neb context
```

5. Move the active item to the `production` stage:

```bash
neb move prod
```

6. Switch the workspace's active stage to `production`:

```bash
neb stage prod
```

7. Or switch the active stage and mark the superseded active stage `completed` in one step:

```bash
neb stage prod --complete-previous
```

8. Close the active item and create a policy-validated Git commit (`[<ID>](<scope>) <summary>`):

```bash
neb done -m "Handle empty array deserialization in TOML parser" -c
```

### 3. Interactive Terminal UI

**Starting point:** Open an interactive terminal (`>= 64x20`) inside a tracked workspace (or anywhere to open the active project from `projects.toml`).

Launch the TUI with the default bare command:

```bash
neb
```

Or invoke the TUI subcommand explicitly:

```bash
neb tui
```

Key bindings:
- `1`–`9`: Switch the viewed stage (`1` Pre-Production, `2` Production, `3` Post-Production, or custom stages; use `neb stage` to change the active stage)
- `Tab` / `Shift+Tab`, `h` / `l`, or `←` / `→`: Cycle pane focus (`Scopes` / `Items` / `Details`) or modal fields
- `j` / `k` or `↑` / `↓`: Move selection; `PgUp` / `PgDn` or `J` / `K`: Scroll details
- `b` / `f` / `t`: Create a new Bug / Feature / Task
- `s`: Start work on the selected/recommended item
- `d`: Close the selected/active item
- `m`: Move the selected item to another stage
- `c`: Copy bounded agent context | `i`: Ingest & promote components | `n`: Jump to `"What's Next"` | `r`: Reload `.tracker/` | `/`: Filter items | `q` / `Esc` / `Ctrl+C`: Quit / Cancel

### 4. MCP Server (`neb mcp`)

**Starting point:** Ensure `neb` is installed on `$PATH`, then register `neb mcp` as a JSON-RPC 2.0 `stdio` server in your MCP client (tested with **Orrery**, **Claude Code**, and **Antigravity** `agy`). Replace `<repo-path>` with the absolute path to your tracked repository:

```json
{
  "mcpServers": {
    "nebulous": {
      "command": "neb",
      "args": ["mcp", "--root", "<repo-path>"]
    }
  }
}
```

`--root` is optional when the client launches `neb mcp` from inside the repository; when provided, it is strictly preserved without falling back to the global active project.

Verify the MCP server responds to a JSON-RPC 2.0 `initialize` handshake (replace `<repo-path>` with your tracked repository path; expected output is a JSON-RPC `result` containing `protocolVersion` and server capabilities):

```bash
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"smoke-test","version":"0.1.0"}}}\n' | neb mcp --root <repo-path>
```

---

## License

Released under the [MIT License](LICENSE).
