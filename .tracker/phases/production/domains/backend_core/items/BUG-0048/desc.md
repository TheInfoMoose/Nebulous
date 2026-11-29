## Problem Description
Phase 31 review (Finding 1): crates/backend_core/src/mcp/mod.rs:2835-2845 (mcp_auth_request) and its sibling crates/backend_core/src/git_sync/mod.rs:1739-1749 check Path::new(raw).exists() against the process CWD. Any valid vault account name (e.g. 'docs', 'src', 'scripts', 'work') that happens to match a file or directory in CWD is falsely rejected as a filesystem path, and Path::new(raw).exists() is probed before validate_credential_account_name(raw). Validate account syntax strictly (or only reject path-like separators/extensions) without probing process CWD.

## Reproduction Steps
1. Inspect `crates/backend_core`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/backend_core`
