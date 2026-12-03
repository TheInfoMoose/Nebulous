# nebulous_cli (`crates/nebulous_cli`)

## Scope
User-facing CLI binary (`neb`) and terminal dashboard built atop `backend_core`:
- **CLI (`args.rs`, `commands/mod.rs`):** Subcommands for `init`, `bug`/`feat`/`task`, `list`, `show`, `status`, `close`/`done`, `reopen`, `start`, `next`, `move`, `stage`, `timer`, `log`, `context`, `metrics`, `plan import`, `scope`, `phase`, `component`, `ingest`, `git`, `sync`, and `mcp`.
- **Retro Amber-on-Black TUI (`tui/`):** 3-pane responsive layout (`>= 110` cols 3-pane, `64..109` cols 2-pane + drawer, `< 64x20` lock guard), centered ASCII Nebula banner, and modal workflows.

## Connections
- **Depends on:** `backend_core`
- **Invoked by:** `scripts` (`install.sh`, `release-check.sh`)
- **Documented by:** `docs`
