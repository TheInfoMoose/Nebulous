## Problem Description
Phase 33 review finding (old bug, origin: pre-existing). In crates/backend_core/src/mcp/mod.rs:2205-2239, the dry_run: true branch (default) does not validate an explicitly supplied item_id via storage.load_item_detail_by_id, returning Ok with would_record_regression_on for nonexistent items even though dry_run: false fails with isError: true.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
