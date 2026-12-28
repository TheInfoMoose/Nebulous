## Problem Description
Phase 43 review findings (Origin: plan): (1) .github/workflows/release.yml:176 checks contains(github.ref_name, '-') for prerelease, but scripts/release-check.sh:19 and scripts/bump-version.sh:20 reject tags/versions containing '-' (strict ^v?[0-9]+\.[0-9]+\.[0-9]+$), making pre-release publishing unreachable; (2) .github/workflows/release.yml:182-185 publish-registry lacks if: ${{ !contains(github.ref_name, '-') }}, so enabling '-' pre-release tags would also publish pre-releases to the public MCP Registry. Fix: allow optional SemVer pre-release suffixes (-[0-9A-Za-z.-]+) in release-check.sh and bump-version.sh (with proper CHANGELOG regex escaping) and guard jobs.publish-registry with if: ${{ !contains(github.ref_name, '-') }}.

## Reproduction Steps
1. Inspect `scripts`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `scripts`
