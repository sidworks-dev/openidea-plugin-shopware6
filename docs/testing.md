# Test the development workflows

Use a Shopware development checkout with vendor dependencies installed. Update the package, restart OpenIDEA, confirm the editor permissions, open the shop root and wait for indexing. No reinstall of the language setup is necessary when updating from 0.1.0 to 0.2.0: the server and adapter definitions are unchanged.

## First checks

1. Run **Shopware: Project Overview**. Confirm the root, installed Shopware versions and server connection.
2. Open a child Storefront template containing only `{% sw_extends '@Storefront/storefront/block/cms-block-text.html.twig' %}` and a blank line. Press Alt+Enter on the blank line. Choose **Override Parent Twig Blocks…**, select `block_text` or `block_text_inner`, review the diff and apply. The selected blocks should appear without “Open a project first”. Undo once to remove the entire insertion.
3. Right-click the editor and open **Shopware → Tools…**. Test **Open parent Twig template** and **Find Twig template**. Definitions should open as editor files.
4. On an existing Storefront block declaration, test **Extend block…** into a test plugin. Cancel the preview first and verify nothing was created. Repeat and apply; inspect the generated inheritance and test Undo.

## Administration scaffolding

1. In a development plugin, create the normal `src/Resources/app/administration/src` directory if it is absent. Open any supported project file.
2. Press **Alt+Enter → Shopware: New Administration Module…**. Choose that source directory and a unique name such as `sid-example`. Confirm type, color and icon.
3. Inspect the module registration, English/German locale files, index component JS/Twig/SCSS and main.js import in the diffs. Apply the action.
4. Confirm main.js imports the module once; the module imports its component and locale JSON. Run your project's normal Administration build. Open the Administration and check the new menu entry and page. Undo the generation in OpenIDEA when finished.
5. Test **Shopware: New File…** for a component, CMS block/element, migration and subscriber. Choose an appropriate existing directory; Administration generators take the Administration source directory, PHP generators take their relevant source directory. Try a colliding name: existing files must remain untouched.

## Translations and console

1. Select plain text outside tags in a Storefront Twig template. Choose **Extract Selection to Translation…**, enter a dotted key and locale values, review the JSON/source diffs and apply. Test Undo.
2. Repeat with an existing key and reject replacement; no files should change. Use **Insert Translation…** to select a known key. For JavaScript extraction, select the entire quoted static string.
3. Run **Shopware: Run Console Task… → Project information**. Grant the optional DDEV or PHP process permission if requested, then retry. Check the command and project root in the terminal before testing cache clear or theme compilation.
4. Try **File → New → File…** for the three Shopware templates and `sw-` live-template completion.

## Follow-up acceptance

Test standard completion, navigation and diagnostics against real DAL definitions, services, route attributes, theme/system configuration, snippets, Administration overrides and versioned Twig blocks. Check coexistence with Symfony/Twig plugins and repeat project-sensitive actions with two project tabs open. Historical block comparison needs a saved version comment and reachable historical core source. The automated tests verify the adapter contracts; they do not replace these application/build checks.
