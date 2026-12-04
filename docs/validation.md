# Release validation

## 0.3.0 interface update — 2026-12-04

The new interface uses one Shopware context submenu and tool window. Its central status-bar menu uses the SDK's native headers and separators. The generator categories, labels, component-mode behavior and icons were compared with the official PhpStorm adapter at revision `ca3c26c94dbf6977593082e92449425fff269057`.

- 52 Rust tests cover the existing workflows, category mapping, native tree data/icons, native status-menu sections, scope changes, form sessions, invalid options and target/source validation.
- 32 Python tests cover packaging/signing/setup/release checks, including the complete GUI asset set and the single context-menu root.
- Seven dependency-free Node tests cover form defaults, absent options, component applicability, stale override values and typed form submission.
- An isolated browser pass rendered all 22 generator forms, dark/light themes and a 360px-wide dialog. It exercised mode changes, restored names, submission, busy/error recovery, directory updates and cancellation without browser errors or horizontal overflow. The browser uses a mocked UI bridge and the real 0.3.61 catalog; this does not establish native event routing or filesystem application.
- The official OpenIDEA 0.1.57 CLI accepts the package and its SVG/web assets. The plugin icon retains the upstream artwork with styles inlined for the host sanitizer.

This version is not installed or reloaded into the user's running IDE at their request. Native desktop acceptance of the new form/menu is left for the user's installation. The older desktop results below remain historical checks for their stated versions.

## Previous release evidence

Validated on 2026-12-03, macOS arm64, Rust 1.94.0.

| Check | Result |
| --- | --- |
| `cargo fmt --check` | Pass |
| `cargo clippy --locked --all-targets -- -D warnings` | Pass |
| `cargo test --locked` | 40 tests passed |
| `python3 -m unittest discover -s tests -v` | 30 tests passed, including versioning, changelog extraction, atomic release pushes, signing safeguards and manual-package checks |
| `python3 scripts/build.py` | WASI Preview 2 component and unsigned `.oiplugin` built |
| Official OpenIDEA 0.1.57 CLI, plugin API 1.20 | Folder and packaged plugin accepted |
| Default setup download into isolated configuration directory | Pinned archive downloaded, SHA-256 verified, 14 language definitions registered; doctor passed |
| Setup with a custom executable and subsequent removal | Passed in isolated configuration directory |
| Extracted release setup bundle | Checksums verified; standalone install, doctor and removal passed without Rust |
| Real Shopware LSP 0.3.61 protocol smoke test | Passed |
| Sidworks release signing with the official CLI | Official indexer verified the Ed25519 signature against the committed public key. From 0.2.4, the setup bundle contains the separately validated unsigned manual installer |

Package validation and indexing do not establish that a publisher is trusted by an installed IDE. The 0.2.3 signed package was rejected during desktop installation because registry approval was still pending. The 0.2.4 release provides a separate unsigned manual package for that installation path and retains the signed marketplace package.

The official Linux x64 CLI was run in a Debian container on the macOS host. Its release-asset SHA-256 was verified before execution. It accepted 19 commands, 12 menus and one provider for code actions and completion. Global file templates and snippet contributions have been replaced with scoped generators and completion. Required capabilities are events, project/server access and editor read/write; PHP/DDEV execution is optional.

The 0.2.2 regressions verify detection of installed core files without Composer metadata or an editor, and metadata visibility refresh after project actions without an editor. The manifest also uses OpenIDEA's native per-window workspace predicates; activation has no window context and cannot initialize those flags itself. A real Shopware project's Composer metadata and installed `vendor/shopware/core/Kernel.php` were checked read-only and both identify Shopware 6.

The actual Shopware LSP test verified integration protocol 1 and its catalog of 23 scaffold definitions (22 workspace-edit generators plus the entity-schema workflow). It also verified indexed snippets, routes, services, extensions, Twig completion/navigation, parent-block choices in extends-only and unsaved child templates, parent generation, template search, translation creation, Administration module/component artifacts and non-writing previews.

SDK-host regressions reproduce an action without invoking-window context, choose the correct document project with multiple tabs, preserve unsaved text/CRLF, test cancellation/stale source, compose a usable Administration module, insert/extract translations and check DDEV/PHP arguments and denied permission recovery. The 0.2.1 regressions also cover resolution without diff tabs, prepared native actions, collisions after preview, metadata detection and suppression of actions/completion in other projects. They do not execute Shopware console tasks. The earlier setup/standalone-bundle checks above remain applicable: the language adapter and server version are unchanged in 0.2.1.

## OpenIDEA desktop checks

The 0.2.4 `-manual.oiplugin` was selected through OpenIDEA's native package chooser and installed successfully in the running IDE. The active version is 0.2.4 and its installed component matches the build. No publisher keys or marketplace settings were changed to perform the installation.

The 0.2.2 package was installed through OpenIDEA's normal package chooser and permission dialog; its installed component matches the local build. Project-tree checks in the running application passed:

- A real Shopware project with all editor tabs closed: the Shopware submenu showed New File, New Administration Module, Project Overview and Run Console Task.
- A newly created temporary Shopware fixture, in a new project window where no file had ever been opened: the Shopware submenu was present immediately.
- Switching to the Rust plugin repository with no editor tabs: the project-tree context menu contained no Shopware submenu.

The installed 0.2.1 component was checked against the local build and exercised in OpenIDEA 0.1.57 on macOS, using a separate temporary Shopware fixture window. The fixture contains synthetic vendor templates and Composer metadata, with the real Shopware LSP indexing it.

| Workflow | Observed result |
| --- | --- |
| Parent block override from an extends-only child | Alt+Enter offered the action, displayed both parent blocks, accepted a selection and showed the file summary without the previous prompt-context error |
| Apply, save and undo the parent block insertion | Generated the selected block; one editor Undo and save restored the original file exactly |
| New Administration Module command | Accepted the target, name, type, color and icon; opened seven diff previews while the destination remained empty |
| Apply prepared Administration Module | Alt+Enter offered the prepared action and created all seven files; inspected the component import, locale registrations, navigation and single main.js import; generated JSON parsed successfully |
| Project metadata changes to plain PHP | Find Action returned no Shopware commands with “Include disabled actions” unchecked, even while the server still had the earlier Shopware fixture indexed |

These are targeted desktop regression checks, not a complete GUI acceptance pass. Full multi-file Undo/Redo, every generator and translation dialog, console execution, historical version comparisons and the compiled Administration page still need the [acceptance checklist](testing.md). In particular, a generated module must be built and opened in a complete Shopware installation before claiming application-level compatibility.

The tests do not establish a production Shopware project's complete feature coverage, Windows/Linux desktop behavior or remote-development parity. CI repeats source/package validation and the real server smoke test on Linux.
