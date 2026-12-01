## Problem Description
Imported from roadmap step `STEP 50D`: Fix CLI hygiene: zeroize NEB_GIT_PAT, suppress --json stderr timer notes + add to TimerCommand::Start/Stop, case-insensitive timer IDs, strict ComponentCommand::Init --type, Linux-gated Wayland feature, and main.rs JSON escaping (BUG-0031 / AUD-31)
- Step ID: `STEP 50D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `crates/nebulous_cli/src/commands/mod.rs`
  - `crates/nebulous_cli/src/main.rs`
  - `crates/nebulous_cli/Cargo.toml`
  - `Cargo.lock`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
