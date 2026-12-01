## Problem Description
Phase 33 review finding (regression, origin: plan+coder). In crates/nebulous_cli/src/tui/render.rs:607-608, inserting '[r] Reload ' (+11 cols) grew the default footer from 120 to 131 cols. At widths 120..=130, '[q] Quit' (and 'Filter' tail at 120..=122) is clipped off the right edge. Also update tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint (crates/nebulous_cli/tests/cli_integration.rs:3823-3828) to assert '[q]' / 'Quit' remains visible at 120x24.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
