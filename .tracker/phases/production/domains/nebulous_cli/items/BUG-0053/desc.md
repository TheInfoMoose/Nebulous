## Problem Description
Phase 32 review (STEP 50F): crates/nebulous_cli/src/tui/render.rs:1122-1130 displays 'Press [1/2/3] or [Enter] to Move' whenever mv.stages.len() <= 3, advertising nonexistent stage keys for 1- or 2-stage projects.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
