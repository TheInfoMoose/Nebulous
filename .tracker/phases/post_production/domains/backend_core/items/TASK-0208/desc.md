## Problem Description
STEP 59B spec gap: POST_GATE requires `[ "$(grep -c '^name = "thiserror"$' Cargo.lock)" -eq 1 ] && [ "$(grep -c '^name = "thiserror-impl"$' Cargo.lock)" -eq 1 ]`, vs Cargo always resolving optional dependencies of `ratatui 0.30.2` (`ratatui-termwiz 0.1.2` -> `termwiz 0.23.3` -> `filedescriptor 0.8.3` / `wezterm-blob-leases 0.1.1` / `wezterm-dynamic 0.2.1` -> `thiserror 1.0.69` / `thiserror-impl 1.0.69`) into `Cargo.lock` even when disabled. Active dependency tree (`cargo tree -i thiserror@2.0.21`, `cargo tree -d`) already deduplicates `thiserror` to `2.0.21` alone; gate should check `cargo tree` (e.g., `[ -z "$(cargo tree -i thiserror@1.0.69 2>/dev/null)" ]` or `! cargo tree --format '{p}' | grep -q '^thiserror v1\.'`) rather than raw `Cargo.lock` counts. Location: `Cargo.lock:3083`.
Lapse: L1 marker grep
Kind: scope-lapse
Found during: STEP 59B (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
