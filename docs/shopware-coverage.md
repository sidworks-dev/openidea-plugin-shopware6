# Shopware feature coverage

Compared on 2026-12-03 with the [official Shopware development-tooling guide](https://developer.shopware.com/docs/guides/development/tooling/shopware-toolbox.html), the PhpStorm adapter sources and the pinned Shopware LSP 0.3.61 binary. The JetBrains product is called Toolbox; this product is **Shopware 6 OpenIDEA Plugin**.

| Area | Available here | Remaining work |
| --- | --- | --- |
| Scaffolding | 22 catalog generators; unified Shopware menu and categorized generator tree; unified option form; previews followed by one native Apply prepared action | Editable overrides for server generator templates; native New-menu extension is unavailable in API 1.20 |
| Administration module | Dedicated action creates registration, index component, Twig/SCSS, locale JSON/registration, navigation and main.js import | Test against each project's Administration build and installed Shopware version |
| Administration extensions | Component generator supports register/extend/override; Twig block override action | Dedicated contextual method override dialog |
| Events | Subscriber generator in New File | Event-class intention with plugin selection and service registration |
| Twig inheritance | Empty-child parent-block picker, parent selection/opening, template search, standard LSP navigation | Desktop acceptance of every override layer and nearest-parent ordering |
| Twig versioning | Server edit-based quick fixes; native historical core-block comparison | Full desktop acceptance of changed/removed/deprecated blocks and inspection settings |
| Translations | Browse, insert, create and extract to selected locales; replacement confirmation | Versioned open-JSON edits need a newer SDK transaction API |
| Language intelligence | Framework completion/navigation/diagnostics through LSP; PHP/Twig/JS/XML live templates | Full desktop acceptance for DAL, configuration, flags and Administration symbols |
| Inspections | Server-owned diagnostics and edit-based quick fixes | Verify each documented inspection in the pinned binary; no blanket parity claim |
| Project setup | Reversible language setup, Project Overview, DDEV/local console tasks | Full Shopware project installer and settings UI |
| DAL designer | Server catalog identifies its separate entity-schema workflow | Dedicated schema editor and validation flow |

The upstream inspection sources include decoration contracts, Criteria use, missing snippets, Vue slot migration, app script scope/permissions, Store metadata and Twig versioning. Source availability does not prove that every diagnostic is enabled in the pinned binary or displayed identically by OpenIDEA. They remain acceptance-test items, rather than a second independently maintained inspection engine.

The module workflow composes the server's generators because its basic module scaffold references an index component without creating it. The adapter supplies the missing wiring; it does not install dependencies, run an Administration build, or change Shopware configuration.

Existing Symfony and Twig OpenIDEA plugins may contribute similar editor actions. This plugin adds an explicit **Shopware** context menu and namespaced commands. It preserves those installations; duplicate standard LSP results can be adjusted through language-server settings.

See [testing.md](testing.md) for a practical test sequence and [research.md](research.md) for the architecture and host limits.
