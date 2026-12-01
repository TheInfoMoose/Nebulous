## Problem Description
Imported from roadmap step `STEP 53B`: Make TUI render_footer_bar status_message branch responsive at 64..=120 cols (BUG-0058) and replace hardcoded [1/2/3] hints with dynamic stage-key hints (BUG-0028)
- Step ID: `STEP 53B`
- Command: `/goal`
- Roadmap order: 2
- Target files:
  - `crates/nebulous_cli/src/tui/render.rs`
  - `crates/nebulous_cli/tests/cli_integration.rs`

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
