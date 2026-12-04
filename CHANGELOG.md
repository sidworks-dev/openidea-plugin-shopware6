# Changelog

All notable changes to Shopware 6 OpenIDEA Plugin. Newest first; GitHub releases and the plugin's What's New use these notes.

## [Unreleased]

## [0.3.0] - 2026-12-04

### Added

- One Shopware tool window with Generate, Twig, Translations, Project and Development sections, including the official PhpStorm generator category order: Plugin, PHP, App, Administration and Symfony. Generators retain the server catalog labels and descriptions.
- A single theme-aware scaffold form with target-directory browsing, name and generator options, inline validation and Administration component mode handling. Generated changes keep the existing preview and atomic undo flow.
- Original Shopware GUI and plugin icons, with attribution; icons on commands, the tool window, generator entries and toolbar.
- One Shopware context submenu, divided into generation, Twig, translation, project and development entry points. The central Shopware status-bar menu uses native headers and separator lines. Tools-menu and toolbar shortcuts open the same tool window; unrelated projects do not show Shopware tooling.

### Notes

- OpenIDEA API 1.20 does not expose nested entries inside its existing New menu. The context menu opens categorized forms or section pickers; the tool window provides the full category/generator hierarchy. Context separators are not exposed by the plugin API; the central status-bar menu supplies real native separators.

## [0.2.4] - 2026-12-03

### Fixed

- Provide a dedicated unsigned `-manual.oiplugin` installer for direct installation while the Sidworks marketplace registration is awaiting approval. This avoids OpenIDEA refusing a signed package from an unknown publisher.
- Include only the manual installer in the setup bundle and point setup instructions to it. Keep the separately signed package for marketplace distribution.
- Validate that release signing preserves the manual installer and that the setup bundle contains the correct package.

## [0.2.3] - 2026-12-03

### Added

- Sign published plugin packages as Sidworks with Ed25519 and verify the signature against the committed publisher public key before release.
- Prepare the community marketplace submission and document the plugin's capabilities and external language-server setup.

### Changed

- Keep project examples generic in release notes and validation documentation.

## [0.2.2] - 2026-12-03

### Fixed

- Show Shopware menus immediately in installed Shopware projects when no editor is open. Per-window workspace markers recognize both split and monolithic Shopware installations without waiting for a language server or editor-focus event.
- Refresh metadata-based menu visibility after project actions and file closure. Unrelated projects remain excluded.

## [0.2.1] - 2026-12-03

### Fixed

- Stop opening diff tabs during Alt+Enter resolution, where OpenIDEA permits only its limited action prompts. This fixes “can only ask the user from a command or event”.
- Hide Shopware context menus, code actions and snippet completion outside Shopware projects, plugins and apps. Detect metadata per document/project and refresh menu context on project/editor changes.

### Changed

- Add New File and New Administration Module commands to the Shopware editor/project-tree menu. Review generated files in diff tabs, then apply the prepared scaffold with Alt+Enter as one native transaction.
- Replace globally visible New File templates and declarative snippets with project-scoped actions and completion, including `sw-changelog` for Markdown.
- Keep historical block comparisons in the command menu, where OpenIDEA supports opening diff tabs.
- Event access is required to keep project-specific menu visibility current.

## [0.2.0] - 2026-12-03

### Added

- Shopware editor context menu, Tools picker and 17 Find Action commands for everyday development.
- Select and override multiple parent Twig blocks, including in an empty template containing only `sw_extends`; uses unsaved source and preserves line endings.
- Choose, add, find and open parent Twig templates; compare historical and current upstream versions of versioned core blocks.
- Insert indexed translations, or extract template text and complete JavaScript string literals into locale JSON files in one reviewed action. Existing translations require confirmation.
- Dedicated New Administration Module action: module registration, index component, Twig/SCSS assets, locale registration, navigation and main.js import, generated together with one undo step.
- Administration Twig block overrides alongside Storefront overrides.
- DDEV-aware console tasks for plugin discovery, cache clearing, theme compilation, indexes, routes and services, with custom commands and argument prompts.
- Read-only project overview with installed Shopware versions, dependency/configuration checks and language-server status.
- Native New File templates for system configuration, Storefront overrides and changelog entries.
- Feature coverage comparison against the official Shopware documentation and a practical acceptance checklist.

### Fixed

- Resolve the project from the action's document, fixing “Open a project first” when OpenIDEA resolves an action without an invoking window or when multiple projects are open.
- Display server-side errors as useful messages before attempting to interpret generated edits.

### Changed

- Rename the product to Shopware 6 OpenIDEA Plugin; retain the plugin ID so existing installations can update.
- Editor commands require `editor.read` and `editor.write`. Console tasks use optional `process:ddev` or `process:php` permission; no console task runs during installation.

## [0.1.0] - 2026-12-03

### Added

- Shopware and Symfony code intelligence in OpenIDEA through Shopware LSP: completion, navigation, references, diagnostics and framework-aware editor actions.
- Find Action commands to browse routes, locate services, browse Storefront and Administration snippets, inspect extensions, check the server connection and rebuild the index.
- New File code action with the server's catalog of Shopware and Symfony generators, including plugin skeletons, migrations, scheduled tasks, Administration components, CMS blocks and service configuration.
- Extend block action for Storefront Twig templates, with diff previews and one undo step for generated file changes.
- PHP, Twig, Administration JavaScript and XML live templates.
- Reversible setup for 14 OpenIDEA languages, with pinned server downloads, checksum verification and backups of existing settings.
- GitHub builds, tested release packages, a setup bundle, checksums and automatic release notes from this changelog.
- Sidworks README, installation guide, integration research and validation notes.

### Notes

- Requires OpenIDEA 0.1.57 or newer with plugin API 1.20 and Python 3.11+ for setup.
- This first release is a preview. The visual DAL entity designer and some PhpStorm-specific dialogs are planned follow-up work.
