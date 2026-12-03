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

The **Release** workflow runs the same checks as regular builds: version consistency, formatting, Clippy, Rust/Python tests, official OpenIDEA package validation, and the real Shopware LSP smoke test. Publication starts only after all checks pass. The publishing job uses GitHub's scoped repository token to upload releases and the repository secret `OPENIDEA_PLUGIN_SIGNING_KEY` to sign them. Signing runs only after successful checks in the release job, never in pull-request validation.

## Published files

| File | Purpose |
| --- | --- |
| `sidworks.shopware6-x.y.z.oiplugin` | Signed universal WebAssembly package for the marketplace |
| `sidworks.shopware6-x.y.z-manual.oiplugin` | Unsigned package for direct installation with the normal permission prompt |
| `shopware6-openidea-x.y.z-setup.zip` | Plugin package, Python setup script, compatibility definitions, licenses and documentation; users do not need Rust |
| `SHA256SUMS` | SHA-256 checksums for all three downloads |

GitHub release notes come directly from that version's changelog section. OpenIDEA's plugin **What's New** reads the packaged changelog. Source archives are attached by GitHub itself. The release job signs the marketplace package with the Sidworks Ed25519 key and verifies it against `marketplace/sidworks.pub` using the official OpenIDEA indexer. From 0.2.4, it preserves a separate unsigned manual installer and includes only that installer in the setup bundle. All three downloads receive checksums. Regular CI artifacts remain unsigned.

OpenIDEA refuses signed packages whose publisher is absent from its marketplace index, even when the signature itself is valid. Until registry approval, direct installation uses the manual package. After approval, the signed package supports marketplace installation and updates.

Every push to `main` and every pull request also builds these files and uploads them as a **shopware6-openidea** workflow artifact for 14 days. Development artifacts do not create releases or change the changelog automatically.

## Retry or inspect

Run the Release workflow manually with an existing version tag to retry a failed build or publication. A successful existing release is left unchanged; it is never overwritten by a rerun.

```sh
python3 scripts/release.py --check
python3 scripts/release.py --notes v0.1.0
```

Do not move a published tag. Fix the issue in a new version and include its notes in the changelog.

## Community marketplace

The [official registry](https://github.com/l0ng-ai/openidea-plugins) lists publishers and signed releases. The Sidworks public key is committed in `marketplace/sidworks.pub`; the private key stays outside the repository and is stored as the repository signing secret. Keep a private backup before rotating or replacing it. Never commit the seed or put it in a release archive.

For the first submission, add `publishers/sidworks.toml` (name, public key and authorized GitHub owner) and `plugins/sidworks.shopware6.toml` (source repository, release package URL and SHA-256) in a registry pull request. Future versions append a `[[versions]]` entry with the new signed package URL and checksum. Use the checksum from the published release, not its unsigned CI artifact. A maintainer reviews new publishers/plugins and merges updates before marketplace distribution.

The plugin requires the separately installed Shopware LSP adapter; keep this prerequisite visible in the README and marketplace submission.
