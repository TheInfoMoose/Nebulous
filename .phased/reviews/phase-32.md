# Phase 32 review

Range: `f045c48..d00f3b0`

## Independent pass

### Findings

1. **`crates/nebulous_cli/src/tui/mod.rs:102-110` (`PanicHookGuard::drop`) — `regression` (+ `test defect` at `crates/nebulous_cli/src/tui/mod.rs:202-254`)**
   - **Trigger:** Any panic inside `run_tui` after `PanicHookGuard::install(restore_terminal)` is created.
   - **Effect:** The installed hook restores the terminal and invokes the previous hook, then stack unwinding drops `_panic_guard` on the panicking thread (`std::thread::panicking() == true`). `PanicHookGuard::drop` unconditionally calls `std::panic::set_hook(prev_hook)`, which panics in Rust's standard library (`"cannot modify the panic hook from a panicking thread"`). A panic inside `Drop` while unwinding causes an immediate process abort (`fatal runtime error: panic in a destructor during cleanup`). At `f045c48`, a panic in `run_tui` unwound cleanly without double-panicking.
   - **Test defect:** `panic_hook_guard_restores_previous_hook_without_stacking` places `std::panic::catch_unwind` *inside* the guard's lexical block, so `_guard` is only dropped when `!std::thread::panicking()` and never tests unwinding through `Drop`.

2. **`crates/nebulous_cli/src/commands/mod.rs:2811-2842` (`ComponentCommand::Rollback`) — `new defect` (+ `test defect` at `crates/nebulous_cli/tests/cli_integration.rs:2909-2986`, plus sibling `old bug` at `crates/backend_core/src/mcp/mod.rs:2268-2290`)**
   - **Trigger:** Running `neb component rollback <id> --item <missing-id>` without `--no-restore` (the default).
   - **Effect:** `storage.rollback_component_to_pinned(&initial.id)?` (line 2814) mutates and writes `nebulous.component.toml` on disk *before* `storage.record_regression(item_id, ...)?` (line 2832) checks/updates the explicit item. If `item_id` does not exist, the command exits non-zero while leaving `nebulous.component.toml` already mutated on disk (partial save with no rollback).
   - **Sibling:** `McpServer::tool_rollback_to_pinned_release` (`crates/backend_core/src/mcp/mod.rs:2284-2290`) still wraps `storage.record_regression` in `if let Ok(...)`, silently swallowing errors even when `parsed.item_id` was explicitly supplied.
   - **Test defect:** `cli_rollback_explicit_item_propagates_error` passes `--no-restore`, so it does not verify that a failed explicit `--item` leaves `nebulous.component.toml` untouched on the default restore path.

3. **`crates/nebulous_cli/src/tui/render.rs:228-246` (`render_stage_and_timer_bar`) — `new defect`**
   - **Trigger:** Terminal widths where `compact` stages fit alone (`compact_width <= max_width`) and `compact + " ║ " + timer` overflows, while `tight + " ║ " + timer` would fit. With the 3 canonical stages (`compact` = 62 cols, `tight` = 56 cols):
     - Idle timer (`⏱ IDLE`, 6 cols): affected at widths `65..=70` cols.
     - Active sequential timer (e.g. `⏱ FEAT-0001 120m`, 16 cols): affected at widths `75..=80` cols (including standard 80-column terminals).
     - Active hash timer (e.g. `⏱ FEAT-7F3A2C 120m`, 18 cols): affected at widths `77..=82` cols (including standard 80-column terminals).
   - **Effect:** Because `if spans_display_width(&compact) <= max_width` matches first, the inner timer check fails and drops the timer from the bar instead of falling through to the `tight` layout that fits both stages and timer.

4. **`crates/nebulous_cli/src/tui/render.rs:1122-1130` (`render_move_modal`) — `new defect`**
   - **Trigger:** Opening the Move modal (`m`) in a project with 1 or 2 registered phases.
   - **Effect:** `if mv.stages.len() <= 3` displays `"Press [1/2/3] or [Enter] to Move │ [Esc] Cancel"` even when stage `3` (or `2`) does not exist.

5. **`crates/backend_core/src/mcp/mod.rs:1941-1980` (`tool_record_rolling_update`) — `old bug`**
   - **Trigger:** `record_rolling_update` with `create_tracking_item: true` where `storage.create_item(...)` succeeds, then `storage.write_component_manifest(&manifest)` or `storage.record_component_rolling_update(&comp_id, entry)` fails.
   - **Effect:** The newly created tracking item and incremented counter remain on disk even though the rolling update failed. (Invalid `phase_id`/`scope_id` failures before `create_item` now leave `nebulous.component.toml` untouched.)

### Traced & Clean
- `crates/backend_core/src/git_sync/mod.rs` & `crates/backend_core/src/mcp/mod.rs` (`looks_like_path` removal, `validate_credential_account_name`, and `credential_hygiene.rs` test): no remaining `looks_like_path` siblings; path-like inputs still rejected by syntax.
- `crates/nebulous_cli/src/main.rs`: JSON error fallback properly escapes `err.to_string()` and emits `{"status":"error","error":...}`.
- `crates/nebulous_cli/src/clipboard.rs` & `crates/nebulous_cli/Cargo.toml`: bounded worker thread timeout + OSC 52 fallback; Linux-only `wayland-data-control` feature split.
- `crates/nebulous_cli/src/commands/mod.rs`: `handle_init` warnings (stderr in text mode, `warnings` field in JSON), `handle_start` `resolve_context_cwd` & `warn_if_capped`, `handle_move` single-arg item-ID guard (ASCII case-insensitive + hash IDs), `handle_timer` case-insensitive ID matching and `--json` stderr suppression, `read_pat_input` in-place `Zeroizing<String>` trimming, `handle_sync` SHA selection, `handle_sync_index` `task=` counter, `ComponentCommand::Init` strict `ComponentType::from_str`.
- `crates/nebulous_cli/src/tui/state.rs` & `crates/nebulous_cli/src/tui/render.rs`: dynamic stages (`1..=9`, Move modal, Create modal stage cycling), multiline description (`Shift+Enter`/`Alt+Enter`/`Ctrl+J`, wrapping, vertical auto-scroll), fixed-position severity pills (fit at `>= 64` cols), dynamic ID column width (`clamp(9, 16)`), `truncate_to_display_width` + `input_scroll_window` display-width handling, in-memory `recurrence_counts` cache, `action_jump_whats_next` filter clearing, and error surfacing in `action_start_work`/`action_copy_context`.
- Sensitive data scan across all 13 changed files: no real IPs, emails, hostnames, credentials, tokens, or internal paths found.

### Not Checked
- Live interactive terminal rendering / raw-mode behavior (including real `arboard` X11/Wayland/macOS/Windows clipboard backends and OSC 52 terminal passthrough).
- Runtime execution of `cargo test --workspace`, `cargo clippy`, or `cargo fmt --check` (code-trace review only).
- Non-Linux cross-compilation of `arboard` without `wayland-data-control`.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step Compliance
- **STEP 50A (`BUG-0048`, `BUG-0049`):** All contract items, `Must still work`, and tests met.
- **STEP 50B (`BUG-0022`):** All contract items, `Must still work`, and tests met.
- **STEP 50C (`BUG-0027`):** All 6 contract items and tests met (`--copy=false` used instead of plan's `--no-copy` to match clap syntax). However, Contract #6 did not require validating `--item` before `rollback_component_to_pinned`, and its test specified `--no-restore`, leaving a default-restore partial-save defect (Finding 2).
- **STEP 50D (`BUG-0031`):** All 6 contract items, drops, and 3 tests met.
- **STEP 50E (`BUG-0005`, `BUG-0006`, `BUG-0007`):** All contract items and both tests met.
- **STEP 50F (`BUG-0028`, `BUG-0029`):** All 4 contract areas and 4 tests met (coder correctly used `'n'` instead of plan's typo `'w'` for What's Next jump). However, `PanicHookGuard::drop` introduces a double-panic abort regression on TUI panics (Finding 1), `render_stage_and_timer_bar` drops the timer unnecessarily in the `compact`-without-timer window (Finding 3), and `render_move_modal` hardcodes `[1/2/3]` for 1–2 stages (Finding 4).
- **Deferrals / Amendments:** None in Phase 32 (all 6 steps `50A`–`50F` committed on first pass).

### Origin & Filed Items
| # | Finding | Class | Origin | Filed |
| :-: | :--- | :--- | :--- | :--- |
| 1 | `PanicHookGuard::drop` calls `set_hook` while panicking -> abort (`tui/mod.rs:102-110`) | `regression` + `test defect` | `coder` | `BUG-0050` (high, pending) |
| 2 | `neb component rollback --item <missing>` mutates manifest before failing; MCP sibling swallows error (`commands/mod.rs:2811-2842`, `mcp/mod.rs:2268-2290`) | `new defect` + `test defect` + `old bug` | `plan` / `coder` (`pre-existing` MCP) | `BUG-0051` (medium, pending) |
| 3 | `render_stage_and_timer_bar` drops timer when `compact` fits alone even though `tight` fits both (`tui/render.rs:228-246`) | `new defect` | `coder` | `BUG-0052` (low, pending) |
| 4 | `render_move_modal` hardcodes `[1/2/3]` hint for 1–2 stages (`tui/render.rs:1122-1130`) | `new defect` | `coder` | `BUG-0053` (low, pending) |
| 5 | `tool_record_rolling_update` leaves orphaned item if manifest write fails after `create_item` (`mcp/mod.rs:1941-1980`) | `old bug` | `pre-existing` | `BUG-0054` (low, pending) |

## Handoff

- **Verdict:** **PASS WITH FOLLOW-UPS** (1 high-severity panic-hook regression in `STEP 50F`, 1 medium rollback partial-save defect in `STEP 50C`, 3 low-severity items; zero deferrals).
- **Filed pending items by priority:**
  - **High:** `BUG-0050` (`PanicHookGuard::drop` double-panic abort on TUI panic + missing unwind test).
  - **Medium:** `BUG-0051` (`neb component rollback --item <missing>` mutates manifest before failing + MCP sibling `tool_rollback_to_pinned_release` swallows explicit `item_id` errors).
  - **Low:** `BUG-0052` (stage/timer bar drops timer when `tight` fits both), `BUG-0053` (`MoveModal` `[1/2/3]` hint for 1–2 stages), `BUG-0054` (`tool_record_rolling_update` post-`create_item` non-atomicity).
- **Deferred steps to re-split:** None.
- **Ready to close (pending user approval):** `BUG-0048`, `BUG-0049`, `BUG-0022`, `BUG-0027`, `BUG-0031`, `BUG-0005`, `BUG-0006`, `BUG-0007`, `BUG-0029`.
- **Hold open:** `BUG-0028` (until `BUG-0050` fixes the `PanicHookGuard::drop` regression introduced by `STEP 50F`), unless user prefers closing `BUG-0028` and tracking purely via `BUG-0050`.
- **Next phase recommendation:** Fix `BUG-0050` and `BUG-0051` (plus `BUG-0052`/`BUG-0053` if bundling TUI polish) before advancing to larger refactor/release work.
