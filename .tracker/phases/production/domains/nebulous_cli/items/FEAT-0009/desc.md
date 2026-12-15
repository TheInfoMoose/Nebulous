## Problem Description
Currently set_active_phase promotes the target stage from Planned to InProgress but leaves superseded stages InProgress. Support optional --complete-previous on neb stage <target> so advancing pre_production -> production -> post_production cleanly marks prior stages Completed in phase.toml.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
