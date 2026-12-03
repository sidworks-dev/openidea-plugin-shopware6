# Research and implementation decisions

Research date: 2026-12-03. Repositories were read directly, including the host's runtime and Rust SDK, rather than assuming compatibility with JetBrains plugins.

## Sources and versions

- [OpenIDEA](https://github.com/l0ng-ai/openidea), release **v0.1.57**, revision `ceb020857a729c4d337ac8f400b4f7cf0a7d517f`; Rust SDK and language snapshots pinned to that revision. Plugin API **1.20**. Main examined at `0425004ecdb80a5de965c5bf030ccc532a1b2ff9`.
- [Shopware PhpStorm Toolbox](https://github.com/shopware/shopware6-phpstorm-plugin), main: the current implementation integrates Shopware LSP; its older design provided IntelliJ-specific indexes, templates and generators. See [the integration notes](https://github.com/shopware/shopware6-phpstorm-plugin/blob/main/doc/lsp-integration.md).
- [Shopware LSP](https://github.com/shopware/shopware-lsp), main examined at `7a35a57c4479e6ededa3cb47cd06ef91ae76a474`; binary **0.3.61** selected from the upstream preview releases and tested directly. Source main can contain features not present in the pinned binary; runtime catalogs supply the available generators.
- [Editor integration contract](https://github.com/shopware/shopware-lsp/blob/main/docs/phpstorm-integration.md), [custom requests](https://github.com/shopware/shopware-lsp/blob/main/docs/custom-commands.md), and [integration catalog source](https://github.com/shopware/shopware-lsp/blob/main/internal/integration/catalog.go).
- [OpenIDEA language configuration](https://github.com/l0ng-ai/openidea/blob/v0.1.57/docs/en/languages/adding.mdx), [plugin SDK file actions](https://github.com/l0ng-ai/openidea/blob/v0.1.57/sdk/rust/openidea-plugin/src/file_actions.rs), [plugin LSP requests](https://github.com/l0ng-ai/openidea/blob/v0.1.57/crates/ide-lsp/src/plugin_requests.rs), [packaging](https://github.com/l0ng-ai/openidea/blob/v0.1.57/docs/en/plugins/publishing/packaging.mdx).

## What transfers from PhpStorm

| Area | OpenIDEA implementation | Scope |
| --- | --- | --- |
| Shopware strings, snippets, routes, services, DAL, feature flags, theme/system config | Standard LSP requests through OpenIDEA | Server and host capability dependent |
| Twig inheritance, references and diagnostics | Standard LSP requests | Server-owned indexing and analysis |
| Administration components and repositories | Standard LSP completion/navigation | Custom client-side dialogs withheld |
| Inlays, code lenses, rename and refactoring | Standard LSP where supported | No claim that every PhpStorm surface exists |
| Routes, services, snippets, extension browsers | Rust commands with native pickers | Implemented |
| New Shopware/Symfony files | Server catalog → prompts → diff → native FileAction | All available `workspace-edit` scaffolds; 22 in tested binary |
| Extend Storefront / Administration Twig block | Server override requests → native FileAction | Implemented on declaration lines |
| Parent blocks in empty child templates | Server candidates/generation with unsaved source | Multiple-block picker, native preview and undo |
| Administration module | Compose server module and index-component generators | Locale/menu registration and entry-point import in one action |
| Completion templates | Project-scoped snippet completion provider | PHP, Twig, JS, XML and Markdown |
| DAL entity designer | Typed entity-schema workflow and dedicated UI needed | Not implemented |
| New-project installer | PhpStorm-specific project wizard | Not implemented |
| Translation insertion/extraction, core block history | Direct server requests and native editor surfaces | Implemented; unsupported versioned JSON edits rejected |
| Administration method override, event-class intention | Exact contextual client workflows needed | Not implemented; general component/subscriber generators available |
| Environment and console tasks | Native content tab and permission-gated terminal | DDEV or local PHP; explicit user-selected execution |
| Debugging, terminal, Git, base PHP/JS editing | Existing OpenIDEA functionality | Not reimplemented here |

The Go server owns framework parsing, indexing and generation. Rust supplies editor workflows and composes generated artifacts where necessary, including a complete module rather than an unresolved component reference. There is no independent workspace index or Shopware parser. See the [official documentation comparison](shopware-coverage.md).

## Host constraints that affect the design

1. **JetBrains bytecode cannot run in OpenIDEA.** Its plugin model is sandboxed WebAssembly components plus `plugin.toml`; a JVM plugin needs a new adapter, not repackaging.
2. **Existing language definitions win over plugin language contributions.** A plugin cannot add another server to the built-in PHP/Twig languages. The documented user-language override mechanism is currently the usable integration point. Setup extends existing definitions, includes full upstream defaults when necessary, and maintains byte-for-byte recovery state. Removing the plugin package alone does not remove these overrides.
3. **Multiple language servers are supported.** Shopware LSP is appended to the ordinary language servers, with a marker requirement and the `framework` presentation profile. Same-name/same-root registrations let the host manage the common server lifecycle. Shopware verifies project support itself. Conservative detection prevents unrelated projects from being indexed.
4. **Custom server requests are possible.** API 1.9 introduced capability-gated requests to running named language servers. This does not start a server and rejects standard `textDocument/`, `workspace/` and lifecycle requests from plugins. The plugin uses only explicit `shopware/...` methods.
5. **Editor providers have a short deadline.** Action discovery is local and does not query the server. Catalog requests, dialogs and edit generation happen when the user resolves a selected action, under the longer command budget.
6. **Native FileAction is atomic and undoable.** Its create operation supports fail-if-existing semantics, and its edits use UTF-16 ranges. The adapter validates local URIs, root containment, resource operations, duplicate targets, ranges and version representability before previewing. The host enforces real filesystem containment and applies the whole edit as one transaction. FileAction cannot retain server document versions, so those edits are rejected.
7. **Server-issued client commands are distinct from LSP execute commands.** OpenIDEA plugin actions are namespaced; a manifest action is not automatically an implementation of `shopware.twig.extendBlock`. Initializing with an empty supported-command list makes the server hide unsupported command-backed presentations. Direct custom requests power the explicitly implemented workflows.
8. **File-action resolution may lack window invocation context.** The host invokes resolution without a project-bound window. Resolve the project with `host::project_of(document.path)`, falling back to invocation context. SDK mocks with a default root previously hid this issue; regression tests now remove the invoking root and test multiple projects.
9. **Resolution is not an interactive command.** The runtime sets a separate action prompt client, allowing pickers, single-line input and confirmation. It still rejects `open_diff`/`open_file_diff` through `require_window` → `require_interactive`. SDK mocks do not reproduce that restriction. Direct Alt+Enter actions therefore use confirmation summaries; commands can open diffs and prepare a native action for the next Alt+Enter. Historical comparisons are command-only.
10. **Static file templates and snippets are global.** They have no project predicate in API 1.20. Scoped completion and document providers, plus a per-window `plugin.sidworks.shopware6.active` context key for menus/commands, keep Shopware tooling out of other projects.
11. **Startup activation has no invoking window.** It cannot initialize every window's metadata flag, and there is no `project-opened` plugin event in API 1.20. The initial focused-file report may happen before the project opens and is deduplicated when both old/new editors are empty. Installed Shopware projects therefore use the workbench's per-window `workspaceContains:` predicates for core kernel paths as well as the metadata flag. Project actions and file closure also refresh the latter. Never use a generic Composer file or `bin/console` as a Shopware marker: Symfony projects have those too.

## Validation and release approach

- Compile a WASI Preview 2 component with a pinned SDK, Rust toolchain and Cargo lockfile.
- Verify action conversion and navigation against the SDK's mock host, including UTF-16 edits, cancellation, path escapes, incompatible protocol versions and destructive operations.
- Test setup in temporary profiles: existing definitions, exact removal, idempotency, symlinks, checksums, invalid configuration, manual edits and rollback on write failure.
- Run a real 0.3.61 server on an isolated Shopware plugin fixture, using the same initialization profile as the installed definitions.
- Check the built folder and `.oiplugin` with the official OpenIDEA 0.1.57 CLI. Keep deployment and marketplace publishing separate; no publisher identity or signing key is assumed.

## Next steps toward fuller parity

The most useful upstream addition would be a plugin contribution that augments servers on an existing language. That would remove the setup-script requirement. Next are a typed entity-schema designer and exact implementations of selected server-issued client commands, with integration-catalog negotiation. Remote lifecycle and a full desktop acceptance run against an installed Shopware shop should accompany those additions.
