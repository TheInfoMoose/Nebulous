# scripts & release automation (`scripts`)

## Scope
Repository build, release, neutrality, and phased-workflow automation:
- `scripts/install.sh` (`--user` / `--system` / `--uninstall` release installer for `neb`)
- `scripts/bump-version.sh` & `scripts/release-check.sh` (versioned release tag, changelog, `mcpb/manifest.json`, and `server.json` checks)
- `scripts/check-neutral.sh` (neutrality ratchet check)
- `scripts/phased-step.sh`, `scripts/neon-dispatch`, `scripts/validate-step.sh` (phased workflow hooks)
- `.github/workflows/{ci.yml,security.yml,release.yml}` and `deny.toml`

## Connections
- **Invokes:** `nebulous_cli`
