## Problem Description
STEP 59C spec gap: POST_GATE runs `! cargo tree --offline -d --workspace --prefix none --format '{p}' | grep -qE '^(aead|aes|aes-gcm|block-buffer|cipher|cpufeatures|crypto-common|ctr|digest|ghash|inout|polyval|sha2|universal-hash) '`, but `--prefix none` without `--depth 0` strips tree indentation from reverse-dependency ancestor lines under duplicated `getrandom v0.4.3` (whose duplicate `getrandom v0.2.17` comes from `rand 0.8`, explicitly forbidden from removal until STEP 59D). Consequently non-duplicate ancestors (`crypto-common v0.2.2`, `aead v0.6.1`, `aes-gcm v0.11.1`, `cipher v0.5.2`, `aes v0.9.3`, `ctr v0.10.1`, `digest v0.11.3`, `sha2 v0.11.1`, `universal-hash v0.6.1`, `polyval v0.7.3`, `ghash v0.6.0`) start at column 0 and falsely match the grep. Using `--depth 0` (or omitting `--prefix none`) checks only actual duplicate roots, where all 14 RustCrypto crates have zero duplicates. Location: `STEPPED_IMPLEMENTATION_PLAN.md:STEP 59C [POST_GATE]`.
Lapse: L1 marker grep
Kind: scope-lapse
Found during: STEP 59C (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
