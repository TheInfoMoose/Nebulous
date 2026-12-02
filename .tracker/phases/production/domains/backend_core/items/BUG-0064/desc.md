## Problem Description
crates/backend_core/src/git_sync/mod.rs:2214-2219 & 951-954 — git_commit_documented uses advance_head_cas only in its auto_append_to_desc branch. The else branch (auto_append_to_desc == false or item_id == None) and stage_and_commit_tracker still call repo.commit(Some('HEAD'), ...) directly, which checks only that HEAD peels to parent_commit and silently advances a newly checked-out branch pointing at the same parent commit instead of aborting on concurrent branch switch.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
