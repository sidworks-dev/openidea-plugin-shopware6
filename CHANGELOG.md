# Changelog

All notable changes to Shopware 6 Toolbox for OpenIDEA. Newest first; GitHub releases and the plugin's What's New use these notes.

## [Unreleased]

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
