# Release validation

Validated on 2026-12-03, macOS arm64, Rust 1.94.0.

| Check | Result |
| --- | --- |
| `cargo fmt --check` | Pass |
| `cargo clippy --locked --all-targets -- -D warnings` | Pass |
| `cargo test --locked` | 33 tests passed |
| `python3 -m unittest discover -s tests -v` | 24 tests passed, including versioning, changelog extraction, atomic release pushes to a local test remote and release-package checks |
| `python3 scripts/build.py` | WASI Preview 2 component and unsigned `.oiplugin` built |
| Official OpenIDEA 0.1.57 CLI, plugin API 1.20 | Folder and packaged plugin accepted |
| Default setup download into isolated configuration directory | Pinned archive downloaded, SHA-256 verified, 14 language definitions registered; doctor passed |
| Setup with a custom executable and subsequent removal | Passed in isolated configuration directory |
| Extracted release setup bundle | Checksums verified; standalone install, doctor and removal passed without Rust |
| Real Shopware LSP 0.3.61 protocol smoke test | Passed |

The official Linux x64 CLI was run in a Debian container on the macOS host. Its release-asset SHA-256 was verified before execution. It accepted 17 commands, eight menus, three file templates, one code-action provider and four snippet files. Required capabilities are project/server access and editor read/write; PHP/DDEV execution is optional.

The actual Shopware LSP test verified integration protocol 1 and its catalog of 23 scaffold definitions (22 workspace-edit generators plus the entity-schema workflow). It also verified indexed snippets, routes, services, extensions, Twig completion/navigation, parent-block choices in extends-only and unsaved child templates, parent generation, template search, translation creation, Administration module/component artifacts and non-writing previews.

New SDK-host regressions reproduce an action without invoking-window context, choose the correct document project with multiple tabs, preserve unsaved text/CRLF, test cancellation/stale source, compose a usable Administration module, insert/extract translations and check DDEV/PHP arguments and denied permission recovery. They do not execute Shopware console tasks. The 0.1.0 setup/standalone-bundle checks above remain applicable: the language adapter and server version are unchanged in 0.2.0.

The tests do not establish full desktop interaction, a production Shopware project's complete feature coverage, Windows/Linux desktop behavior, or remote-development parity. Those need acceptance testing in the corresponding environments. CI repeats source/package validation and the real server smoke test on Linux.
