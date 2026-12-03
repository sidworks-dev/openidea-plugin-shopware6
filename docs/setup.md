# Setup and language-server integration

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
