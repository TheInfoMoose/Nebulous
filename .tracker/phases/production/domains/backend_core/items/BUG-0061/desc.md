## Problem Description
crates/backend_core/src/workflow/lifecycle.rs:599-668 — close_item_and_commit decides whether to skip rollback by comparing head_after != head_before. If a concurrent external Git operation moves HEAD before git_commit_documented advances it, git_commit_documented fails in advance_head_cas or repo.commit (or earlier in write_item_manifest), yet head_after != head_before is true. close_item_and_commit then skips rollback_close_and_commit and reports 'HEAD already advanced', leaving the item Closed on disk (with previous_fixes popped when auto_append_to_desc is enabled) and the timer stopped even though the closing commit never landed on HEAD. Have git_commit_documented report whether it actually advanced HEAD (or verify head_after equals the commit created by this call) instead of comparing head_before != head_after.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
