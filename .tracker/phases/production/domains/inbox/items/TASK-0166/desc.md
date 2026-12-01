## Problem Description
STEP 51C spec gap: `[POST_GATE]` runs `cargo deny --offline check bans licenses sources` without `--target`, which fails offline on Linux when Windows-only crates (`windows-sys v0.61.2`, `anstyle-wincon v3.0.11`) are not in the local cargo cache. Adding `targets` to `deny.toml` is forbidden (`FORBIDDEN_SCOPE`: do not weaken `deny.toml` checks). Running with `--target x86_64-unknown-linux-gnu` exits 0 (`bans ok, licenses ok, sources ok`). Location: `STEPPED_IMPLEMENTATION_PLAN.md:51C`.
Lapse: L4 other
Kind: scope-lapse
Found during: STEP 51C (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
