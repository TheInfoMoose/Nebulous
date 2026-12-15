## Problem Description
STEP 59E spec gap: POST_GATE requires `[ "$(grep -c '^name = "bitflags"$' Cargo.lock)" -eq 1 ]`, but Cargo.lock retains `bitflags 1.3.2` via unactivated optional dependencies of `jiff 0.2.39` (`defmt 1.2.0` -> `bitflags 1.3.2`) and `ratatui 0.30.2` (`ratatui-termwiz 0.1.2` -> `termwiz` -> `wezterm-input-types` -> `bitflags 1.3.2`). Neither is active in the resolved dependency graph (`cargo tree -i bitflags@1.3.2 --all-features --target all` prints nothing; `cargo deny check bans` reports zero `bitflags` duplicates). Checking the active graph (e.g., `! cargo tree -d --target all | grep -q '^bitflags '`) or `cargo deny check bans` passes while the raw `Cargo.lock` grep returns 2. Location: `STEPPED_IMPLEMENTATION_PLAN.md` (STEP 59E `[POST_GATE]`) and `Cargo.lock`.
Lapse: L1 marker grep
Kind: scope-lapse
Found during: STEP 59E (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
