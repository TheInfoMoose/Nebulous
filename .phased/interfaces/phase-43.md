# Phase 43 Authoritative Interface Reference

**Phase goal:** Harden transitive RUSTSEC enforcement in `deny.toml`, align `.github/workflows/release.yml` with non-prerelease `v0.2.1` SemVer hyphen prerelease detection and neutrality gating while verifying `ci.yml` / `security.yml` parity, and synchronize `.rocket/` metadata (`scripts.toml`, `scripts.md`, `backend_core.md`).
**Scope:** Workspace supply-chain configuration (`deny.toml`), GitHub Actions workflows (`.github/workflows/{ci,security,release}.yml`, owned by `.rocket/` component `scripts`), and Rocket Bench blueprints (`.rocket/components/{scripts.toml,scripts.md,backend_core.md}` spanning `scripts` and `backend_core`).

## §1 Supply-Chain Configuration (`deny.toml`)

Exact `[advisories]` keys required in `deny.toml`:
- `db-urls = ["https://github.com/rustsec/advisory-db"]`
- `unmaintained = "all"` (upgraded from `"workspace"` to fail on both direct and transitive unmaintained crates)
- `unsound = "all"` (added explicitly to fail on both direct and transitive unsound crates)
- `yanked = "deny"`
- `ignore = []` (no silent RUSTSEC suppressions; any surfaced advisory requires latest-stable parent upgrade or explicit operator halt/override per `dependency-policy.md`)

Preserved sections in `deny.toml`:
- `[graph]`: `all-features = false`, `no-default-features = false`
- `[bans]`: `multiple-versions = "warn"`, `wildcards = "deny"`, `allow-wildcard-paths = true`, `highlight = "all"`, zero `[[bans.skip]]` entries
- `[licenses]`: `confidence-threshold = 0.9`, exact 10 active SPDX entries (`MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-3-Clause`, `BSL-1.0`, `CC0-1.0`, `ISC`, `Unicode-3.0`, `Unlicense`, `Zlib`), zero `"BSD-2-Clause"` entry (resolving `TASK-0212` verification)
- `[sources]`: `unknown-registry = "deny"`, `unknown-git = "deny"`, `allow-registry = ["https://github.com/rust-lang/crates.io-index"]`

Verification command contract:
- `cargo deny --locked check -D license-not-encountered advisories bans licenses sources` must exit `0` with zero advisory errors/warnings and zero `license-not-encountered` warnings.

## §2 CI, Security & Release Workflow Contracts

### §2.1 `.github/workflows/release.yml` Mutations
1. **Neutrality step in `jobs.build-linux-x86_64.steps`:** Insert immediately after `Checkout repository` (and before `Release guard`):
   - `name: Neutrality check (no distro-specific names)`
   - `run: bash scripts/check-neutral.sh`
2. **Prerelease expression in `jobs.publish.steps` (`softprops/action-gh-release`):**
   - Replace `prerelease: ${{ startsWith(github.ref_name, 'v0.') }}`
   - With `prerelease: ${{ contains(github.ref_name, '-') }}`
   - Result: stable tags such as `v0.2.1` publish with `prerelease: false` (marked `Latest`), while SemVer prerelease tags containing `-` (e.g., `v0.2.1-rc.1`) publish with `prerelease: true`.
3. **Preserved `release.yml` contracts:**
   - Top-level `permissions: contents: read`; `publish` keeps `contents: write`; `publish-registry` keeps `contents: read` + `id-token: write` and `environment: mcp-registry`.
   - `build-linux-x86_64` retains `scripts/release-check.sh`, `cargo-deny-action`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`, `cargo build -p nebulous_cli --release --locked`, `.tar.gz`/`.sha256` packaging & `install.sh` smoke test, `@anthropic-ai/mcpb@2.1.2` packing, `server.json` rendering, and MCP `initialize` smoke test.
   - `scripts/release-check.sh` stays stable-SemVer-only (`^v[0-9]+\.[0-9]+\.[0-9]+$`) in Phase 43 (not widened for `-` prereleases unless explicitly requested later).

### §2.2 Cross-Workflow Rule Parity (`.github/workflows/{ci,security,release}.yml`)
All three workflow files must satisfy:
- Every `uses:` action reference is pinned to a full 40-character lowercase hex commit SHA (`@[0-9a-f]{40}`) with version comment.
- Top-level `permissions:` is restricted to `contents: read`.
- `EmbarkStudios/cargo-deny-action` runs `command: check advisories bans licenses sources` in all three workflows (inheriting §1 transitive enforcement from `deny.toml`).
- Both `ci.yml` and `release.yml` run `bash scripts/check-neutral.sh`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace`.

## §3 Rocket Bench Blueprint Contracts (`.rocket/`)

### §3.1 `.rocket/components/scripts.toml`
- Add `".github/workflows/security.yml",` to `files = [...]` alongside `".github/workflows/ci.yml",` and `".github/workflows/release.yml",`.
- Preserve all other fields verbatim (`id = "scripts"`, `name`, `kind`, `description`, `relative_path`, `tags`, `tech_stack`, `flags`, `[position] col = 0 / row = 2`, `[[features]]`, `[[external_tasks]]`).

### §3.2 `.rocket/components/scripts.md`
- Update the workflow bullet (line 9) from `.github/workflows/{ci.yml,release.yml}` to `.github/workflows/{ci.yml,security.yml,release.yml}` alongside `deny.toml`.
- Keep all other bullets and `## Connections` unchanged.

### §3.3 `.rocket/components/backend_core.md`
- Update the MCP server summary (line 7) from `24-tool JSON-RPC 2.0` to `27-tool JSON-RPC 2.0` (matching the 27 tools asserted in `crates/backend_core/tests/mcp_protocol.rs`).
- Keep all other bullets and `## Connections` unchanged.

### §3.4 Hierarchy & Audit Invariants
- Dual sub-component invariant (`rocket-bench` skill): any `parent_id` in `.rocket/components/<child>.toml` must have a matching `[[connections]]` entry with `kind = "contains"` in `.rocket/project.toml` (and vice versa). Nebulous currently uses 4 top-level components (`backend_core`, `nebulous_cli`, `scripts`, `docs`) with unique `[position]` coordinates `(0,0)`, `(2,0)`, `(0,2)`, `(2,2)` inside `[grid] cols = 8 / rows = 6` and zero `parent_id` / `contains` pairs — do not introduce partial hierarchy or overlapping coordinates.
- Verification contract: `rktb --path . audit --strict` must exit `0` with zero `[ERROR]` findings and zero `[WARN] HierarchyDrift` warnings.

## §4 Cross-Step Invariants & Ownership Boundaries
- **Component ownership:** `STEP 61A` and `STEP 61B` touch files owned by `.rocket/` component `scripts` (`deny.toml`, `.github/workflows/release.yml`). `STEP 61C` updates blueprint metadata for `scripts` and `backend_core` only.
- **No Rust code or lockfile churn:** `Cargo.toml`, `crates/*/Cargo.toml`, `Cargo.lock`, and `crates/**/*.rs` are untouched in Phase 43 (all locked crates already pass `unmaintained = "all"` and `unsound = "all"` after `e1c24c1`; `ssh-key = "0.7.0-rc.11"` stays pinned per 2026-12-27 recorded decision).
- **Neutrality ratchet:** `bash scripts/check-neutral.sh` scans all tracked files including `.github/workflows/*.yml`, `deny.toml`, and `.rocket/**`; every step must preserve `0` allowlisted files and `0` distro tokens.
- **No silent workarounds:** Never add `ignore` entries or `[[bans.skip]]` to `deny.toml`, and never weaken `ci.yml`/`security.yml`/`release.yml` gates.

## §5 Nebulous Traceability

| Nebulous ID | Stage / Scope | Covered By Section(s) | Planned Step(s) |
| :--- | :--- | :--- | :--- |
| `TASK-0212` | `backlog` / `inbox` (`pending`, `low`) | `§1`, `§4` | `STEP 61A` (verifies zero `"BSD-2-Clause"` / `-D license-not-encountered` after `ca59b97`; closed at Phase 43 review) |
| Phase 43 roadmap item 1 (transitive RUSTSEC `deny.toml`) | `post_production` | `§1`, `§4` | `STEP 61A` |
| Phase 43 roadmap item 2 (`release.yml` prerelease + neutrality + workflow parity) | `post_production` | `§2.1`, `§2.2`, `§4` | `STEP 61B` |
| Phase 43 roadmap item 3 (`.rocket/` metadata sync + `rktb audit --strict`) | `post_production` | `§3.1`–`§3.4`, `§4` | `STEP 61C` |
