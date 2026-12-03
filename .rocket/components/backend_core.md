# backend_core (`crates/backend_core`)

## Scope
Core library powering Nebulous's 4-tier `.tracker/` persistence, workflow engine, cryptography, Git synchronization, and MCP server:
- **Storage & Models (`models/`, `storage/`):** Atomic file writes, advisory `.tracker/.lock`, path containment, and 4-tier TOML/Markdown index reconciliation.
- **Workflow & Planning (`workflow/`, `planning/`):** 3-stage lifecycle (`pre_production`, `production`, `post_production`), cross-stage scope mirroring, predictive `"What's Next"` scoring, effort timers, and `STEPPED_IMPLEMENTATION_PLAN.md` table import.
- **Ingestion, Crypto, Git & MCP (`ingestion/`, `crypto/`, `git_sync/`, `mcp/`, `agent_context/`, `watcher/`):** `.gitignore`-aware `nebulous.component.toml` ingestion and release pinning, AES-256-GCM encrypted vault + Ed25519 SSH keypairs, policy-enforced `[<ITEM_ID>](<scope>)` commits, and 24-tool JSON-RPC 2.0 `stdio` MCP server.

## Connections
- **Used by:** `nebulous_cli` (`neb` binary)
- **Documented by:** `docs`
