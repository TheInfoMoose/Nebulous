## Problem Description
Imported from roadmap step `STEP 51D`: Harden scripts/bump-version.sh (validate staged files with release-check.sh --root before mutating repo) and scripts/install.sh (fix --prefix / and NEBULOUS_BIN_DIR skipping build) (TASK-0112 part 2 / AUD-16)
- Step ID: `STEP 51D`
- Command: `/goal`
- Roadmap order: 4
- Target files:
  - `scripts/bump-version.sh`
  - `scripts/install.sh`

## Reproduction Steps
1. Inspect `scripts`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `scripts`
