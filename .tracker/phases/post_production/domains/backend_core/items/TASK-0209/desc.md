## Problem Description
STEP 59C spec gap: `[POST_GATE]` asserts `grep -c "^name = \"$c\"$" Cargo.lock` equals `1` for all 14 RustCrypto crates, including `block-buffer`, `cpufeatures`, `crypto-common`, `digest`, and `sha2`. After upgrading `backend_core` to `aes-gcm = "0.11"` and `sha2 = "0.11"`, `cargo tree -d` confirms zero active duplicates across all 14 crates, and 9 crates (`aead`, `aes`, `aes-gcm`, `cipher`, `ctr`, `ghash`, `inout`, `polyval`, `universal-hash`) have count `1` in `Cargo.lock`. However, `Cargo.lock` retains count `2` for `block-buffer`, `cpufeatures`, `crypto-common`, `digest`, and `sha2` because `ratatui 0.30.2` (in `crates/nebulous_cli/Cargo.toml`) declares optional dependency `ratatui-termwiz -> termwiz -> wezterm-blob-leases -> sha2 0.10.9`, and Cargo's lockfile always includes optional dependencies even when the feature is disabled. Location: `STEPPED_IMPLEMENTATION_PLAN.md` (STEP 59C `[POST_GATE]`) / `Cargo.lock`.
Lapse: L1 marker grep
Kind: scope-lapse
Found during: STEP 59C (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
