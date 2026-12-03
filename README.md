# Shopware 6 Toolbox for OpenIDEA

Shopware 6 and Symfony tooling for [OpenIDEA](https://github.com/l0ng-ai/openidea), using the same [Shopware Language Server](https://github.com/shopware/shopware-lsp) as the current PhpStorm Toolbox integration.

This is an independent Sidworks plugin. The first release is a working preview, with a Rust WebAssembly component, live templates, a reversible language-server installer, and an installable `.oiplugin` build. It is not listed in the OpenIDEA marketplace.

## Features

- Shopware/Symfony completion, navigation, references, diagnostics, hover, code actions and other standard LSP features supported by the host and server.
- Find Action commands to browse routes, locate services, browse Storefront/Administration snippets and extensions, check the integration, and rebuild the index.
- **New File…** code action driven by the server's scaffold catalog: plugin skeletons, configuration, migrations, scheduled tasks, Administration components/modules, CMS blocks/elements, apps, Symfony controllers/commands/tests and service configuration.
- **Extend block…** code action on Storefront Twig block declarations.
- Native diff previews before generation, then atomic file creation/edits with one undo step. Existing files are never silently overwritten.
- PHP, Twig, Administration JavaScript and XML live templates, with `sw-` prefixes.

See [research and the feature comparison](docs/research.md) for what is implemented and what remains specific to PhpStorm.

## Install from source

Requires **OpenIDEA 0.1.57 or newer with plugin API 1.20**, **Python 3.11+**, and Rust via [rustup](https://rustup.rs). `rust-toolchain.toml` pins Rust 1.94 and the WASI component target. PHP, Composer, Node and Go are not required to build this editor plugin. A real Shopware project's own dependencies are needed for complete application analysis.

```sh
git clone https://github.com/sidworks-dev/openidea-plugin-shopware6.git
cd openidea-plugin-shopware6
python3 scripts/build.py
python3 scripts/setup.py install
```

Then:

1. Restart OpenIDEA so it reads the updated language definitions.
2. Go to **Settings → Plugins → Install Plugin from Package File…**, and choose `dist/sidworks.shopware6-0.1.0.oiplugin`. The local package is unsigned; OpenIDEA shows that status when installing.
3. Review the plugin's `project.read` and `lsp:shopware-lsp` permissions in OpenIDEA.
4. Open and trust a Shopware/Symfony project, then open a PHP, Twig, XML or other supported file. Allow the initial index to finish.
5. Run **Shopware: Server Status and Capabilities** through Find Action (`⌘⇧A` / `Ctrl+Shift+A`).

The installer downloads **Shopware LSP 0.3.61**, verifies the archive against the SHA-256 digest pinned in this repository, and installs the binary in a versioned cache. Supported upstream binaries: macOS arm64/x64, Linux arm64/x64, Windows x64. These are upstream preview builds; system/CPU requirements follow Shopware LSP.

Use an existing or remote-machine executable instead:

```sh
python3 scripts/setup.py install --server /absolute/path/to/shopware-lsp
```

No files in your Shopware project are changed during setup.

## Why there is a setup script

OpenIDEA's current plugin API allows adding new languages, but does not let a plugin attach a language server to existing built-in languages. Declaring a second PHP/Twig language would be ignored by the host.

The installer adds a `shopware-lsp` server entry to user language definitions for PHP, Twig, XML, YAML, JSON, HTML, JavaScript/JSX, TypeScript/TSX, Vue, SCSS, dotenv and Dockerfile. Existing definitions are extended; when absent, it starts from the complete OpenIDEA 0.1.57 definition, preserving syntax highlighting, other language servers, formatters and the PHP debugger.

Original bytes are backed up in `shopware6-language-setup.json` in OpenIDEA's configuration directory. Installation is idempotent. Setup and removal refuse to overwrite definitions edited after installation. Keep the backup until removal. User overrides replace built-in definitions, so after an OpenIDEA upgrade uninstall/reinstall to refresh these snapshots when this repository updates its compatibility files.

The default `framework` presentation adds Shopware/Symfony intelligence alongside your existing base language servers. Install PHP support such as Intelephense through OpenIDEA for generic PHP completion. To let Shopware LSP provide its full PHP presentation instead, uninstall first and reinstall with `--profile full`; configure other PHP servers to avoid duplicate results.

Servers start only below a project marker. Shopware LSP then verifies Composer/app/Symfony metadata and declines unsupported projects. The language adapter is global; unrelated Composer projects may initialize an inactive server. A committed `.config/shopware/lsp.yaml` can explicitly opt a project in. Do not opt unrelated projects in globally.

## Usage

**Browse:** use Find Action and search `Shopware:`. Results open the source definition. Service lookup accepts an exact service ID or fully qualified PHP class. Snippet searches show translation values; route searches show paths and controllers.

**Generate:** open a supported file in the project, press **Alt+Enter**, and select **Shopware: New File…**. Choose a scaffold, an existing absolute target directory, a name, and its options. For a plugin skeleton choose its parent directory (for example `custom/plugins`). For other scaffolds choose the appropriate existing source directory. Review the diff tabs and confirm to apply the entire native code action. Cancelling leaves the project unchanged. This first version exposes generation through editor code actions rather than a project-tree wizard.

**Extend a Twig block:** place the caret on a `{% block ... %}` declaration in `Resources/views/storefront/…`, press **Alt+Enter**, select **Shopware: Extend block…**, choose the destination plugin, and review the diff. The server owns template inheritance and paths.

**Live templates:** type a `sw-` prefix in PHP, Twig, JavaScript or XML, and use completion/Tab. Templates also appear in OpenIDEA's Live Templates settings. PHP method templates belong inside the relevant class; import the referenced Shopware/Symfony types as usual.

**Configuration:** Shopware's committed `.config/shopware/lsp.yaml` remains authoritative. See [upstream configuration documentation](https://github.com/shopware/shopware-lsp/blob/main/docs/reference.md#project-configuration). This plugin does not create that file or execute `bin/console`.

## Diagnose or remove

```sh
python3 scripts/setup.py doctor
python3 scripts/setup.py uninstall
```

Restart OpenIDEA after removal and remove the plugin in Settings → Plugins. The verified binary cache is retained and can be deleted separately after it is no longer in use.

For a portable installation or a test profile, pass the **exact configuration directory**:

```sh
python3 scripts/setup.py install --config-dir /path/to/ai.l0ng.openidea
python3 scripts/setup.py doctor --config-dir /path/to/ai.l0ng.openidea
python3 scripts/setup.py uninstall --config-dir /path/to/ai.l0ng.openidea
```

The default respects `OPENIDEA_CONFIG_DIR` (OpenIDEA appends `ai.l0ng.openidea` to that environment variable), then the OS configuration location. Portable `openidea.properties` files are not automatically discovered; use `--config-dir`. For remote development run setup on the machine that starts the server and use an executable path accessible there; the initial validation here covers local development.

If the server is not running, check setup with `doctor`, restart OpenIDEA, open a project file and check **Languages & Frameworks → Language Servers**. An executable download does not start a server by itself. Unsupported projects remain inactive. Inspect OpenIDEA's logs if indexing fails.

## Development and verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 -m unittest discover -s tests -v
python3 scripts/build.py
python3 scripts/smoke_lsp.py --server /absolute/path/to/shopware-lsp
```

The smoke test copies the fixture to a temporary directory, runs the actual LSP over stdio, and verifies project detection, the integration catalog, snippets, routes, services, extensions, Twig completion/navigation, and scaffold/block override previews. It never uses an application database or executes Shopware PHP.

For official package validation, install the `openidea-plugin` tool matching OpenIDEA 0.1.57 and run `python3 scripts/build.py --check` or `openidea-plugin check dist/sidworks.shopware6-0.1.0.oiplugin`. CI verifies the pinned official Linux CLI, runs these checks, tests the real upstream server, and uploads an unsigned package as a workflow artifact. No marketplace publishing or automatic release is configured.

## Current limits

- No visual DAL entity designer or new-project wizard yet. Entity-schema workflows are excluded from the scaffold picker.
- The adapter advertises no server-issued **client commands**. Standard edits and server commands remain available; custom command-backed presentations such as Administration override dialogs, snippet extraction dialogs and block comparison are withheld by the server. The plugin's own Twig override action uses the direct server API.
- Server edits with document versions, destructive file operations or overwrite/skip semantics are rejected. The current SDK's file actions cannot carry expected server document versions. Close an open destination template and retry an override if a versioned edit is rejected.
- Native mock tests, actual protocol tests and the official package validator cover this release. A full desktop interaction test against a real Shopware installation is still needed; validation does not establish feature-for-feature PhpStorm parity or remote-development parity.

MIT for this project; see [NOTICE](NOTICE) and `compat/` for upstream licenses.
