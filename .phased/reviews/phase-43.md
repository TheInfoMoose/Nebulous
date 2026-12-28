# Phase 43 review

Range: `fae3e9d973365348a4b62ce0163dfa71f070244a..e97fb6199e5f94627460598829148f94dcb93156`

## Independent pass

### Findings

1. **Pre-release publishing path is unreachable (`regression`)**
   - **Location:** `.github/workflows/release.yml:176`, `.github/workflows/release.yml:31`, `scripts/release-check.sh:19` (sibling: `scripts/bump-version.sh:20`)
   - **Trigger:** Push a semver pre-release tag containing `-` (e.g., `v0.3.0-rc.1` or `v1.0.0-alpha.1`), or push a `v0.x.y` tag (current `Cargo.toml` version is `0.2.0`; all 6 existing tags are `v0.0.1`..`v0.2.0`).
   - **Effect:** Replacing `prerelease: ${{ startsWith(github.ref_name, 'v0.') }}` with `prerelease: ${{ contains(github.ref_name, '-') }}` makes `v0.x.y` tags publish as non-prerelease ("Latest") GitHub Releases, while any tag with `-` fails immediately at `.github/workflows/release.yml:31` because `scripts/release-check.sh:19` strictly enforces `^v[0-9]+\.[0-9]+\.[0-9]+$` and exits with status `2` (verified locally: `bash scripts/release-check.sh v0.2.0-rc.1` exits `2`; `scripts/bump-version.sh:20` has the same strict regex). As a result, no tag accepted by `release.yml` can ever evaluate `prerelease` to `true`; GitHub pre-release publishing is completely unreachable.

2. **MCP Registry publish job is not gated against pre-release tags (`new defect`)**
   - **Location:** `.github/workflows/release.yml:182-185`
   - **Trigger:** Once `scripts/release-check.sh` is updated to accept semver pre-release tags containing `-` (to make line 176 functional), pushing a pre-release tag such as `v1.0.0-rc.1`.
   - **Effect:** `publish-registry` depends on `publish` (`needs: publish`) with no `if: ${{ !contains(github.ref_name, '-') }}` condition, so a pre-release GitHub Release will also trigger `./mcp-publisher publish dist/server.json` against the public MCP Registry (`io.github.TheInfoMoose/nebulous`). (Currently latent only because Finding 1 blocks `-` tags earlier in `build-linux-x86_64`.)

### What was traced
- Read full diffs and full file contents of all 5 non-tracker changed files: `.github/workflows/release.yml`, `deny.toml`, `.rocket/components/backend_core.md`, `.rocket/components/scripts.md`, `.rocket/components/scripts.toml`.
- Verified `.github/workflows/release.yml` YAML syntax (`yaml.safe_load` OK) and neutrality check step placement (runs immediately after checkout, before release guard and system package installation, matching `.github/workflows/ci.yml`).
- Ran `bash scripts/check-neutral.sh` locally (`OK`, 0 allowlisted files/lines).
- Verified `scripts/release-check.sh` against `v0.2.0` (OK) and `v0.2.0-rc.1` (exit 2) and inspected sibling `scripts/bump-version.sh`.
- Verified `deny.toml` (`unmaintained = "all"`, `unsound = "all"`) locally with `cargo deny --offline check advisories bans licenses sources` (`cargo-deny 0.20.2`: `advisories ok, bans ok, licenses ok, sources ok`).
- Verified `.rocket/components/backend_core.md` (`27-tool` matches `crates/backend_core/src/mcp/mod.rs:577-934` and test assertion at `crates/backend_core/src/mcp/mod.rs:3376`; all 10 listed modules exist under `crates/backend_core/src/`).
- Verified `.rocket/components/scripts.md` and `.rocket/components/scripts.toml` (all 13 listed files exist on disk and cover every file in `scripts/` and `.github/workflows/`).
- Checked all changed hunks for sensitive data (none found).

### What was not checked
- Live GitHub Actions execution of `.github/workflows/release.yml` (including `softprops/action-gh-release`, `mcpb`, `cosign`, and `mcp-publisher`).
- Online RustSec advisory-db fetch in `cargo deny` (sandbox has no network; verified with `--offline` against the local advisory DB cache only).
- `rktb audit --strict` and `.rocket/project.toml` / sibling `.rocket/components/*.toml` files (deferred to Contract pass).
- Full `cargo clippy` / `cargo test` run (no `.rs` or `Cargo.toml`/`Cargo.lock` files changed in this phase).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification
- **STEP 61A (`deny.toml`, `TASK-0217`, Advances `TASK-0212`):** Met. `[advisories]` sets `unmaintained = "all"` and `unsound = "all"`, preserves `db-urls`, `yanked = "deny"`, `ignore = []`, and keeps `[graph]`, `[bans]` (zero `skip` entries), `[licenses]` (10 SPDX entries, zero `"BSD-2-Clause"`), and `[sources]` unchanged per `.phased/interfaces/phase-43.md` §1. Verified locally with `cargo deny --offline --locked check -D license-not-encountered advisories bans licenses sources` (`advisories ok, bans ok, licenses ok, sources ok`, exit `0`). `TASK-0212` is verified and ready to close.
- **STEP 61B (`.github/workflows/release.yml`, `TASK-0218`):** Met strictly as specified. `Neutrality check (no distro-specific names)` (`bash scripts/check-neutral.sh`) is inserted immediately after `Checkout repository` and before `Release guard`; `prerelease` is updated to `${{ contains(github.ref_name, '-') }}`; all permissions, packaging, `.mcpb`, `server.json`, and `publish-registry` steps are preserved; and cross-workflow parity (§2.2) across `ci.yml`, `security.yml`, and `release.yml` is verified (all `uses:` pinned to 40-char lowercase hex SHAs, `permissions: contents: read`, `cargo-deny` command parity, and `check-neutral`/`fmt`/`clippy`/`test` parity).
  - **Spec tension noted:** `.phased/interfaces/phase-43.md` §2.1 bullet 2 states that hyphenated SemVer prerelease tags (e.g., `v0.2.1-rc.1`) publish with `prerelease: true`, while §2.1 bullet 3 explicitly locks `scripts/release-check.sh` to `^v[0-9]+\.[0-9]+\.[0-9]+$` for Phase 43. Both Independent Pass findings remain intact above the seal and trace to this plan-level scope boundary (`origin: plan`).
- **STEP 61C (`.rocket/components/{scripts.toml,scripts.md,backend_core.md}`, `TASK-0219`):** Met. `".github/workflows/security.yml"` added to `scripts.toml` `files`, `scripts.md` updated to `.github/workflows/{ci.yml,security.yml,release.yml}`, and `backend_core.md` updated to `27-tool JSON-RPC 2.0`.
- **Deferrals / Amendments / Unrequested changes:** None. All 3 steps (`61A`–`61C`) passed on first attempt with zero deferrals, zero amendments, zero out-of-scope edits, and zero uncommitted Phase 43 deliverables.

### Nebulous lifecycle stage check
- `neb stage --json` reports `active_phase = "post_production"` (`production` completed; `post_production` in progress with 13/16 items completed — open items are `TASK-0107`, `TASK-0108`, `TASK-0111`).
- Matches `STEPPED_IMPLEMENTATION_PLAN.md` (`**Nebulous stage:** post_production`) and `### Future phases` (Phase 44 docs/v0.2.1 prep and Post-Phase 44 `[USER]` `v0.2.1` release remain in `post_production`). **No stage transition required.**

### Rocket Bench hierarchy check
- Ran `rktb --path /srv/devshare/Nebulous audit --strict` -> exited `0` with `No audit findings.` (zero `[ERROR]`, zero `[WARN] HierarchyDrift`).
- `.rocket/project.toml` defines 4 top-level components (`backend_core`, `nebulous_cli`, `scripts`, `docs`) at unique coordinates `(0,0)`, `(2,0)`, `(0,2)`, `(2,2)` inside `[grid] cols = 8 / rows = 6` with zero `parent_id` / `kind = "contains"` pairs.

### Origin mapping (Independent Pass findings)
- **Finding 1** (`release.yml:176` vs `scripts/release-check.sh:19` / `scripts/bump-version.sh:20` prerelease mismatch): **`plan`** (`.phased/interfaces/phase-43.md` §2.1 explicitly deferred widening `release-check.sh` while changing `release.yml` to `contains(github.ref_name, '-')`).
- **Finding 2** (`release.yml:182-185` `publish-registry` missing `!contains(github.ref_name, '-')` guard): **`plan`** (latent until Finding 1 widens tag validation; `FORBIDDEN_SCOPE` in `STEP 61B` prohibited altering `publish-registry`).

## Finding Triage Cards

### Finding 1 — Pre-release publishing path is unreachable (`release.yml` vs `release-check.sh` / `bump-version.sh`)
- **Class:** `regression`
- **Origin:** `plan`
- **Location:** `scripts` — `.github/workflows/release.yml:176`, `.github/workflows/release.yml:31`, `scripts/release-check.sh:19` (sibling: `scripts/bump-version.sh:20`)
- **Impact:** Concrete runtime failure if any hyphenated SemVer pre-release tag (e.g., `v0.3.0-rc.1`) is pushed (`release-check.sh` exits `2` before build/publish). Zero impact on stable `vX.Y.Z` tags such as the upcoming `v0.2.1` release (which intentionally publishes with `prerelease: false`).
- **Fix sketch:** Allow optional SemVer pre-release suffixes (`-[0-9A-Za-z.-]+`) in `scripts/release-check.sh:19` and `scripts/bump-version.sh:20` (plus regex escaping for `CHANGELOG.md` lookup). Blast radius: 2 shell scripts (`scripts/release-check.sh`, `scripts/bump-version.sh`).
- **Recommended disposition:** `[backlog]` (low severity, scope `scripts`) — Phase 44 targets stable `v0.2.1`, and `.phased/interfaces/phase-43.md` §2.1 explicitly deferred pre-release tag support; parking in `backlog` tracks the mismatch before any future `-rc`/`-beta` cut without blocking `v0.2.1`.

### Finding 2 — `publish-registry` job is not gated against pre-release tags
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `scripts` — `.github/workflows/release.yml:182-185`
- **Impact:** Latent today (blocked upstream by Finding 1); becomes a concrete runtime hazard once `release-check.sh` accepts `-` pre-release tags, causing pre-release tags to trigger MCP Registry publication (`io.github.TheInfoMoose/nebulous`) if the environment gate is approved.
- **Fix sketch:** Add `if: ${{ !contains(github.ref_name, '-') }}` to `jobs.publish-registry` in `.github/workflows/release.yml:182`. Blast radius: 1 file (`.github/workflows/release.yml`, 1 line).
- **Recommended disposition:** `[backlog]` (low severity, scope `scripts`, ideally combined with Finding 1 into one `backlog` task) — coupled directly to enabling SemVer pre-release tags in `release-check.sh`.

### Proposed `Advances:` closures
- **`TASK-0212`** (`backlog` / `inbox`, `pending`, `low`): *Remove stale BSD-2-Clause license allowance from deny.toml* — verified resolved by `STEP 61A` (`ca59b97` removed `"BSD-2-Clause"`; `cargo deny --offline --locked check -D license-not-encountered advisories bans licenses sources` exits `0` with zero warnings).

## Handoff

- **Verdict:** PASS (all 3 steps `STEP 61A`–`STEP 61C` met contract on first try; `cargo deny` offline check, `scripts/check-neutral.sh`, workflow SHA-pinning, and `rktb audit --strict` all clean).
- **Nebulous stage:** `post_production` (unchanged; matches Phase 44 `v0.2.1` prep).
- **Filed `next-phase` items:** none.
- **Filed `backlog` items:** `TASK-0220` (`low`, `backlog/scripts`, `pending`) — support SemVer `-` pre-release tags in `scripts/release-check.sh` and `scripts/bump-version.sh`, and gate `jobs.publish-registry` in `.github/workflows/release.yml` on `!contains(github.ref_name, '-')`.
- **Closed items:** `TASK-0212` (`backlog/inbox`, closed referencing `901be33`).
- **Deferred steps to re-split:** none.
- **Rocket Bench sync:** `rktb pull` synced 4 components (`TASK-0220` added to `scripts.toml`); `rktb audit --strict` passes with zero findings.
- **Next:** Ready for Phase 44 (`Documentation Standards Alignment & v0.2.1 Release Prep`) via fresh `Neon High` `phase-plan` session.


