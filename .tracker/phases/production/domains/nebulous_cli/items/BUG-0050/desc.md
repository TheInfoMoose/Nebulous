## Problem Description
Regression from Phase 32 (STEP 50F): crates/nebulous_cli/src/tui/mod.rs:102-110 calls std::panic::set_hook unconditionally in Drop. When run_tui panics, Drop runs while std::thread::panicking() is true, causing set_hook to panic ('cannot modify the panic hook from a panicking thread') and aborting the process. Guard with !std::thread::panicking() and add a test that unwinds through PanicHookGuard::drop.

## Reproduction Steps
1. Inspect `crates/nebulous_cli`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/nebulous_cli`
