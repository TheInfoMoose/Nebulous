## Problem Description
Imported from roadmap step `STEP 51C`: Harden CI/release workflows and deny.toml: SHA-pin GitHub Actions, add permissions: contents: read and --locked, enforce cargo deny check advisories bans licenses sources, and package only docs/USAGE.md and docs/ARCHITECTURE.md (TASK-0112 part 1 / AUD-16)
- Step ID: `STEP 51C`
- Command: `/goal`
- Roadmap order: 3
- Target files:
  - `.github/workflows/ci.yml`
  - `.github/workflows/release.yml`
  - `deny.toml`

## Reproduction Steps
1. Inspect `.tracker`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.tracker`
