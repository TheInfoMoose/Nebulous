# Phase 30 review

Range: `1c6d2dac5f15e6b1a4a79598edf26a8fcc8fce67..af78035e0e9489626ed7731d66dd1f9a98c73b7a`

## Independent pass

### Findings

1. **`crates/backend_core/src/git_sync/mod.rs:1532-1534`** — `new defect`
   - **Trigger:** User has unrelated unstaged local edits to a tracked file (e.g., `README.md`) not touched by the remote merge, and `pull_repo_with_auth` fails after `checkout_tree(tree, safe)` succeeds (e.g., `reconcile_indexes()` fails on a corrupt `.tracker/project.toml`, or `resolve_signature()` / `repo.commit()` fails).
   - **Effect:** `rollback_merge_checkout` invokes `repo.checkout_tree(local_tree, force)` with no pathspec, forcibly overwriting every tracked file in the working tree back to `local_tree` and permanently destroying unrelated unstaged edits that the preceding safe checkout had preserved. (The rollback integration test in `git_safety.rs` only checks an untracked file `NOTES.tmp`, not an unstaged modification to a tracked file.)

2. **`crates/backend_core/src/mcp/mod.rs:2669-2691`** — `new defect`
   - **Trigger:** Two different phases import plans that reuse the same step ID (e.g., `STEP 1` in `pre_production` and `STEP 1` in `production`), which `crates/backend_core/src/planning/import.rs:99-134` now explicitly allows by scoping `by_source_ref` to the target `phase_index`. An MCP client then calls a tool with `orrery.step_title` referencing `STEP 1`.
   - **Effect:** `item_id_from_orrery_step` still scans `index.all_items()` across all phases and fails with `ValidationError("2 items have source_ref 'STEP 1': ...")` rather than scoping to the active phase (or disambiguating by active phase).

3. **`crates/backend_core/tests/git_safety.rs:212-215`** — `test defect`
   - **Trigger:** `fetch_repo_with_auth_does_not_double_retry_auth_failure` asserts `observed <= 1` instead of `observed == 1`.
   - **Effect:** If the fetch failed before contacting the mock HTTP server (`observed == 0`), the test would still pass vacuously without verifying that a single 401 request occurred and the retry was suppressed.

4. **`crates/backend_core/src/workflow/assist.rs:915`** — `old bug`
   - **Trigger:** User modifies a legitimate workspace file whose path contains `.tmp.` (e.g., `src/foo.tmp.rs`) and runs scope inference.
   - **Effect:** `infer_scope_from_git_status` skips the file via `norm.contains(".tmp.")` (sibling of the `.tmp.` substring bug fixed in `git_sync/mod.rs:610-622`), excluding legitimate workspace files from scope inference.

### Traced and not checked
- **Traced in full:** All 19 changed code and test files across `git_sync`, `ingestion`, `mcp`, `models/registry`, `models/timer`, `planning`, `storage/compat`, `storage/mod`, `storage/reconcile`, `workflow/assist`, `workflow/lifecycle`, `workflow/metrics`, `workflow/timer`, `.gitignore`, and the four integration test suites; checked for regressions, boundary/state handling, siblings, test strength, and sensitive data.
- **Not checked:** Windows-specific path behavior on an actual Windows host (verified by inspection only); real HTTPS remote 401/403 libgit2 credential flows (no live HTTPS server); UI layout (no UI files changed in this range).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step compliance (Phase 30: STEP 48A–48F)
- **Deferrals / Amendments:** None. All 6 steps (`STEP 48A`–`STEP 48F`, `TASK-0143`–`TASK-0148`) executed within `ALLOWED_FILES`, satisfied all `Contract & Behavior`, `Must still work`, `Drops`, and `Tests` requirements, and pass `cargo test --workspace`.
- **Unmet contract items / unrequested changes:** None.

### Finding origins & tracker items
| # | Location | Class | Origin | Filed | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | `crates/backend_core/src/git_sync/mod.rs:1532-1534` | `new defect` | `plan` | `BUG-0044` (`medium`, pending) | STEP 48A explicitly prescribed unscoped `CheckoutBuilder::default().force().remove_untracked(false)`, which clobbers unrelated unstaged edits to tracked files on rollback. |
| 2 | `crates/backend_core/src/mcp/mod.rs:2669-2691` | `new defect` | `plan` | `BUG-0045` (`medium`, pending) | STEP 48D scoped `import_plan` per phase while leaving `item_id_from_orrery_step` scanning `index.all_items()` across all phases. |
| 3 | `crates/backend_core/tests/git_safety.rs:212-215` | `test defect` | `coder` | `BUG-0046` (`low`, pending) | Asserted `observed <= 1` instead of `observed == 1`, allowing `observed == 0` to pass vacuously. |
| 4 | `crates/backend_core/src/workflow/assist.rs:915` | `old bug` | `pre-existing` | `BUG-0047` (`low`, pending) | Untouched sibling of the `.tmp.` substring bug fixed in `git_sync/mod.rs`. |

### `Advances:` items ready to close (pending user approval)
- `BUG-0039` (STEP 48A — merge rollback implemented; residual tracked-file edit clobbering tracked in `BUG-0044`)
- `BUG-0024` (STEP 48B — reconcile/metrics resilience and non-finite pace guard)
- `BUG-0025` (STEP 48C — `compat::unknown_keys` default-field fix, per-tier max schema, no downgrade on write, `compat::migrate` removed)
- `BUG-0026` (STEP 48D — `parse_roadmap` hardening and per-phase `import_plan` `source_ref`; MCP lookup follow-up tracked in `BUG-0045`)
- `TASK-0093` (STEP 48D — skip malformed `item.toml` in `source_ref` scans)
- `BUG-0030` (STEP 48E — `predict_defaults` shared index, saturating timer minutes, single timer write in `start_work_item`, `count_phase_items`/`suggest_next_stage` fixes)
- `BUG-0032` (STEP 48F — shared path normalization, `is_temp_atomic_path`, auth retry guard, ingestion hygiene, `.gitignore` cleanup; sibling tracked in `BUG-0047`)

## Handoff

- **Verdict:** PASS WITH FINDINGS (all 6 steps 48A–48F landed cleanly with 0 deferrals/amendments and green workspace tests; 4 follow-up findings filed as pending).
- **Medium priority (schedule in next bug-fix phase):**
  - `BUG-0044`: `rollback_merge_checkout` unscoped `checkout.force()` clobbers unrelated unstaged tracked-file edits on merge-pull rollback (`git_sync/mod.rs:1532-1534`).
  - `BUG-0045`: MCP `item_id_from_orrery_step` scans all phases and errors when two phases reuse the same `source_ref` (`mcp/mod.rs:2669-2691`).
- **Low priority:**
  - `BUG-0046`: `fetch_repo_with_auth_does_not_double_retry_auth_failure` asserts `observed <= 1` instead of `== 1` (`git_safety.rs:212-215`).
  - `BUG-0047`: `infer_scope_from_git_status` still uses `norm.contains(".tmp.")` instead of `is_temp_atomic_path` (`workflow/assist.rs:915`).
- **Deferred steps to re-split:** None.
- **User decisions:** Confirm closing `BUG-0039`, `BUG-0024`, `BUG-0025`, `BUG-0026`, `TASK-0093`, `BUG-0030`, and `BUG-0032` (with `BUG-0044`–`BUG-0047` tracking the residual/follow-up issues).
