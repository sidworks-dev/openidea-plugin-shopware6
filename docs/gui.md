# Shopware interface

Reference: [official PhpStorm adapter](https://github.com/shopware/shopware6-phpstorm-plugin/tree/ca3c26c94dbf6977593082e92449425fff269057), inspected 2026-12-04. Its `ShopwareScaffoldUi.kt` defines the **Shopware Platform** menu; `ShopwareScaffoldDialog.kt` defines the single generator form. This adapter follows those sources rather than claiming that a JetBrains dialog can run in OpenIDEA.

| PhpStorm surface | OpenIDEA surface |
| --- | --- |
| Shopware Platform → Plugin, PHP, App, Administration, Symfony | Generate section of the native Shopware tool window, with the same category order and generator hierarchy |
| Category submenu in New | Shopware → New File… opens the categorized generator form |
| Generator label, description and options | Same server-provided catalog metadata in the tree and form |
| Create in, Browse…, Name, optional fields | One sandboxed modal form with a native directory chooser |
| Register/extend/override component modes | Name follows the target in override mode; target/method and method-group/parameter fields follow the original applicability rules |
| Shopware GUI mark and plugin icon | Upstream SVG artwork (plugin-icon paint attributes inlined for host compatibility) on commands, tree entries, toolbar, tool window and plugin listing |
| IDE-owned typography, controls and theme | Native host chrome and icons; dialog controls use the host's theme, font, focus and status tokens |

There is one **Shopware** context submenu, divided into **New File**, **Twig**, **Translations**, **Project** and **Development** entry points. The Shopware status-bar menu presents the complete action list under native **Generate**, **Twig**, **Translations**, **Project** and **Development** headers, separated by real native separator lines (`StatusMenuEntry::Header` / `Separator`). **Tools → Shopware…** and the Shopware toolbar icon open the tool window with those same workflow groups. All context, view and toolbar declarations retain the Shopware project predicate; unrelated projects do not acquire a Shopware toolbar or tool window.

The form receives a catalog snapshot and a session identifier from Rust. Rust validates the session, invoking project, current source, target directory, generator, field types and choices before requesting a preview. The page cannot call the LSP, write files or execute code. It sends values as JSON and displays server text using text nodes. Cancel and invalid submissions do not create files. Existing diff review, fail-if-existing operations and the atomic Apply prepared action remain the write path.

## Host differences

- API 1.20 supports one level of contributed context submenus and does not expose a New-menu extension point with a project predicate. The tool window supplies the full nested category/generator structure; New File opens a categorized form instead of a second native flyout. The plugin API does not expose separator declarations inside contributed context submenus. The central status-bar menu supports native section headers and separators and uses them between every action group.
- OpenIDEA owns menu spacing, dialog title bars, selection, scaling and font rendering. The form follows those settings, including light/dark theme changes. Pixel-identical JetBrains window chrome is not claimed.
- The pinned server exposes 22 `workspace-edit` generators. Its separate entity-schema workflow still needs a dedicated entity designer and is not presented as an available file generator.
- File-action resolution cannot open the command dialog. Direct Alt+Enter actions keep native prompts; commands and tool-window entries use the unified form.

The reused icons are attributed in NOTICE and `compat/SHOPWARE-PHPSTORM-LICENSE`, both included in the installer. No additional capabilities are required.

The status menu is a per-window override refreshed by project/editor events and commands. An unrelated project removes its override. The extra Shopware Platform context submenu has been removed; the upstream name remains a reference to the PhpStorm interface, not a second OpenIDEA entry point.
