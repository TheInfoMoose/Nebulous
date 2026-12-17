# Phase 41 review

Range: `2e631b3..adeeb6e` (`2e631b34d1d54591853d20d638e5818fb2b1e5b5..adeeb6e4316d234b34a405483f2a58bf36ef8ac8`)

## Independent pass

### Findings

1. **`deny.toml:27` — Unmatched `"BSD-2-Clause"` license allowance triggers `cargo deny` warning**
   - **Class:** `new defect`
   - **Trigger:** Run `cargo deny check advisories bans licenses sources` after Phase 41 removed `arboard`'s default `image-data` feature (which previously pulled in `zerocopy` / `zerocopy-derive`, the last crates in the graph declaring `BSD-2-Clause`).
   - **Effect:** `cargo deny check licenses` still exits `0` (`licenses ok`), but emits `warning[license-not-encountered]: license was not encountered` on `"BSD-2-Clause"` at `deny.toml:27`. Removing `"Unicode-DFS-2016"` and `"WTFPL"` cleaned up two unused allowances while leaving `"BSD-2-Clause"` newly stale.

### What was traced (no defects found)

- **`thiserror` 1.0 → 2 (`Cargo.toml`, `crates/backend_core/src/error.rs`):** Verified all 5 modified `PathBuf` error variants (`Io`, `TrackerRootNotFound`, `NoWorkspaceForTui`, `LockTimeout`, `UnsupportedSchema`) preserve exact `Display` output against `<base>` and are covered by `pathbuf_error_variants_preserve_display_format`. Confirmed no other workspace crate depends on `thiserror` directly.
- **`aes-gcm` 0.10 → 0.11 & `sha2` 0.10 → 0.11 (`crates/backend_core/Cargo.toml`, `crates/backend_core/src/crypto/mod.rs`):** Verified `Nonce::from(nonce_bytes)` + `&nonce` preserves 96-bit nonce framing and `NEBV\x01` / legacy headerless wire compatibility. Independently verified the SHA-256 KDF digest (`printf 'test-context\0test-secret' | sha256sum`) and NIST SP 800-38D Test Case 14 vector asserted in `aes256_gcm_and_sha256_kdf_preserve_wire_format_vector`.
- **`rand` 0.8 → `getrandom` 0.4 (`crates/backend_core/Cargo.toml`, `src/crypto/keys.rs`, `src/crypto/mod.rs`, `src/storage/id.rs`, `tests/credential_hygiene.rs`):** Traced all 4 production CSPRNG sites (`generate_ed25519_keypair`, `encrypt_aes256_gcm`, `load_or_create_vault_master_key`, `allocate_next_id`) and both `TestCryptoRng` test helpers. Confirmed OS CSPRNG errors now propagate cleanly rather than panicking, and `allocate_hash_id` exits on the first RNG error (`allocate_hash_id_propagates_rng_error`, `calls == 1`).
- **`notify` 6 → 8 (`crates/backend_core/Cargo.toml`, `crates/backend_core/src/watcher/mod.rs`):** Verified `RecommendedWatcher`, `Event::need_rescan()`, `EventKind`/`ModifyKind`, `INotifyWatcher::drop`, and end-to-end watcher auto-reconciliation tests pass.
- **`arboard` `default-features = false` (`crates/nebulous_cli/Cargo.toml`, `src/clipboard.rs`):** Inspected `arboard 3.7.0`'s manifest; default features only enable `image-data`, while `nebulous_cli` exclusively calls `Clipboard::new().and_then(|mut cb| cb.set_text(owned))` and retains `wayland-data-control` on Linux plus native text backends on macOS (`objc2-app-kit`/`objc2-foundation`) and Windows (`clipboard-win`/`windows-sys`).
- **Static & test gates:** Verified `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bash scripts/check-neutral.sh`, `cargo run --locked -p nebulous_cli -- --help`, and `cargo deny --offline check advisories bans licenses sources` all exit `0`. No sensitive data found in changed files; no existing assertions weakened or removed.

### What was not checked

- Compilation and test execution on macOS (`notify 8` `objc2-core-services`, `arboard` without `image-data`) and Windows (`notify 8` `windows-sys 0.61`, `arboard` without `image-data`) — verified statically via registry manifests only.
- Online RustSec advisory DB refresh (`cargo deny` ran `--offline` against the local advisory DB cache).
- Live desktop clipboard round-trip on an active Wayland/X11/macOS/Windows display session.
- `CHANGELOG.md` (deferred to contract pass as documentation).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract verification (`STEP 59A`–`STEP 59F`)

- **`STEP 59A` (`TASK-0202`, closed):** Met at commit time (`70d2569`). `serde`, `serde_core`, and `serde_derive` updated from `1.0.229` to `1.0.230`; `"Unicode-DFS-2016"` and `"WTFPL"` removed from `deny.toml`. However, the goal of *zero `warning[license-not-encountered]` warnings* was subsequently broken by `STEP 59E` removing `arboard`'s `image-data` feature (which removed `zerocopy`/`zerocopy-derive`, the last `BSD-2-Clause` crates), leaving `"BSD-2-Clause"` unmatched at `deny.toml:27`. Neither `STEP 59E` nor `STEP 59F` had `deny.toml` in `ALLOWED_FILES`, and `cargo deny check` exits `0` on warnings.
- **`STEP 59B` (`TASK-0203`, closed):** Met (`d8cbb6c`). Workspace `thiserror = "2"`, all 5 `PathBuf` variants in `crates/backend_core/src/error.rs` preserve exact `Display` formatting with `.display()`, `pathbuf_error_variants_preserve_display_format` added, zero active `thiserror v1` / `thiserror-impl v1`.
- **`STEP 59C` (`TASK-0204`, closed; advances `TASK-0111`):** Met (`2a43eb0`). `aes-gcm = "0.11"` and `sha2 = "0.11"`, `Nonce::from(nonce_bytes)` + `&nonce`, panic-free slice conversion on decrypt, `aes256_gcm_and_sha256_kdf_preserve_wire_format_vector` added, zero active RustCrypto duplicates across all 14 crates, and 1 lockfile entry each for the 9 non-`ratatui-termwiz` crates.
- **`STEP 59D` (`TASK-0205`, closed; advances `TASK-0111`):** Met (`d2e506e`). `rand = "0.8"` removed, `getrandom = "0.4"` added, all 4 production CSPRNG sites propagate errors without `.unwrap()`/`.expect()`, both `TestCryptoRng` structs migrated, `allocate_hash_id_propagates_rng_error` added, zero `rand`/`rand_chacha`/`ppv-lite86` in active graph, zero `getrandom`/`rand_core` duplicates.
- **`STEP 59E` (`TASK-0206`, closed):** Met (`13a10fb`). `notify = "8"` in `backend_core`, `default-features = false` on both `arboard` declarations in `nebulous_cli` (preserving `wayland-data-control` on Linux), `watcher/mod.rs` required no API edits, zero active `bitflags` duplicates/v1, `mio` == 1, `miniz_oxide` == 0, `image` == 0, zero `windows-sys 0.48.0`.
- **`STEP 59F` (`TASK-0207`, closed):** Met (`818b511`). `CHANGELOG.md` `## [Unreleased]` updated with `### Changed` and `### Security` entries covering all Phase 41 dependency/supply-chain changes; released `## [0.2.0]` and `## [0.1.0]` sections untouched; locked clippy/test, `scripts/check-neutral.sh`, and `cargo deny check advisories bans licenses sources` exit `0`.

### Unrequested changes, deferrals, and amendments

- **Unrequested changes:** None. Every touched file matches its step's `ALLOWED_FILES`.
- **Amendments:** None (`.phased/amendments/` absent).
- **Deferrals:** `.phased/deferred/59B.md`, `59C.md`, `59D.md`, and `59E.md` were generated during initial runs when raw `Cargo.lock` greps tripped on disabled optional `ratatui-termwiz`/`jiff` entries and `cargo tree --prefix none` without `--depth 0`. `phase-issue` restaged the gates (`0fc5801`, `36391cf`), and all 4 steps subsequently passed and closed. **Zero deferred steps remain to re-split.**
- **Stale pending scope-lapse tasks:** Neon filed `TASK-0208`, `TASK-0209`, `TASK-0210`, and `TASK-0211` (`status = pending`, `severity = high`, `post_production/backend_core`) for those `POST_GATE` spec gaps. All four were resolved by commits `0fc5801` and `36391cf` and the subsequent step passes, so all four are proposed to close at approval.

### Origins of Independent Findings

- **Finding #1 (`deny.toml:27` unmatched `"BSD-2-Clause"`):** Origin: **`plan`** — `STEP 59E` removed `arboard`'s `image-data` feature (dropping `zerocopy`) without including `deny.toml` in `ALLOWED_FILES` or asserting zero `warning[license-not-encountered]` in `STEP 59F`.

### Nebulous lifecycle stage check

- `neb stage --json`: `active_phase = "post_production"`.
- Plan header: `**Nebulous stage:** post_production`; latest tag `v0.2.0` (`2026-12-04`).
- Phase 41 is post-`v0.2.0` supply-chain hardening; no stage transition is needed.
- **`Advances:` check (`TASK-0111`):** Per the recorded Phase 41 decision (`STEPPED_IMPLEMENTATION_PLAN.md:369`), `STEP 59C`–`59D` resolved the dual RustCrypto split while `ssh-key = "0.7.0-rc.11"` remains pre-release; `TASK-0111` should **remain open** until `ssh-key 0.7.0` stable ships.

### Rocket Bench check

- `.rocket/` was not modified in Phase 41.
- `rktb --path /srv/devshare/Nebulous audit --strict` exited `0` with `No audit findings.` (0 `[ERROR]`, 0 `[WARN] HierarchyDrift`).

## Finding Triage Cards

### Card 1 — Stale `"BSD-2-Clause"` license allowance in `deny.toml`

- **Class:** `new defect` (also a `contract gap` against `STEP 59A`'s zero-license-warnings goal after `STEP 59E` ran)
- **Origin:** `plan`
- **Location:** workspace root (`inbox` scope / supply-chain config) — `deny.toml:27`
- **Impact:** Non-blocking CI warning (`warning[license-not-encountered]: license was not encountered` on `"BSD-2-Clause"` during `cargo deny check advisories bans licenses sources`). Zero runtime impact; `cargo deny` still exits `0`.
- **Fix sketch:** Remove `"BSD-2-Clause",` from `[licenses].allow` in `deny.toml` and verify `cargo deny check advisories bans licenses sources` emits zero `warning[license-not-encountered]`. Blast radius: 1 file (`deny.toml`, 1 line).
- **Recommended disposition:** `[backlog]` — Low-severity non-regression warning with zero CI breakage or runtime impact; parking in `backlog` avoids spinning up a dedicated maintenance phase for a 1-line warning cleanup unless you prefer folding it into the next `post_production` phase (`[next-phase]`).

## Handoff

- **Verdict:** PASS (0 regressions, 0 runtime/test defects; all 6 steps `STEP 59A`–`STEP 59F` closed; full static, locked test, neutrality, `cargo deny`, and `rktb audit --strict` gates exit `0`).
- **Active Nebulous stage:** `post_production` (no stage transition executed).
- **Filed items (`next-phase`):** none.
- **Filed items (`backlog`):**
  - `TASK-0212` (`low`, `backlog/inbox`, `pending`): Remove stale `"BSD-2-Clause"` license allowance from `deny.toml:27` (non-blocking `warning[license-not-encountered]` introduced when `STEP 59E` dropped `arboard` `image-data`/`zerocopy`).
- **Closed items:** `TASK-0208`, `TASK-0209`, `TASK-0210`, `TASK-0211` (superseded Phase 41 `POST_GATE` scope-lapse tasks resolved by `0fc5801`/`36391cf` and subsequent step passes).
- **Kept open (`Advances:`):** `TASK-0111` (dual RustCrypto split resolved; remains open for `ssh-key 0.7.0-rc.11` -> stable `0.7.0`).
- **Deferred steps to re-split:** none (all 4 deferred steps `59B`–`59E` were restaged and closed).
- **`.rocket/` sync:** `rktb pull` updated `backend_core.toml`, `docs.toml`, and `nebulous_cli.toml`; `rktb audit --strict` clean.
- **Decisions for user / next phase:** Push `main` to verify macOS/Windows CI matrix with `notify 8` and `arboard` (`default-features = false`), and decide whether the next phase addresses parked maintenance items (`TASK-0085`, `TASK-0086`, `TASK-0094`, `TASK-0110`, `TASK-0113`, `TASK-0116`) or backlog (`BUG-0068`, `TASK-0212`).
