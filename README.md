<div align="center">

<a href="https://sidworks.nl"><img src=".github/assets/readme/sidworks-logo.png" alt="Sidworks" width="72"></a>

# Shopware 6 Toolbox

**Your Shopware project, connected in OpenIDEA.**

Follow routes, find services, complete snippets and extend Twig blocks.<br>
Shopware and Symfony knowledge, right where you write code.

[![Build](https://github.com/sidworks-dev/openidea-plugin-shopware6/actions/workflows/ci.yml/badge.svg)](https://github.com/sidworks-dev/openidea-plugin-shopware6/actions/workflows/ci.yml)
[![OpenIDEA](https://img.shields.io/badge/OpenIDEA-0.1.57%2B-7c3aed?labelColor=24292f)](#requirements)
[![Shopware](https://img.shields.io/badge/Shopware-6-7c3aed?labelColor=24292f)](#what-you-get)
[![Releases](https://img.shields.io/badge/Releases-download-7c3aed?labelColor=24292f)](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases)

[Why](#why-this-toolbox) · [Features](#what-you-get) · [Install](#install) · [Use](#everyday-use) · [Updates](#updates) · [Build](#building-from-source)

</div>

<br>

## Why this toolbox?

A Shopware project connects PHP classes to services, routes, Twig templates, snippets and Administration components. Following those connections by hand takes you out of the code you are working on.

This toolbox brings that framework knowledge into [OpenIDEA](https://github.com/l0ng-ai/openidea), using [Shopware Language Server](https://github.com/shopware/shopware-lsp), the same engine used by the current PhpStorm Toolbox integration. Analysis runs locally and follows your project's files.

## What you get

- **Find the source.** Jump from routes, snippet keys, services and template references to their definitions.
- **Complete the framework.** Shopware and Symfony completion, hover, references and diagnostics alongside OpenIDEA's language support.
- **Browse your project.** Search routes, locate a service, inspect extensions and look through Storefront or Administration snippets from Find Action.
- **Create the next file.** Generate plugin skeletons, migrations, scheduled tasks, Administration components, CMS blocks, Symfony commands and more from the server's scaffold catalog.
- **Extend a Twig block.** Pick the destination plugin and let the server create the Storefront override.
- **See the changes first.** Generated files open in native diff tabs; applying the code action gives you one undo step for the whole change.
- **Less repetitive typing.** PHP, Twig, Administration JavaScript and XML live templates, all with `sw-` prefixes.
- **Keep your settings.** Setup extends existing language definitions and keeps a backup for removal.

This first release is a working preview. The visual DAL entity designer and several PhpStorm-specific dialogs are follow-up work. See the [feature comparison](docs/research.md) and [validation notes](docs/validation.md) for the exact coverage.

## Install

**Download the setup bundle** from the latest [release](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases/latest), then extract it. The same bundle works on macOS, Linux and Windows; Rust is only needed when building from source.

From the extracted folder, run:

```sh
python3 scripts/setup.py install
```

On Windows, use `py -3` if `python3` is not available.

Then:

1. Restart OpenIDEA.
2. Open **Settings → Plugins → Install Plugin from Package File…** and select the `.oiplugin` in the bundle's `dist` folder.
3. Review its project and language-server permissions.
4. Open and trust your Shopware project, open a PHP or Twig file, and let the initial index finish.

Setup downloads the pinned Shopware LSP executable for your platform and verifies its checksum. It adds the server to OpenIDEA's language definitions, which is currently required to connect a plugin to built-in PHP and Twig support. The local package is unsigned; OpenIDEA shows that status when installing.

Already have Shopware LSP installed? Use `python3 scripts/setup.py install --server /absolute/path/to/shopware-lsp`. Portable profiles, existing language settings and removal are covered in the [setup guide](docs/setup.md).

## Everyday use

| You want to… | Do this |
| --- | --- |
| Find a route, service, snippet or extension | Open Find Action (`⌘⇧A` / `Ctrl+Shift+A`) and search **Shopware:** |
| Generate a file | Open a project file, press **Alt+Enter**, choose **Shopware: New File…** |
| Extend a Storefront block | Put the caret on its `{% block ... %}` declaration, press **Alt+Enter**, choose **Extend block…** |
| Expand a live template | Type `sw-` in PHP, Twig, JavaScript or XML and use completion/Tab |
| Check the connection | Run **Shopware: Server Status and Capabilities** |

Your project's `.config/shopware/lsp.yaml` controls Shopware LSP. Base language support, debugging and terminal tools remain part of OpenIDEA. The default framework profile works alongside a PHP server such as Intelephense.

## Updates

Each [release](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases) includes the plugin, a setup bundle, checksums and readable release notes from [CHANGELOG.md](CHANGELOG.md). The plugin's **What's New** shows the same changelog.

Install the new `.oiplugin` through OpenIDEA. When a release changes the language adapter or server version, run the old bundle's `scripts/setup.py uninstall`, then run setup from the new bundle and restart OpenIDEA. Original language settings are restored on removal. The toolbox is not listed in the marketplace yet, so updates are installed manually.

## Requirements

- OpenIDEA **0.1.57+**, with plugin API **1.20**.
- **Python 3.11+** for setup.
- macOS on Apple Silicon or Intel, Linux arm64/x64, or Windows x64, matching the upstream Shopware LSP binaries.
- A Shopware 6 or Symfony project. Install its normal dependencies for complete application analysis.

## Building from source

```sh
git clone https://github.com/sidworks-dev/openidea-plugin-shopware6.git
cd openidea-plugin-shopware6
python3 scripts/build.py
```

Rust via rustup is required; the repository pins the toolchain and WebAssembly target. The build creates the `.oiplugin`, setup bundle and `SHA256SUMS` in `dist`. [GitHub Actions](https://github.com/sidworks-dev/openidea-plugin-shopware6/actions) builds them on every push to `main` and pull request.

To release, commit your notes under **Unreleased** in [CHANGELOG.md](CHANGELOG.md) and run:

```sh
python3 scripts/release.py 0.2.0 --dry-run
python3 scripts/release.py 0.2.0
```

The helper updates versions, commits, tags and pushes. GitHub Actions checks the code, builds the downloads and publishes the release with its changelog notes. See the [release guide](docs/releases.md) and [development checks](docs/development.md).

## Credits

Built with ❤️ by [Sidworks](https://sidworks.nl).

Powered by [OpenIDEA](https://github.com/l0ng-ai/openidea) and [Shopware Language Server](https://github.com/shopware/shopware-lsp). An independent Sidworks project, licensed under [MIT](LICENSE); upstream licenses are listed in [NOTICE](NOTICE).
