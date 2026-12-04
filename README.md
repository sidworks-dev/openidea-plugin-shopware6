<div align="center">

<a href="https://sidworks.nl"><img src=".github/assets/readme/sidworks-logo.png" alt="Sidworks" width="72"></a>

# Shopware 6 OpenIDEA Plugin

**Your Shopware project, connected in OpenIDEA.**

Follow routes, find services, complete snippets and extend Twig blocks.<br>
Shopware and Symfony knowledge, right where you write code.

[![Build](https://github.com/sidworks-dev/openidea-plugin-shopware6/actions/workflows/ci.yml/badge.svg)](https://github.com/sidworks-dev/openidea-plugin-shopware6/actions/workflows/ci.yml)
[![OpenIDEA](https://img.shields.io/badge/OpenIDEA-0.1.57%2B-7c3aed?labelColor=24292f)](#requirements)
[![Shopware](https://img.shields.io/badge/Shopware-6-7c3aed?labelColor=24292f)](#what-you-get)
[![Releases](https://img.shields.io/badge/Releases-download-7c3aed?labelColor=24292f)](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases)

[Why](#why-this-plugin) · [Features](#what-you-get) · [Install](#install) · [Use](#everyday-use) · [Updates](#updates) · [Build](#building-from-source)

</div>

<br>

## Why this plugin?

A Shopware project connects PHP classes to services, routes, Twig templates, snippets and Administration components. Following those connections by hand takes you out of the code you are working on.

This plugin brings that framework knowledge into [OpenIDEA](https://github.com/l0ng-ai/openidea), using [Shopware Language Server](https://github.com/shopware/shopware-lsp), the same engine used by the current PhpStorm Toolbox integration. Analysis runs locally and follows your project's files.

## What you get

- **Find the source.** Jump from routes, snippet keys, services and template references to their definitions.
- **Complete the framework.** Shopware and Symfony completion, hover, references and diagnostics alongside OpenIDEA's language support.
- **Browse your project.** Search routes, locate a service, inspect extensions and look through Storefront or Administration snippets from Find Action.
- **Create the next file.** Generate plugin skeletons, migrations, scheduled tasks, Administration components, CMS blocks, Symfony commands and more from the server's scaffold catalog.
- **Use one Shopware menu.** Generate, Twig, Translations, Project and Development stay together. The central status-bar menu uses native headers and separators; generators retain the PhpStorm categories, labels and Shopware artwork.
- **Work with Twig inheritance.** Choose parent templates, insert several parent blocks at once, find definitions and create Storefront or Administration overrides.
- **Build Administration modules.** Generate the module, index component, Twig/SCSS assets, translations and menu entry together.
- **Manage translations.** Insert indexed keys or extract selected text into locale files, with previews and confirmation before replacing a value.
- **Run Shopware tasks.** Clear cache, compile themes, refresh plugins and inspect routes/services in a native terminal, using DDEV when configured.
- **Inspect your environment.** See installed Shopware versions, dependency checks and the language-server connection in Project Overview.
- **Review generated files.** Use the New File command for diff tabs, then apply the prepared scaffold with Alt+Enter in one undo step. Direct Alt+Enter generators show a file summary before applying.
- **Less repetitive typing.** PHP, Twig, Administration JavaScript, XML and Markdown completion templates with `sw-` prefixes, offered only inside Shopware projects.
- **Stay in context.** Shopware menus and code actions follow the active project, including when switching between Shopware and other projects.
- **Keep your settings.** Setup extends existing language definitions and keeps a backup for removal.

This plugin is a working preview. The visual DAL entity designer and several PhpStorm-specific dialogs remain follow-up work. See the [Shopware feature comparison](docs/shopware-coverage.md), [acceptance checklist](docs/testing.md) and [validation notes](docs/validation.md) for the exact coverage.

## Install

**Download the setup bundle** from the latest [release](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases/latest), then extract it. The same bundle works on macOS, Linux and Windows; Rust is only needed when building from source.

From the extracted folder, run:

```sh
python3 scripts/setup.py install
```

On Windows, use `py -3` if `python3` is not available.

Then:

1. Restart OpenIDEA.
2. Open **Settings → Plugins → Install Plugin from Package File…** and select the `*-manual.oiplugin` in the bundle's `dist` folder.
3. Review its project, language-server and editor permissions. Console execution permissions are optional.
4. Open and trust your Shopware project, open a PHP or Twig file, and let the initial index finish.

Setup downloads the pinned Shopware LSP executable for your platform and verifies its checksum. It adds the server to OpenIDEA's language definitions, which is currently required to connect a plugin to built-in PHP and Twig support. The manual installer is unsigned and uses OpenIDEA's normal warning and permission confirmation. The separate marketplace package is signed by Sidworks and requires the publisher to be registered in OpenIDEA's marketplace.

If OpenIDEA reports **unknown publisher "sidworks"**, use the `*-manual.oiplugin` download. The [Sidworks publisher registration](https://github.com/l0ng-ai/openidea-plugins/pull/464) has been merged; refresh the marketplace index if an older IDE profile has not received it yet.

Already have Shopware LSP installed? Use `python3 scripts/setup.py install --server /absolute/path/to/shopware-lsp`. Portable profiles, existing language settings and removal are covered in the [setup guide](docs/setup.md).

## Everyday use

| You want to… | Do this |
| --- | --- |
| Find a route, service, snippet or extension | Open Find Action (`⌘⇧A` / `Ctrl+Shift+A`) and search **Shopware** |
| Open the development actions | Click **Shopware** in the status bar; actions are divided by headers and separator lines |
| Browse the generator menu | Click the Shopware toolbar icon, or **Tools → Shopware…** |
| Create a plugin, PHP file, app or Administration component | Right-click a folder → **Shopware → New File…**; templates are grouped into Plugin, PHP, App, Administration and Symfony |
| Generate a file | Open a project file, press **Alt+Enter**, choose **Shopware: New File…** |
| Generate from the project tree with full previews | Right-click a folder → **Shopware → New File…**; review, then **Alt+Enter → Apply prepared…** |
| Scaffold an Administration module | **Alt+Enter → Shopware: New Administration Module…**; target `Resources/app/administration/src` |
| Override blocks in a child template | In a file containing `sw_extends`, **Alt+Enter → Override Parent Twig Blocks…**, then select blocks |
| Extend a Storefront block | Put the caret on its `{% block ... %}` declaration, press **Alt+Enter**, choose **Extend block…** |
| Extract a translation | Select visible Twig text or a complete JavaScript string → **Alt+Enter → Extract Selection to Translation…** |
| Clear cache or compile a theme | Run **Shopware: Run Console Task…**; grant the requested PHP/DDEV permission once |
| Create configuration or boilerplate | Use **Shopware: New File…**; for changelog text, type `sw-changelog` in Markdown |
| Expand a live template | Type `sw-` in PHP, Twig, JavaScript or XML and use completion/Tab |
| Check the connection | Run **Shopware: Server Status and Capabilities** |

Your project's `.config/shopware/lsp.yaml` controls Shopware LSP. Base language support, debugging and terminal tools remain part of OpenIDEA. The default framework profile works alongside a PHP server such as Intelephense.

The **Shopware** tool window groups all workflows in one place. Under **Generate**, it shows the same category/generator hierarchy as the official PhpStorm plugin. Double-click a generator to open its form. **Create** prepares the changes for review; apply the prepared action with Alt+Enter to create all files together. OpenIDEA API 1.20 does not allow plugins to extend its existing **New** submenu, so **Shopware → New File…** opens the categorized form. Contributed context menus cannot yet contain separators; the central Shopware status-bar menu uses native headers and separator lines. See the [GUI mapping](docs/gui.md) for the exact presentation and host limits.

## Updates

Each [release](https://github.com/sidworks-dev/openidea-plugin-shopware6/releases) includes the plugin, a setup bundle, checksums and readable release notes from [CHANGELOG.md](CHANGELOG.md). The plugin's **What's New** shows the same changelog.

Install the new `*-manual.oiplugin` through OpenIDEA. When a release changes the language adapter or server version, run the old bundle's `scripts/setup.py uninstall`, then run setup from the new bundle and restart OpenIDEA. Original language settings are restored on removal. The community marketplace registration has been merged. Signed marketplace updates become available after the registry publishes its updated index. The manual installer remains available for direct installation.

## Permissions

- **`lsp:shopware-lsp`** sends framework-analysis and scaffold requests to the local Shopware Language Server. Generated changes return for review before OpenIDEA applies them. This permission is required for the framework integration.
- **`process:ddev` / `process:php`** are optional. They start the console task you select in your project, such as cache clear or theme compilation, and show its output in a terminal. They allow running project PHP code; decline them if you only want editor features.
- **`project.read`, `editor.read`, `editor.write` and `events`** read project metadata, inspect the focused document, apply confirmed edits and keep project-specific menus current.

Shopware LSP is installed separately using the setup bundle. Installing the plugin from the marketplace alone does not install its language-server adapter.

## Requirements

- OpenIDEA **0.1.57+**, with plugin API **1.20**.
- **Python 3.11+** for setup.
- macOS on Apple Silicon or Intel, Linux arm64/x64, or Windows x64, matching the upstream Shopware LSP binaries.
- A Shopware 6 project, plugin or app. Install its normal dependencies for complete application analysis. Symfony intelligence is available within those projects.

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
