# Development

The Shopware Platform UI is mapped in [gui.md](gui.md). Run its dependency-free form tests with `node --test tests/scaffold.test.mjs` (Node 20+), alongside the Rust and Python checks. The JavaScript only collects form values; Rust owns project/session validation and generation requests.

The component is Rust compiled to `wasm32-wasip2`. OpenIDEA's Rust SDK is pinned to a release revision and dependencies are locked. Python tooling uses only the standard library.

```sh
python3 scripts/release.py --check
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 -m unittest discover -s tests -v
python3 scripts/build.py
python3 scripts/smoke_lsp.py --server /absolute/path/to/shopware-lsp
```

With the official `openidea-plugin` CLI installed, `python3 scripts/build.py --check` also validates the final package. CI verifies the pinned official Linux CLI before executing it.

The smoke test copies the fixture to a temporary directory, runs the actual LSP over stdio, and verifies project detection, the integration catalog, snippets, routes, services, extensions, Twig completion/navigation, parent-block choices, template generation/search, translation creation, Administration module/component files and non-writing previews. It does not need a database or execute Shopware PHP.

SDK-host tests cover missing invocation context, multiple projects, unsaved/CRLF templates, cancellation, stale sources, module composition, translation ranges, project-scoped completion and optional console permissions. Console command tests check argument vectors; they never execute PHP or DDEV. Use the [acceptance checklist](testing.md) for application and build checks and [validation notes](validation.md) for the actual desktop checks performed.

FileAction resolution has a restricted prompt context in OpenIDEA: pickers, single-line inputs and confirmation work there, but opening diff tabs requires a command or event invocation. Keep direct action review to a file summary. Commands can open full previews and prepare a native FileAction for subsequent application. Preserve regression coverage for both paths; SDK mocks alone do not enforce every desktop invocation restriction.

The setup bundle contains the plugin package, the setup script, compatibility definitions, licenses and documentation. No Rust toolchain is required to use it. Both downloads receive SHA-256 checksums. Read [releases.md](releases.md) for the version and changelog workflow.

The [research](research.md) records the host constraints and feature boundaries. Server-provided edits are translated into native FileActions; keep resource operations confined, reject document versions the SDK cannot represent, and preserve atomic application and undo.
