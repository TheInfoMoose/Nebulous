## Problem Description
Location: `backend_core` — `crates/backend_core/src/git_sync/mod.rs:1400-1415`
Impact: Pre-existing (`old bug`, `pre-existing`, outside `STEP 57B`'s `FORBIDDEN_SCOPE`): `pull_repo_with_auth`'s fast-forward path updates `refs/heads/{head_branch}` via unconditional `r.set_target(fetch_commit.id(), ...)` instead of `advance_head_cas`, so a concurrent commit on that branch between fetch and ref update can be silently overwritten, and a ref-update failure after `checkout_tree` leaves the working tree on `remote_tree` without rollback.
Fix: Replace `r.set_target`/`repo.reference` with `advance_head_cas(&repo, Some(refname.as_str()), local_commit_opt.as_ref().map(git2::Commit::id), fetch_commit.id(), "Fast-Forward pull")` and roll back `checkout_tree` on failure (`crates/backend_core/src/git_sync/mod.rs`, 1 file).
Rationale: Pre-existing low-severity concurrency hardening sibling explicitly excluded by `STEP 57B`'s `FORBIDDEN_SCOPE`; does not affect Phase 39 correctness or block `v0.2.0`.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
