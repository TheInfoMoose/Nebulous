## Problem Description
Phase 32 review (STEP 50F): crates/nebulous_cli/src/tui/render.rs:228-246 takes the compact branch whenever stages alone fit <= max_width, dropping the timer if compact + timer overflows instead of falling through to the tight layout. Affects widths 65..=70 (idle) and 75..=82 (active sequential/hash timer, including 80-col terminals).

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
