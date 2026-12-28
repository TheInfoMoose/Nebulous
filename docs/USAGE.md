# Nebulous Usage Guide (`neb` CLI, Terminal UI & `neb mcp` Server)

Nebulous provides three synchronized terminal and agent interfaces operating on the same `.tracker/` directory and global project registry:
- **`neb` CLI**: Command-line interface with predictive scope/item inference, 3-stage lifecycle management, and `--json` output mode.
- **`neb` / `neb tui` (`neb ui`)**: Interactive terminal dashboard (`ratatui` + `crossterm`) with an aspect-locked ASCII Nebula + `NEBULOUS` header, responsive scaling locks, and live `.tracker/` reload.
- **`neb mcp`**: Built-in JSON-RPC 2.0 `stdio` Model Context Protocol server exposing 27 tools for Claude Code, Antigravity (`agy`), Orrery, and automated CI/CD pipelines.

---

## Part 1: Companion CLI (`neb`)

**Starting point:** Open a terminal at the root of your repository (or pass `--root <repo-path>` from any directory; replace `<repo-path>` with the absolute or relative path to your workspace or `.tracker/` directory).

**Prerequisites:**
- `neb` installed and available on `$PATH`. If you installed with `--user` (`~/.local/bin`), add `~/.local/bin` to `$PATH` in your shell profile (`~/.bashrc` or `~/.zshrc`; if built from source without installing, invoke `target/release/neb` or add `target/release` to `$PATH`):

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Verify that `neb` is reachable on `$PATH` (expected output: `neb <version>`):

```bash
neb --version
```

### Global Flags

Every `neb` command accepts these global options:
- `--root <repo-path>`: Path to the workspace root or `.tracker/` directory (replace `<repo-path>` with your target path). If omitted, `neb` walks up ancestor directories from the current working directory to discover `.tracker/project.toml`.
- `--json`: Emit machine-readable JSON output instead of human-formatted tables or text.

---

### 1. One-Command Bootstrap & 3-Stage Lifecycle (`neb init`, `neb stage`, `neb move`)

**Starting point:** Run these commands from the root of the repository you want to track (or pass `--root <repo-path>`).

By default, `neb init` scaffolds all 3 canonical stages (`pre_production`, `production`, `post_production`), scans and promotes discovered workspace components into domain scopes across all 3 stages, and registers the project in `projects.toml`:

```bash
neb init
```

To customize the project name, initial phase ID/title, or skip component ingestion or global registry registration (`--name`, `--phase-id`, `--phase-title`, `--no-ingest`, `--no-register`):

```bash
neb init --name "Orbit" --phase-id pre_production --phase-title "Pre-Production" --no-ingest --no-register
```

After initialization, verify the registered stages and completion counts:

```bash
neb stage
```

Switch the active stage using canonical aliases (`pre` | `prod` | `post` | `1` | `2` | `3`) or an explicit phase ID:

```bash
neb stage prod
```

To switch the active stage and mark the superseded active stage `completed` in its `phase.toml` (also supported on `neb phase use <phase-id> --complete-previous`):

```bash
neb stage prod --complete-previous
```

Move the currently active item (active timer or single `in_progress` item) to another stage:

```bash
neb move prod
```

Or move an explicit item ID to a target stage (you can also pass `-t` / `--to <stage>`):

```bash
neb move FEAT-0001 post
```

---

### 2. Predictive Capture & Zero-ID Daily Flow (`neb bug`, `neb feat`, `neb task`, `neb next`, `neb start`, `neb done`)

**Starting point:** Run from inside an initialized repository (where `.tracker/project.toml` exists).

When `-s` / `--scope` is omitted, `neb bug`, `neb feat`, and `neb task` infer the target domain scope from:
1. Your current working directory (`cwd` inside a scope's `target` directory),
2. Modified/dirty files in Git (`git status`),
3. The currently running `.timer.toml` session, or
4. A single non-`inbox` scope in the active stage (falling back to `inbox`).

When to use each item type (all accept `-s`/`--scope`, `-p`/`--phase`, `--severity <low|medium|high|critical>`, and `-d`/`--desc`):
- **Bug (`neb bug`)**: something broken.
- **Feature (`neb feat`, alias `neb feature`)**: new capability for the user.
- **Task (`neb task`, alias `neb chore`)**: any other planned change.

Capture a bug:

```bash
neb bug "TOML parser panics on unquoted local datetime" --severity high
```

Capture a feature:

```bash
neb feat "Add horizontal scroll window for compact modal fields" --severity medium
```

Capture a task:

```bash
neb task "Extract roadmap parser into planning module"
```

After capturing items, validate the ranked `"What's Next"` queue, inferred scope, active timer, and stage advancement hints:

```bash
neb next
```

Preview which item `neb start` would pick without changing status or starting a timer (`--dry-run`):

```bash
neb start --dry-run
```

Start working on the top recommended item (stops any prior timer, marks `in_progress`, starts a new timer, and copies bounded agent context to the clipboard by default):

```bash
neb start
```

Or start an explicit item ID with a timer note and clipboard copying disabled (`--copy=<true|false>` requires `=` and defaults to `true`):

```bash
neb start BUG-0001 --note "Reproducing parser failure" --copy=false
```

Inspect full item metadata, fix history, and `desc.md` for the active item (or pass an explicit `<ID>`):

```bash
neb show
```

Export the Bounded Agent Prompt for the active item:

```bash
neb context
```

Or export compact `@file` references and copy them to the clipboard:

```bash
neb context --refs-only --copy
```

Close the active item (or an explicit `<ID>`), stop its timer, record the fix summary in `previous_fixes`, and create a documented Git commit (`neb done` is an alias for `neb close`):
- `-m` / `--summary` (alias `--message`): fix summary recorded in `previous_fixes` and used in the commit message.
- `-c` / `--commit-changes`: create a documented Git commit (`[<ID>](<scope>) <summary>`), committing `.tracker/` only unless workspace files are listed with `--path`.
- `--path` (alias `--paths`, requires `-c` / `--commit-changes`): comma-separated or repeated project-relative workspace files/directories to include in the commit.
- `--commit <SHA>`: explicit commit short SHA override (defaults to Git `HEAD` or `"uncommitted"`).
- `--merged`: mark the item as `merged` instead of `closed`.

```bash
neb done -m "Added custom serde deserializer for unquoted TOML datetimes" --commit-changes --path crates/backend_core/src/models/item.rs
```

To close an item as `merged` with an explicit commit SHA without creating a new commit:

```bash
neb close BUG-0001 --summary "Merged upstream parser fix" --commit 1a2b3c4 --merged
```

Timer sessions are stored in `.tracker/.timer.toml`: `metrics.max_session_minutes` in `project.toml` (default `480`, `0` = off) caps one session, and a corrupt `.timer.toml` is moved to `.timer.toml.bak`.

---

### 3. Global Multi-Project Registry (`neb project`)

**Starting point:** Run from any directory on your machine.

Nebulous tracks registered workspaces in `<config_dir>/nebulous/projects.toml` (`~/.config/nebulous/projects.toml` on Linux, `~/Library/Application Support/nebulous/projects.toml` on macOS, `%APPDATA%\nebulous\projects.toml` on Windows; overridable via `NEBULOUS_CONFIG_DIR`).

List all registered projects and check which project is active (`*`):

```bash
neb project list
```

Register a project directory (replace `<repo-path>` with the path to your workspace; initializes `.tracker/` if needed and sets it active unless `--no-use` is passed). Accepts `--name`, `--tag` / `--tags`, and `--no-use`:

```bash
neb project add <repo-path> --name "Orbit" --tags core,rolling,cli
```

Register a project without switching the active project:

```bash
neb project add <repo-path> --name "Orbit" --no-use
```

Switch the active project by ID, name, or path:

```bash
neb project switch "Orbit"
```

Remove a project from the global registry (does not delete its `.tracker/` directory):

```bash
neb project remove "Orbit"
```

---

### 4. Two-Stage Directory Ingestion & Component Pinning (`neb ingest` & `neb component`)

**Starting point:** Run from the root of an initialized repository (or pass `--root <repo-path>`).

#### Stage 1: Scan & Ingest Project Directory (`neb ingest`)

`neb ingest` walks the working directory (or a declared `<subdir>`) respecting `.gitignore` (skipping `target/`, `node_modules/`, `.git/`, `.tracker/`, `dist/`, `build/`, `__pycache__/`, `.venv/`), detects ecosystem manifests (`Cargo.toml`, `package.json`, `pyproject.toml`, `CMakeLists.txt`, `Makefile`, `Dockerfile`, `nebulous.component.toml`), and records relative file lists (`files = [...]`) into `.tracker/project.toml` `[components]`.

Scan the current working directory and register discovered components:

```bash
neb ingest
```

Scan a specific subdirectory (replace `<subdir>` with a workspace-relative directory such as `crates`), write `nebulous.component.toml` manifests, and promote all discovered components to scopes (add `--phase <phase-id>` to target a specific stage):

```bash
neb ingest --path <subdir> --write-manifests --promote-all
```

#### Stage 2: Manage `nebulous.component.toml` & Rolling-Release Pins (`neb component`)

List all ingested components in the current project to verify ingestion results:

```bash
neb component list
```

Inspect a component's files, dependencies, and `pinned_release` snapshot:

```bash
neb component show packaging
```

Initialize or update a `nebulous.component.toml` manifest in a directory (`--id`, `-n`/`--name`, `--type`, `--stack`, `--tag`/`--tags`, `--flag`/`--flags`, `-d`/`--desc`):

```bash
neb component init packaging --id app_bundle --name "App Release Bundle" --type build_scripts --stack rust,shell,packaging --tags release,packaging --flags "--profile=release,--target=x86_64" --desc "Release packaging scripts and bundle layout"
```

Pin a known-good Git commit (`--commit`, defaults to `HEAD`), build script (`--script`), build flags (`--flags`), and dependency versions (`--dep`):

```bash
neb component pin app_bundle --commit 1a2b3c4 --script scripts/build.sh --flags "--profile=release,--target=x86_64" --dep openssl=3.3.2,serde=1.0.215
```

Roll back to the `last_known_good` pin when an upstream dependency update breaks the build (`--item`, `--reason`; add `--no-restore` to inspect the pinned configuration without overwriting `nebulous.component.toml`):

```bash
neb component rollback app_bundle --item BUG-0001 --reason "Upstream dependency upgrade broke release packaging integration check"
```

Preview the pinned rollback configuration without modifying `nebulous.component.toml`:

```bash
neb component rollback app_bundle --no-restore
```

Promote an ingested component into a Tier 3 domain scope (`--phase`, `--scope`, `--files`):

```bash
neb component promote app_bundle --phase production --scope app_bundle --files scripts/build.sh,packaging/manifest.toml
```

---

### 5. Git Operations & Enforced Commit Documentation Policy (`neb git` & `neb sync`)

**Starting point:** Run from an initialized Git repository with `.tracker/` present.

Nebulous enforces `[git.commit_policy]` on workspace commits, formatting commit messages as `[<ITEM_ID>](<scope>) <summary>` and automatically appending the commit SHA, date, changed files, and summary to the item's `item.toml` (`history.previous_fixes`) and `desc.md` (`## Fix Log & Agent Notes`).

Inspect branch, remote URL, ahead/behind counts, and dirty `.tracker/` or workspace files:

```bash
neb git status
```

Fetch from the configured remote (uses SecureStorage PAT / SSH Ed25519 key / SSH agent; pass `--pat-stdin` or set `NEB_GIT_PAT` for HTTPS PAT auth):

```bash
neb git fetch
```

Pull and reconcile `.tracker/` indexes (also accepts `--pat-stdin`):

```bash
neb git pull
```

Push the configured branch to the remote (also accepts `--pat-stdin`):

```bash
neb git push
```

Create a policy-validated, self-documenting commit linked to `BUG-0001` (`-i`/`--item`, `-m`/`--summary`, `-s`/`--scope`, `-b`/`--body`, `--path`; use `--tracker-only` instead of `--path` to stage `.tracker/` metadata only):

```bash
neb git commit -i BUG-0001 -m "Fix unquoted TOML datetime deserialization" --scope backend_core --body "Adds fallback parser for unquoted dates" --path crates/backend_core/src/models/item.rs
```

Create a `.tracker/`-only documented commit:

```bash
neb git commit -i BUG-0001 -m "Record investigation notes" --tracker-only
```

Run a full one-command sync (stage/commit + pull + reconcile + push; accepts `-i`/`--item`, `-m`/`--message`, `--path`, `--pat-stdin`, `--commit-only`):

```bash
neb sync -i BUG-0001 -m "Fix unquoted TOML datetime deserialization" --path crates/backend_core/src/models/item.rs
```

Stage and commit `.tracker/` metadata locally without pulling or pushing (`--commit-only`):

```bash
neb sync -m "Sync tracker metadata" --commit-only
```

For HTTPS remotes that require a Personal Access Token without storing it in the vault, pipe the token over stdin (`--pat-stdin` is supported on `neb sync`, `neb git fetch`, `neb git pull`, `neb git push`, and `neb git sync`):

```bash
printf '%s\n' "$NEB_GIT_PAT" | neb sync -m "Sync tracker metadata" --pat-stdin
```

---

### 6. Plan Import (`neb plan import`)

**Starting point:** Run from the repository root containing your stepped Markdown plan file.

`neb plan import <plan-file>` reads the `## Step Execution Roadmap` section of a stepped Markdown plan file and synchronizes its steps as `task` items:
- **Roadmap tables**: reads `### Up Next` (columns `# | Step | Command | Scope | Target Files | Waits on`) followed by `### Completed` (columns `Step ID | Status | Command | Scope | Target Files`). Rows whose `Step` cell starts with `[USER]` are skipped; an `Up Next` row whose `Waits on` cell starts with `COMPLETED` counts as completed.
- **Dry run by default**: running `neb plan import <plan-file>` without `--write` previews all planned actions without modifying `.tracker/`. Pass `--write` to apply changes, and `-p` / `--phase <phase-id>` to choose the stage where newly created tasks land (defaults to `active_phase`).
- **Output format**: prints all `CREATE <ID|(new)> ← <STEP>` lines first, then all `RETITLE <ID> ← <STEP>` lines, then all `CLOSE <ID> ← <STEP>` lines (each group in roadmap order), followed by `UNCHANGED <n>` and (when not writing) `dry run: nothing written; re-run with --write`. Pass `--json` to emit the structured `ImportReport`.
- **Idempotency & field ownership (`source_ref`)**: each imported task stores the plan step ID in `item.source_ref` (for example `source_ref = "STEP 2A"`), so re-running `neb plan import` matches existing items and reports `UNCHANGED` when nothing changed. The plan sets `title` (from `Scope`), `type` (`task`), and `scope` at creation, updates `title` on re-import if the plan's `Scope` cell changed (closed and merged items are never retitled), and closes an open item when its row is `COMPLETED`. A `COMPLETED` row with no matching item creates nothing. Import never reopens a closed item and never changes stage, scope, severity, effort, or `desc.md`.
- **Scope selection**: for new tasks, the target scope is the scope in the import stage matching the most `Target Files` entries (by longest `target` path prefix or exact `tracked_files` match); a tie or zero matches falls back to `default_scope` (`inbox`).

Preview planned changes without writing to `.tracker/`:

```bash
neb plan import STEPPED_IMPLEMENTATION_PLAN.md
```

Once the preview matches expectations, apply the import into the target stage:

```bash
neb plan import STEPPED_IMPLEMENTATION_PLAN.md --phase prod --write
```

---

### 7. Item IDs

By default, Nebulous allocates sequential item IDs (`BUG-0001`, `FEAT-0001`, `TASK-0001`) using monotonic per-type counters in `.tracker/project.toml`.

To opt into collision-resistant random hash IDs across branches, set `id_scheme = "hash"` under `[project]` in `.tracker/project.toml` (when the key is absent, `"sequential"` is used):

```toml
[project]
id_scheme = "hash"
```

- **Format**: `<PREFIX>-<6 uppercase hex digits>` (for example `BUG-7F3A2C`, `FEAT-4B19E0`, `TASK-9C04D2`), always containing at least one hex letter (`A`–`F`) so hash IDs are unambiguous from sequential IDs.
- **Immutability**: switching `id_scheme` affects newly allocated items only; existing item IDs never change.
- **Duplicate-ID warnings**: `neb sync-index` (as well as `neb sync` and `neb git pull`) warns if the same item ID exists in more than one item directory across stages or scopes.

---

### 8. Listing, Status, Timers, Metrics, Phases, Scopes & Index Maintenance

**Starting point:** Run from an initialized repository (or pass `--root <repo-path>`).

List all tracked items:

```bash
neb list
```

Filter tracked items by scope, phase, status, and type (`--stagnant` and `--recurring` flags are also available):

```bash
neb list --scope backend_core --phase production --status open --type bug
```

List stagnant features:

```bash
neb list --type feat --stagnant
```

List recurring tasks:

```bash
neb list --type task --recurring
```

Update an item's status (`open` | `in_progress` | `pending` | `closed` | `merged`):

```bash
neb status BUG-0001 pending
```

Reopen a closed or merged item (increments `recurrence_count` and `iteration_count`):

```bash
neb reopen BUG-0001 --reason "Regression observed after dependency bump"
```

Start a session timer (`.tracker/.timer.toml`):

```bash
neb timer start BUG-0001 --note "Investigating parser edge case"
```

Check the running session timer:

```bash
neb timer status
```

Stop the active session timer and log elapsed minutes onto the item:

```bash
neb timer stop
```

Manually log effort minutes onto an item (positional minutes or `-m` / `--minutes`):

```bash
neb log BUG-0001 --minutes 45
```

Print project time valuation, stagnant items, and recurring bug hotspots:

```bash
neb metrics
```

List registered project phases:

```bash
neb phase list
```

Create a new project phase and set it active:

```bash
neb phase add 04_hardening --title "Hardening" --use
```

Switch the active phase (pass `--complete-previous` to mark the superseded active phase `completed`):

```bash
neb phase use production --complete-previous
```

List domain scopes in a phase:

```bash
neb scope list --phase production
```

Create a new domain scope in a phase:

```bash
neb scope add docs --target docs --phase production --stack markdown --desc "Project documentation"
```

Validate and reconcile `.tracker/` indexes (`project.toml`, `phase.toml`, `scope.toml`) from authoritative `item.toml` files:

```bash
neb sync-index
```

---

## Part 2: Interactive Terminal UI (`neb` / `neb tui`)

**Starting point:** Open an interactive TTY terminal sized to at least `64×20` (`>= 64x20`) cells at your repository root (or pass `--root <repo-path>`) with `neb` on `$PATH`.

Launch the interactive dashboard with bare `neb`:

```bash
neb
```

Or invoke the TUI subcommand explicitly (`neb ui` is also accepted as an alias):

```bash
neb tui
```

### Layout Architecture & Scaling Locks

1. **Responsive Workspace Breakpoint Locks**:
   - **Wide Mode (`>= 110` cols)**: 3-pane horizontal layout (Left Scopes Menu `26` cols, Center Stage Items Table `Min(44)` cols with locked `ID`/`Sev`/`Status`/`Title` columns, Right Inspector & Agent Context `Min(38)` cols).
   - **Medium Mode (`64..109` cols)**: 2-pane top row (Left Scopes Menu `22` cols + Center Items Table `Min(40)` cols) paired with a scrollable bottom Inspector Drawer (`Min(7)` rows).
   - **Minimum Terminal Lock Guard (`< 64×20`)**: Displays a centered scaling lock screen with the compact Nebula logo, current vs. required dimensions (`Current: WxH | Minimum Locked: 64x20`), and active focus without clipping or panicking.
2. **Centered ASCII Nebula + `NEBULOUS` Header**:
   - **Full Banner (`5×76`, when terminal is `>= 78×26`)**: Multi-line block-letter `N E B U L O U S` glyphs framed by symmetric cosmic dust (`* . · ░▒▓ ( ✦`, `✦ ) ▓▒░ · . *`).
   - **Compact Banner (`3×60`, when terminal is `< 78` cols or `< 26` rows)**: Compact 3-line swirl framing `╔═╗ N E B U L O U S ╔═╗`.
   - Rendered with horizontal centering (`Alignment::Center`) and wrapping strictly disabled so the ASCII artwork never clips or deforms.
3. **Modal Field Accessibility & `[REQUIRED FIELD LOCK]`**:
   - `New Bug` (`b`), `New Feature` (`f`), and `New Task` (`t`) modals pre-fill `Scope` (via `infer_scope_from_context`), `Stage` (active stage), and `Severity` (`medium`), giving every required field (`[1] Title *REQUIRED*`, `[2] Scope *REQUIRED*`, `[3] Stage *REQUIRED*`, `[4] Severity *REQUIRED*`, `[5] Description`) a locked row height and horizontal cursor-window scrolling, with multiline `Description` input (`Shift+Enter` / `Alt+Enter` / `Ctrl+J`).
   - Pressing `Enter` when a required field (`Title` or `Summary`) is empty triggers an inline `[REQUIRED FIELD LOCK]` indicator and keeps focus locked on the missing field.
   - Stage switching and the `Stage Move` modal (`m`) support dynamic stage keys (`1`–`9`) mapped to the registered phases in `.tracker/project.toml`.
4. **Terminal Styling**:
   - Uses a CRT phosphor amber-on-black terminal theme (`#000000` background painted across every cell so host terminal themes do not bleed through, with amber, gold, and high-contrast alert orange foreground accents).

### Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `1`–`9` | Change the viewed stage dynamically across registered phases (`1` = `Pre-Production`, `2` = `Production`, `3` = `Post-Production` by default); does not change `active_phase` (`neb stage` changes the active stage) |
| `Tab` / `Shift+Tab`, `h` / `l`, or `←` / `→` | Cycle focus across panes (`Scopes` <-> `Items` <-> `Details`) or modal fields |
| `j` / `k` or `↑` / `↓` | Move selection up/down in active list/table, or scroll Details inspector |
| `PgUp` / `PgDn` or `J` / `K` | Scroll the Inspector / `desc.md` / Fix History pane |
| `b` / `f` | Open predictive `New Bug` / `New Feature` modal |
| `t` | Open predictive `New Task` modal |
| `s` | Start work on selected/recommended item (marks `in_progress`, starts timer, copies prompt) |
| `d` | Open `Done / Close` modal pre-filled with `"Resolved <ID>: <title>"` and Git `HEAD` SHA |
| `m` | Open 1-key Stage Move modal (`1`–`9` mapped to registered stages) |
| `c` | Copy Bounded Agent Prompt for selected/active item to clipboard |
| `i` | Ingest workspace directory and promote discovered components to scopes across all stages |
| `n` | Jump directly to the top-ranked `"What's Next"` item |
| `r` | Reload `.tracker/` index and items |
| `/` | Filter stage items by ID, title, or scope (`Enter`/`Esc` to exit filter input) |
| `q` | Quit the TUI (inside a modal it types text) |
| `Esc` | Close the active modal, exit filter input, or quit the TUI |
| `Ctrl+C` | Quit the TUI immediately from any view or modal |

The item list refreshes automatically when `.tracker/` changes on disk.

---

## Part 3: Model Context Protocol Server (`neb mcp`)

**Starting point:** Ensure `neb` is installed on `$PATH` and run from a repository containing `.tracker/` (or pass `--root <repo-path>`).

`neb mcp` runs a standard JSON-RPC 2.0 MCP server over `stdin`/`stdout` (supporting both newline-delimited JSON-RPC and `Content-Length` headers).

### Validate `neb mcp` Handshake

Run a one-line JSON-RPC `initialize` request against `neb mcp` from a tracked repository (expected output: a JSON-RPC response containing `"protocolVersion":"2025-11-25"` and server capabilities):

```bash
printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"verify","version":"0.1.0"}}}\n' | neb mcp
```

### Configuration Snippets

`--root <repo-path>` is optional. Without it, `neb mcp` serves the `.tracker/` found by walking up from its working directory, and only then falls back to the active project in `projects.toml`. Clients that start the server in the project root (such as Orrery) can omit `--root`. In the snippets below, replace `<repo-path>` with the absolute path to your repository.

Tested clients: Orrery, Claude Code, and Antigravity (`agy`). The Cursor and Codex snippets follow each client's documented format and have not been run against `neb mcp`.

#### Cursor (`.cursor/mcp.json`, untested) & Claude Code (`.mcp.json`)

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

#### OpenAI Codex CLI (`~/.codex/config.toml`, untested)

```toml
[mcp_servers.nebulous]
command = "neb"
args = ["mcp", "--root", "<repo-path>"]
```

#### Claude Code CLI (`claude mcp add`)

Claude Code starts the server in the directory where you run `claude`, so `--root` is not needed. Choose one scope:

Register `nebulous` for every project on this machine (`--scope user`):

```bash
claude mcp add --scope user nebulous -- neb mcp
```

Or register `nebulous` for this repository only, shared through a committed `.mcp.json` (`--scope project`):

```bash
claude mcp add --scope project nebulous -- neb mcp
```

#### Antigravity CLI (`agy mcp add`)

`agy` keeps one global list of MCP servers. Choose one registration mode:

Discover `.tracker/` from the working directory (falling back to the active project in `projects.toml` via `neb project switch`):

```bash
agy mcp add nebulous neb mcp
```

Or pin one repository explicitly (replace `<repo-path>` with the absolute path to your repository):

```bash
agy mcp add nebulous -- neb mcp --root <repo-path>
```

Headless runs (`agy -p`) cannot prompt for permission, so `agy` denies MCP calls unless `permissions.allow` names each tool as `mcp(nebulous/<tool-name>)` (replace `<tool-name>` with the exact MCP tool name; `mcp(nebulous)` alone does not match). For a single headless session:

```bash
agy -p 'call nebulous list_items' --settings '{"permissions":{"allow":["mcp(nebulous/list_items)"]}}'
```

The same `permissions.allow` list works in `agy`'s settings file.

#### MCP Bundle (`.mcpb`)

Each GitHub Release attaches `nebulous-mcp-<tag>-linux-x86_64.mcpb` (Linux `x86_64` only; replace `<tag>` with the release tag such as `v0.2.1`), which is also listed in the MCP Registry as `io.github.TheInfoMoose/nebulous`. When installed in an `.mcpb`-compatible client, it prompts for **Project folder** (`<project-folder>`) and runs `server/neb mcp --root <project-folder>` (where `<project-folder>` is the path you select during setup). The bundled `neb` binary links dynamically against the host's system runtime libraries (`glibc`, OpenSSL 3 `libssl.so.3`, and `zlib`).

#### Protocol Versions

`initialize` answers with the client's `protocolVersion` when it is `2025-11-25`, `2025-06-18`, `2025-03-26`, or `2024-11-05`, and with `2025-11-25` otherwise. The `2026-07-28` `server/discover` request returns `-32601 Method not found`; Claude Code then falls back to `initialize`.

---

### Complete 27-Tool MCP Reference

`neb mcp` exposes 27 tools grouped across 4 suites. Tools marked `dry_run: true` preview changes without writing to `.tracker/` or contacting Git remotes until called with `dry_run: false`.

#### Suite 1 — Task & Boundary Management (8 tools)

| Tool | Purpose | Default `dry_run` |
| :--- | :--- | :--- |
| `get_active_task` | Return the active task (running timer or highest-priority open/in-progress item) with scope boundary and Bounded Agent Prompt | n/a (read-only) |
| `list_items` | List tracked bugs, features, and tasks with optional `phase_id`, `scope_id`, `status`, `item_type`, `stagnant`, and `recurring` filters | n/a (read-only) |
| `get_item_context` | Export Bounded Agent Prompt, `@file` references (`refs_only`), fix history ledger, and scope boundary metadata for an item | n/a (read-only) |
| `list_crate_boundaries` | List domain scopes in a phase and ingested components with target paths, tracked files, tech stacks, and pinned release snapshots | n/a (read-only) |
| `create_item` | Create a new `bug`, `feature`, or `task` item in the specified or default phase and scope | writes immediately |
| `update_item_status` | Update an item's status (`open`, `in_progress`, `pending`, `closed`, `merged`) and reconcile parent indexes | writes immediately |
| `close_item_with_fix` | Close or merge an item and record a fix entry (`date`, `commit`, `summary`) in `history.previous_fixes` | writes immediately |
| `record_regression` | Reopen a closed/merged item (or record a regression), incrementing `recurrence_count` and `iteration_count` and appending notes to `desc.md` | writes immediately |

#### Suite 2 — Project, Lifecycle Stage, Ingestion & Plan Management (9 tools)

| Tool | Purpose | Default `dry_run` |
| :--- | :--- | :--- |
| `list_projects` | List all projects registered in the global `projects.toml` registry and identify the active project | n/a (read-only) |
| `switch_project` | Switch the active project for this MCP session by ID, name, or path (optionally `persist: true` to update `projects.toml`) | `dry_run: true` |
| `list_stages` | List all lifecycle stages (phases) in the active project with active flag, status, dates, scope count, and item totals | n/a (read-only) |
| `set_active_stage` | Switch the active lifecycle stage (phase), optionally marking the superseded stage `completed` (`complete_previous: true`) | `dry_run: true` |
| `move_item_stage` | Move a tracked item to a target lifecycle stage, mirroring its scope if needed | `dry_run: true` |
| `ingest_project_directory` | Scan the workspace respecting `.gitignore`, discover manifests/directories, and index component files into `.tracker/project.toml` | `dry_run: true` |
| `upsert_component_manifest` | Create or update a `nebulous.component.toml` manifest and synchronize it into `.tracker/project.toml` `[components]` | writes immediately |
| `promote_component_to_scope` | Promote an ingested component (and optional `selected_files` subset) into a Tier 3 domain scope (`scope.toml`) | writes immediately |
| `plan_import` | Import roadmap tables from a stepped plan file as task items matched by `source_ref` | `dry_run: true` |

#### Suite 3 — Release Engineering (4 tools)

| Tool | Purpose | Default `dry_run` |
| :--- | :--- | :--- |
| `record_rolling_update` | Log an upstream dependency version bump and build script path into `nebulous.component.toml` and link/create a tracking item | writes immediately |
| `record_verification_run` | Record VM, container, or CI test-suite verification results onto a component's latest rolling update and pinned release | writes immediately |
| `pin_stable_release` | Snapshot Git commit SHA, dependency versions, build script path, and build flags as `last_known_good` | writes immediately |
| `rollback_to_pinned_release` | Return `last_known_good` pin configuration (optionally restoring `nebulous.component.toml`) and record a regression on the linked item | `dry_run: true` |

#### Suite 4 — Policy-Validated Git Operations (6 tools)

| Tool | Purpose | Default `dry_run` |
| :--- | :--- | :--- |
| `git_status` | Return Git branch, remote URL, ahead/behind counts, and dirty `.tracker/` or workspace files | n/a (read-only) |
| `git_fetch` | Fetch the configured remote branch without modifying the working tree and return updated ahead/behind counts | `dry_run: true` |
| `git_pull` | Pull the configured branch (fast-forward or merge with `.tracker/` index reconciliation) and report any `duplicate_ids` | `dry_run: true` |
| `git_push` | Push the configured branch to the remote repository using SecureStorage PAT or SSH credentials | `dry_run: true` |
| `git_commit_documented` | Commit `.tracker/` (default) or `.tracker/` plus explicit `paths`, enforcing `[git.commit_policy]` and recording the commit in `item.toml` and `desc.md` | `dry_run: true` |
| `git_sync` | Stage and commit dirty `.tracker/` state, then pull and push if a remote is configured (`commit_only` skips remote operations) | `dry_run: true` |

---

### Lifecycle Stage MCP Tools (`list_stages`, `set_active_stage`, `move_item_stage`)

Three MCP tools manage lifecycle stages and cross-stage item movement, supporting canonical stage aliases (`pre`, `prod`, `post`, `1`, `2`, `3`, `pre_production`, `production`, `post_production`) as well as custom phase IDs:

- **`list_stages`**: Lists all registered lifecycle stages (phases) in the active project along with the active stage, status, start/end dates, scope counts, and item totals. Takes no required arguments (accepts and ignores the reserved `orrery` context object).
- **`set_active_stage`**: Switches the active lifecycle stage for the active project.
  - `stage` (required string): target stage ID or canonical alias (`pre`, `prod`, `post`, `1`, `2`, `3`, `pre_production`, `production`, `post_production`, or custom phase ID).
  - `complete_previous` (optional boolean, default `false`): when `true`, marks the superseded active stage `completed` with today's `end_date` (reopening a previously completed target stage to `in_progress`).
  - `dry_run` (optional boolean, default `true`): previews the stage transition without modifying `.tracker/`; pass `dry_run: false` to apply.
- **`move_item_stage`**: Moves a tracked item from its current stage into a target stage, mirroring its scope if needed.
  - `item_id` (required string): tracked item ID to move (for example `TASK-0001`).
  - `target_stage` (required string): target stage ID or canonical alias (`pre`, `prod`, `post`, `1`, `2`, `3`, `pre_production`, `production`, `post_production`, or custom phase ID).
  - `dry_run` (optional boolean, default `true`): previews the move without modifying `.tracker/`; pass `dry_run: false` to apply.

### `plan_import` MCP Tool

The `plan_import` MCP tool imports roadmap steps from a stepped plan file using the same engine as `neb plan import`:
- **Arguments**:
  - `path` (required string): path to the plan Markdown file, relative to the project root (paths escaping the project root are rejected).
  - `phase` (optional string): target stage for newly created tasks (defaults to `active_phase`).
  - `dry_run` (optional boolean, default `true`): when `true`, previews changes without modifying `.tracker/`; set `dry_run: false` to write changes.
- **Strict validation & response**: unknown arguments are rejected (except the reserved `orrery` context object that Orrery adds to every call, which is accepted and ignored), and the tool returns the same JSON `ImportReport` (`created`, `retitled`, `closed`, `unchanged`) as `neb plan import --json`.

### Orrery Step Context (`update_item_status`, `close_item_with_fix`)

Orrery adds a reserved `orrery` object to every hook and gate call. When `item_id` is left out, both tools parse the step ID from `orrery.step_title` (`"3F: Title"` or `"STEP 3F: Title"`) and act on the one item whose `source_ref` is `STEP <ID>`, which is what `neb plan import` sets. No matching item, more than one, or a title without a step ID is an error. An explicit `item_id` always wins.
