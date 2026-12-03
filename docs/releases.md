# Releases

This repository follows the Sidworks flow used by [SidTree](https://github.com/sidworks-dev/sidtree): keep readable notes in `CHANGELOG.md`, tag a version, and let GitHub Actions build and publish it.

## Publish a version

1. Add changes under `## [Unreleased]` in `CHANGELOG.md` and commit them to `main`. You can also write a dated `## [x.y.z]` section in advance.
2. Preview the release:

   ```sh
   python3 scripts/release.py 0.2.0 --dry-run
   ```

3. From a clean `main` branch, release:

   ```sh
   python3 scripts/release.py 0.2.0
   ```

The helper promotes Unreleased notes when needed, synchronizes `VERSION`, `plugin.toml`, `Cargo.toml` and `Cargo.lock`, commits version changes, creates an annotated `v0.2.0` tag, and atomically pushes `main` and the tag. Existing versions cannot be replaced. A version such as `0.2.0-rc.1` creates a GitHub pre-release.

The **Release** workflow runs the same checks as regular builds: version consistency, formatting, Clippy, Rust/Python tests, official OpenIDEA package validation, and the real Shopware LSP smoke test. Publication starts only after all checks pass. No extra repository secret is needed; the publishing job uses GitHub's scoped repository token.

## Published files

| File | Purpose |
| --- | --- |
| `sidworks.shopware6-x.y.z.oiplugin` | Universal WebAssembly plugin package for OpenIDEA |
| `shopware6-openidea-x.y.z-setup.zip` | Plugin package, Python setup script, compatibility definitions, licenses and documentation; users do not need Rust |
| `SHA256SUMS` | SHA-256 checksums for both downloads |

GitHub release notes come directly from that version's changelog section. OpenIDEA's plugin **What's New** reads the packaged changelog. Source archives are attached by GitHub itself. The plugin is unsigned until a publisher key and marketplace identity are configured separately.

Every push to `main` and every pull request also builds these files and uploads them as a **shopware6-openidea** workflow artifact for 14 days. Development artifacts do not create releases or change the changelog automatically.

## Retry or inspect

Run the Release workflow manually with an existing version tag to retry a failed build or publication. A successful existing release is left unchanged; it is never overwritten by a rerun.

```sh
python3 scripts/release.py --check
python3 scripts/release.py --notes v0.1.0
```

Do not move a published tag. Fix the issue in a new version and include its notes in the changelog.
