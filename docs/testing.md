# Test the development workflows

Use a Shopware development checkout with vendor dependencies installed. Update the package, confirm its permissions, open the shop root and wait for indexing. No reinstall of the language setup is necessary for 0.2.2: the server and adapter definitions are unchanged. Event access keeps project-specific menus current.

## First checks

Before opening a file, right-click the project root and confirm **Shopware → New File…**, **New Administration Module…**, **Project Overview** and **Run Console Task…** are present. Repeat after restarting OpenIDEA with no restored editor tabs. Check a plain PHP/Symfony project in another window: it must have no Shopware menu. Repeat after switching projects and after opening/closing all editor tabs.

1. Run **Shopware: Project Overview**. Confirm the root, installed Shopware versions and server connection.
2. Open a child Storefront template containing only `{% sw_extends '@Storefront/storefront/block/cms-block-text.html.twig' %}` and a blank line. Press Alt+Enter on the blank line. Choose **Override Parent Twig Blocks…**, select `block_text` or `block_text_inner`, confirm the selection with **OK**, review the file summary and apply. The selected blocks should appear without “Open a project first”. Undo once to remove the entire insertion.
3. Right-click the editor and open **Shopware → Tools…**. Test **Open parent Twig template** and **Find Twig template**. Definitions should open as editor files.
4. On an existing Storefront block declaration, test **Extend block…** into a test plugin. Cancel the summary first and verify nothing was created. Repeat and apply; inspect the generated inheritance and test **Refactoring applied → Undo** before editing the generated files.

## Administration scaffolding

1. In a development plugin, create the normal `src/Resources/app/administration/src` directory if it is absent. Open any supported project file.
2. Press **Alt+Enter → Shopware: New Administration Module…**. Choose that source directory and a unique name such as `sid-example`. Confirm type, color and icon.
3. Review the file summary and apply the action. To inspect full diffs first, use **Find Action → Shopware: New Administration Module…**, review and prepare the changes, then **Alt+Enter → Apply prepared Administration Module** in the focused source file.
4. Confirm main.js imports the module once; the module imports its component and locale JSON. Test **Refactoring applied → Undo** and **Redo** before editing generated files. Run your project's normal Administration build. Open the Administration and check the new menu entry and page.
5. Test **Shopware: New File…** for a component, CMS block/element, migration and subscriber. Choose an appropriate existing directory; Administration generators take the Administration source directory, PHP generators take their relevant source directory. Try a colliding name: existing files must remain untouched.

## Translations and console

1. Select plain text outside tags in a Storefront Twig template. Choose **Extract Selection to Translation…**, enter a dotted key and locale values, review the JSON/source file summary and apply. Test Undo.
2. Repeat with an existing key and reject replacement; no files should change. Use **Insert Translation…** to select a known key. For JavaScript extraction, select the entire quoted static string.
3. Run **Shopware: Run Console Task… → Project information**. Grant the optional DDEV or PHP process permission if requested, then retry. Check the command and project root in the terminal before testing cache clear or theme compilation.
4. Try `sw-` completion inside the Shopware project, including `sw-changelog` in Markdown. Switch to a plain PHP/Symfony project and verify Shopware menus, code actions and completion disappear. The ordinary New menu should have no global Shopware templates.

## Runtime limitations to check

Direct Alt+Enter actions show a file summary and confirmation. Full diff previews belong to the New File/Module commands: review them and apply using **Alt+Enter → Apply prepared…**. Verify that a file created or edited after preview makes the prepared action stale. Confirm that block comparisons run from the command menu and never attempt a diff tab during action resolution.

## Follow-up acceptance

Test standard completion, navigation and diagnostics against real DAL definitions, services, route attributes, theme/system configuration, snippets, Administration overrides and versioned Twig blocks. Check coexistence with Symfony/Twig plugins and repeat project-sensitive actions with two project tabs open. Historical block comparison needs a saved version comment and reachable historical core source. The automated tests verify the adapter contracts; they do not replace these application/build checks.
