mod edits;
mod module_scaffold;
mod project_scope;
mod project_tools;
mod protocol;
mod snippets;
mod twig;

use openidea_plugin::{
    ContentTab, Context, Error, Event, FileDiff, Invocation, NotificationLevel, PickItem, Plugin,
    Project, Range,
    file_actions::{FileAction, FileActions, FileOperation},
    host,
    providers::Document,
    register_plugin, text,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Shopware {
    pending: Option<PendingScaffold>,
    generation: u64,
}

struct PendingScaffold {
    generation: u64,
    path: String,
    source: String,
    action: FileAction,
    originals: BTreeMap<String, Option<String>>,
}

impl Plugin for Shopware {
    fn activate(&mut self, _ctx: &Context) -> Result<(), Error> {
        host::subscribe_paths("files-changed", &["composer.json", "manifest.xml"])?;
        project_scope::refresh(host::invoking_project().as_ref())
    }

    fn handle_events(&mut self, _events: &[Event], ctx: &Invocation) {
        let _ = project_scope::refresh(ctx.project().as_ref());
    }
    fn run_command(
        &mut self,
        id: &str,
        invocation: &Invocation,
        _argument: Option<&str>,
    ) -> Result<Option<String>, Error> {
        if id == "documentation" {
            host::open_url("https://github.com/sidworks-dev/openidea-plugin-shopware6#readme")?;
            return Ok(None);
        }
        let project = invocation
            .project()
            .ok_or("Open a Shopware project first")?;
        if !project_scope::supported(&project) {
            return Err(
                "Shopware actions are available only in a Shopware project, plugin or app.".into(),
            );
        }
        project_scope::refresh(Some(&project))?;
        if id == "tools" {
            let selected = tools_menu(invocation)?;
            return self.run_command(&selected, invocation, None);
        }
        let project = invocation
            .project()
            .ok_or("Open a Shopware or Symfony project first")?;
        match id {
            "new-file" | "new-admin-module" => {
                self.prepare_scaffold(
                    &project,
                    invocation,
                    (id == "new-admin-module").then_some("admin-module"),
                )?;
            }
            "project-overview" => project_tools::overview(&project)?,
            "console" => project_tools::console(&project)?,
            "find-template" => {
                protocol::catalog(&project)?;
                twig::find_template(&project, None)?;
            }
            "parent-blocks" | "add-parent" | "open-parent" | "compare-block"
            | "insert-translation" => {
                let editor = invocation
                    .editor()
                    .ok_or("Open a project file to use this editor action.")?;
                let snapshot = editor.document()?;
                let doc = Document {
                    path: editor.path(),
                    language: editor.language(),
                    version: snapshot.version,
                    text: snapshot.text,
                };
                let selection = editor.selections()?.first().copied().unwrap_or_default();
                protocol::catalog(&project)?;
                match id {
                    "open-parent" => twig::open_parent(&project, &doc)?,
                    "compare-block" => twig::compare_block(&project, &doc, selection.start.line)?,
                    _ => {
                        let action = match id {
                            "parent-blocks" => twig::parent_blocks(&project, &doc)?,
                            "add-parent" => twig::add_parent(&project, &doc)?,
                            _ => snippets::insert(&project, &doc, selection)?,
                        };
                        preview(&project, &action)?;
                        let changes = action
                            .edits
                            .iter()
                            .find(|(path, _)| path == &doc.path)
                            .ok_or("No edits returned for this editor.")?;
                        editor.apply_edits(doc.version, &changes.1)?;
                        host::open_location(
                            &doc.path,
                            changes.1.first().map_or(0, |edit| edit.range.start.line),
                            0,
                        )?;
                    }
                }
            }
            "status" => {
                let catalog = protocol::catalog(&project)?;
                host::notify(
                    NotificationLevel::Info,
                    "Shopware LSP",
                    &format!(
                        "Connected. Integration protocol {}; {} scaffold types. Editor features follow the server's advertised capabilities.",
                        catalog.protocol_version,
                        catalog.scaffolds.len()
                    ),
                );
            }
            "reindex" => {
                let response: Value =
                    protocol::request(&project, "shopware/forceReindex", Value::Null)?;
                host::notify(
                    NotificationLevel::Info,
                    "Shopware LSP",
                    response["message"].as_str().unwrap_or("Reindex requested"),
                );
            }
            "routes" => browse(
                &project,
                "shopware/symfony/analytics/routes",
                json!({}),
                "Routes",
                route_item,
            )?,
            "service" => {
                protocol::catalog(&project)?;
                let Some(identifier) = host::input("Service ID or fully qualified class", None)?
                else {
                    return Ok(None);
                };
                if identifier.trim().is_empty() {
                    return Ok(None);
                }
                let entries = protocol::list(
                    &project,
                    "shopware/symfony/analytics/services/locate",
                    json!({"identifier": identifier}),
                )?;
                let mut locations = Vec::new();
                for entry in entries {
                    if let Some(definitions) = entry["definitions"].as_array() {
                        for definition in definitions {
                            locations.push(json!({"label": entry["id"], "description": definition["source"], "uri": definition["fileUri"], "line": definition["sourceLine"]}));
                        }
                    }
                    if entry["classFileUri"].is_string() {
                        locations.push(json!({"label": entry["id"], "description": "PHP class", "uri": entry["classFileUri"], "line": entry["classLine"]}));
                    }
                }
                choose_location(&project, "Service definitions", &locations, generic_item)?;
            }
            "extensions" => browse(
                &project,
                "shopware/extension/all",
                Value::Null,
                "Extensions",
                extension_item,
            )?,
            "storefront-snippets" | "admin-snippets" => {
                let method = if id == "admin-snippets" {
                    "shopware/snippet/admin/all"
                } else {
                    "shopware/snippet/storefront/all"
                };
                browse(
                    &project,
                    method,
                    Value::Null,
                    "Snippet definitions",
                    snippet_item,
                )?;
            }
            _ => return Err(Error::NotFound(format!("Unknown command: {id}"))),
        }
        Ok(None)
    }
}

type Item = (String, String, Option<String>, u32);
fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}
fn optional_field(value: &Value, key: &str) -> Option<String> {
    value[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(String::from)
}
fn line(value: &Value, key: &str) -> u32 {
    // The analytics catalog uses one-based source lines; the editor uses zero-based.
    value[key]
        .as_u64()
        .unwrap_or(0)
        .saturating_sub(1)
        .min(u32::MAX as u64) as u32
}

fn route_item(v: &Value) -> Item {
    (
        field(v, "name").into(),
        format!("{} {}", field(v, "path"), field(v, "controller")),
        optional_field(v, "controllerUri").or_else(|| optional_field(v, "sourceUri")),
        if v["controllerUri"].is_string() {
            line(v, "controllerLine")
        } else {
            line(v, "sourceLine")
        },
    )
}
fn generic_item(v: &Value) -> Item {
    (
        field(v, "label").into(),
        field(v, "description").into(),
        optional_field(v, "uri"),
        line(v, "line"),
    )
}
fn snippet_item(v: &Value) -> Item {
    (
        field(v, "key").into(),
        field(v, "text").into(),
        optional_field(v, "file"),
        0,
    )
}
fn extension_item(v: &Value) -> Item {
    let path = field(v, "Path");
    let kind = if v["Type"] == 0 {
        "Plugin / bundle"
    } else {
        "App"
    };
    let target = if v["Type"] == 0 {
        path.to_string()
    } else {
        format!("{}/manifest.xml", path.trim_end_matches('/'))
    };
    (
        field(v, "Name").into(),
        format!("{kind} — {path}"),
        (!path.is_empty()).then_some(target),
        0,
    )
}

fn browse(
    project: &Project,
    method: &str,
    params: Value,
    title: &str,
    item: fn(&Value) -> Item,
) -> Result<(), Error> {
    // Validate the custom protocol before using an installed server's API.
    protocol::catalog(project)?;
    let entries = protocol::list(project, method, params)?;
    choose_location(project, title, &entries, item)
}

fn choose_location(
    project: &Project,
    title: &str,
    entries: &[Value],
    item: fn(&Value) -> Item,
) -> Result<(), Error> {
    if entries.is_empty() {
        host::notify(
            NotificationLevel::Info,
            "Shopware",
            "No results yet. Wait for indexing or rebuild the index.",
        );
        return Ok(());
    }
    let items: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let (label, description, _, _) = item(v);
            PickItem::new(&i.to_string(), &label).description(&description)
        })
        .collect();
    let Some(key) = host::pick(title, &items)? else {
        return Ok(());
    };
    let index: usize = key
        .parse()
        .map_err(|_| Error::Invalid("Invalid selection".into()))?;
    let entry = entries.get(index).ok_or("Invalid selection")?;
    let (_, _, target, line) = item(entry);
    if let Some(target) = target {
        let uri = if target.starts_with("file:") {
            target
        } else {
            edits::file_uri(&target)?
        };
        let path = edits::within_root(&project.root()?, &uri)?;
        host::open_location(&path, line, 0)?;
    } else {
        host::open_content_tab(&ContentTab {
            key: "shopware-result".into(),
            title: title.into(),
            language: Some("json".into()),
            content: serde_json::to_string_pretty(entry).unwrap_or_default(),
            read_only: true,
            ..Default::default()
        })?;
    }
    Ok(())
}

impl FileActions for Shopware {
    fn file_actions(&mut self, doc: &Document, selection: Range) -> Vec<FileAction> {
        if !project_scope::document_supported(doc) {
            return vec![];
        }
        // Never block the editor on a server roundtrip. Resolve only on selection.
        let mut actions = vec![FileAction {
            title: "Shopware: New File…".into(),
            kind: Some("refactor.rewrite".into()),
            data: Some("scaffold".into()),
            ..Default::default()
        }];
        if let Some(pending) = &self.pending
            && pending.path == doc.path
            && pending.source == doc.text
        {
            actions.insert(
                0,
                FileAction {
                    title: format!(
                        "Shopware: Apply prepared {}",
                        pending.action.title.trim_start_matches("Shopware: ")
                    ),
                    kind: Some("refactor.rewrite".into()),
                    preferred: true,
                    data: Some(format!("prepared-scaffold:{}", pending.generation)),
                    ..Default::default()
                },
            );
        }
        actions.push(FileAction {
            title: "Shopware: New Administration Module…".into(),
            kind: Some("refactor.rewrite".into()),
            data: Some("scaffold:admin-module".into()),
            ..Default::default()
        });
        if twig::storefront(doc) {
            let (title, id) = if twig::has_parent(&doc.text) {
                ("Shopware: Override Parent Twig Blocks…", "parent-blocks")
            } else {
                ("Shopware: Add Parent Twig Template…", "add-parent")
            };
            actions.insert(
                0,
                FileAction {
                    title: title.into(),
                    kind: Some("refactor.rewrite".into()),
                    data: Some(id.into()),
                    ..Default::default()
                },
            );
        }
        if ["twig", "javascript", "typescript", "vue"].contains(&doc.language.as_str()) {
            actions.push(FileAction {
                title: "Shopware: Insert Translation…".into(),
                kind: Some("refactor.rewrite".into()),
                data: Some(snippets::action_data("insert-translation", selection)),
                ..Default::default()
            });
            if doc.path.replace('\\', "/").contains("/Resources/") {
                actions.push(FileAction {
                    title: if selection.start == selection.end {
                        "Shopware: Create Translation…".into()
                    } else {
                        "Shopware: Extract Selection to Translation…".into()
                    },
                    kind: Some("refactor.extract".into()),
                    data: Some(snippets::action_data("create-translation", selection)),
                    ..Default::default()
                });
            }
        }
        if doc.language == "twig"
            && (twig::storefront(doc) || snippets::administration(doc))
            && let Some(block) = block_at(&doc.text, selection.start.line)
        {
            actions.push(FileAction {
                title: format!("Shopware: Extend block '{block}'…"),
                kind: Some("refactor.rewrite".into()),
                data: Some(format!("block:{block}")),
                ..Default::default()
            });
        }
        actions
    }

    fn resolve_file_action(
        &mut self,
        doc: &Document,
        action: FileAction,
    ) -> Result<FileAction, Error> {
        // The host can resolve a file action without an invoking window. Locate
        // the project from its document, which also works across project tabs.
        let project = document_project(doc)?;
        if !project_scope::supported(&project) {
            return Err(
                "Shopware actions are available only in a Shopware project, plugin or app.".into(),
            );
        }
        if let Some(data) = action
            .data
            .as_deref()
            .and_then(|d| d.strip_prefix("prepared-scaffold:"))
        {
            let pending = self
                .pending
                .take()
                .ok_or("The prepared scaffold expired. Run New File again.")?;
            if data != pending.generation.to_string()
                || pending.path != doc.path
                || pending.source != doc.text
            {
                return Err(Error::Stale);
            }
            check_originals(&project, &pending.originals)?;
            return Ok(pending.action);
        }
        let catalog = protocol::catalog(&project)?;
        let response = match action.data.as_deref() {
            Some("scaffold") => scaffold(&project, doc, catalog)?,
            Some("scaffold:admin-module") => {
                scaffold_selected(&project, doc, catalog, Some("admin-module"))?
            }
            Some("parent-blocks" | "add-parent") => {
                let resolved = twig::create_action(doc, action.data.as_deref().unwrap())?;
                review_file_action(&project, &resolved)?;
                return Ok(resolved);
            }
            Some(data) if data.starts_with('{') => {
                let (kind, selection) = snippets::range_from_data(data)?;
                let resolved = match kind.as_str() {
                    "insert-translation" => snippets::insert(&project, doc, selection)?,
                    "create-translation" => snippets::create(&project, doc, selection)?,
                    _ => return Err(Error::Invalid("Unknown translation action".into())),
                };
                review_file_action(&project, &resolved)?;
                return Ok(resolved);
            }
            Some(data) if data.starts_with("compare-block:") => {
                return Err("Open Shopware → Tools → Compare Versioned Twig Block to view the diff. OpenIDEA permits diff tabs from commands, not Alt+Enter resolution.".into());
            }
            Some(data) if data.starts_with("block:") => extend_block(&project, doc, &data[6..])?,
            _ => return Err(Error::Invalid("Unknown Shopware action".into())),
        };
        let edit = edits::action_from_response(&project.root()?, &response, &action.title)?;
        review_file_action(&project, &edit)?;
        Ok(edit)
    }
}

fn document_project(doc: &Document) -> Result<Project, Error> {
    host::project_of(&doc.path)
        .or_else(host::invoking_project)
        .ok_or_else(|| {
            Error::Failed(
                "Open the project containing this file, then try the Shopware action again.".into(),
            )
        })
}

fn block_at(source: &str, line: u32) -> Option<String> {
    let line = source.lines().nth(line as usize)?;
    let (_, tag) = line.split_once("{%")?;
    let tag = tag.trim_start_matches('-').trim_start();
    let mut words = tag.split_whitespace();
    if words.next()? != "block" {
        return None;
    }
    let name = words.next()?.trim_end_matches("%}").trim_end_matches('-');
    (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then(|| name.into())
}

fn scaffold(project: &Project, doc: &Document, catalog: protocol::Catalog) -> Result<Value, Error> {
    scaffold_selected(project, doc, catalog, None)
}

fn scaffold_selected(
    project: &Project,
    doc: &Document,
    catalog: protocol::Catalog,
    kind: Option<&str>,
) -> Result<Value, Error> {
    scaffold_in(project, doc, catalog, kind, None)
}

fn scaffold_in(
    project: &Project,
    doc: &Document,
    catalog: protocol::Catalog,
    kind: Option<&str>,
    directory: Option<&str>,
) -> Result<Value, Error> {
    let scaffolds: Vec<_> = catalog
        .scaffolds
        .iter()
        .filter(|s| s.workflow == "workspace-edit")
        .collect();
    let items: Vec<_> = scaffolds
        .iter()
        .enumerate()
        .map(|(i, s)| {
            PickItem::new(&i.to_string(), &format!("{}: {}", s.family, s.label))
                .description(&s.description)
        })
        .collect();
    let selected = if let Some(kind) = kind {
        scaffolds
            .iter()
            .find(|s| s.family == "shopware" && s.kind == kind)
            .copied()
            .ok_or("This server does not offer the requested scaffold. Update Shopware LSP.")?
    } else {
        let key = host::pick("New Shopware / Symfony file", &items)?.ok_or(Error::Cancelled)?;
        *scaffolds
            .get(
                key.parse::<usize>()
                    .map_err(|_| Error::Invalid("Invalid scaffold".into()))?,
            )
            .ok_or("Invalid scaffold")?
    };
    let mut default_directory = doc
        .path
        .rsplit_once(['/', '\\'])
        .map(|(p, _)| p)
        .unwrap_or("")
        .to_owned();
    if selected.kind == "admin-module"
        && let Some((plugin_src, _)) = doc.path.replace('\\', "/").split_once("/Resources/")
    {
        let admin_src = format!("{plugin_src}/Resources/app/administration/src");
        if project.exists(&admin_src)? {
            default_directory = admin_src;
        }
    }
    if let Some(directory) = directory {
        default_directory = directory.into();
    }
    let directory = host::input(
        if selected.kind == "admin-module" {
            "Administration source directory (absolute path to Resources/app/administration/src)"
        } else {
            "Existing target directory (absolute path)"
        },
        Some(&default_directory),
    )?
    .ok_or(Error::Cancelled)?;
    let directory_uri = edits::file_uri(&directory)?;
    edits::within_root(
        &format!("{}/", project.root()?.trim_end_matches('/')),
        &format!("{}/.target", directory_uri.trim_end_matches('/')),
    )?;
    let name =
        host::input("Name", selected.name_placeholder.as_deref())?.ok_or(Error::Cancelled)?;
    let mut params = json!({"kind": selected.kind, "directoryUri": directory_uri, "name": name});
    for option in &selected.options {
        if let Some(value) = prompt_field(option)? {
            params[&option.name] = value;
        }
    }
    let method = match selected.family.as_str() {
        "shopware" => "shopware/scaffold/create",
        "symfony" => "shopware/symfony/scaffold/create",
        _ => return Err(Error::Invalid("Unknown scaffold family".into())),
    };
    let response = protocol::request(project, method, params.clone())?;
    if selected.family == "shopware" && selected.kind == "admin-module" {
        module_scaffold::complete(project, &params, response)
    } else {
        Ok(response)
    }
}

fn prompt_field(field: &protocol::Field) -> Result<Option<Value>, Error> {
    let default = field.default.as_ref().map(|v| {
        v.as_str()
            .map(String::from)
            .unwrap_or_else(|| v.to_string())
    });
    let value = if !field.choices.is_empty() || field.kind == "boolean" {
        let choices = if field.kind == "boolean" {
            vec!["false".into(), "true".into()]
        } else {
            field.choices.clone()
        };
        let mut items: Vec<_> = choices.iter().map(|s| PickItem::new(s, s)).collect();
        if !field.required {
            items.insert(0, PickItem::new("__default", "Use server default"));
        }
        let selected = host::pick(&field.label, &items)?.ok_or(Error::Cancelled)?;
        if selected == "__default" {
            return Ok(None);
        }
        selected
    } else {
        host::input(
            &format!(
                "{}{}",
                field.label,
                if field.required {
                    " (required)"
                } else {
                    " (optional)"
                }
            ),
            default.as_deref(),
        )?
        .ok_or(Error::Cancelled)?
    };
    if value.trim().is_empty() {
        return if field.required {
            Err(Error::Invalid(format!("{} is required", field.label)))
        } else {
            Ok(None)
        };
    }
    Ok(Some(match field.kind.as_str() {
        "boolean" => Value::Bool(value == "true"),
        "integer" => json!(
            value
                .parse::<i64>()
                .map_err(|_| Error::Invalid(format!("{} must be an integer", field.label)))?
        ),
        "string" => Value::String(value),
        other => {
            return Err(Error::Invalid(format!(
                "Unsupported scaffold field type: {other}"
            )));
        }
    }))
}

fn extend_block(project: &Project, doc: &Document, block: &str) -> Result<Value, Error> {
    let extensions = protocol::list(project, "shopware/extension/all", Value::Null)?;
    let extensions: Vec<_> = extensions.into_iter().filter(|v| v["Type"] == 0).collect();
    if extensions.is_empty() {
        return Err(
            "No plugin extension found. Wait for indexing or create a Shopware plugin first."
                .into(),
        );
    }
    let items: Vec<_> = extensions
        .iter()
        .enumerate()
        .map(|(i, v)| PickItem::new(&i.to_string(), field(v, "Name")).description(field(v, "Path")))
        .collect();
    let key = host::pick("Extend block in plugin", &items)?.ok_or(Error::Cancelled)?;
    let extension = extensions
        .get(
            key.parse::<usize>()
                .map_err(|_| Error::Invalid("Invalid extension".into()))?,
        )
        .ok_or("Invalid extension")?;
    protocol::request(
        project,
        if snippets::administration(doc) {
            "shopware/admin/twig/override"
        } else {
            "shopware/twig/extendBlock"
        },
        json!({"textUri": edits::file_uri(&doc.path)?, "blockName": block, "extension": field(extension,"Name")}),
    )
}

fn tools_menu(invocation: &Invocation) -> Result<String, Error> {
    let mut items = Vec::new();
    if let Some(editor) = invocation.editor() {
        if editor.language() == "twig" {
            let source = editor.document()?.text;
            if twig::has_parent(&source) {
                items.push(PickItem::new(
                    "parent-blocks",
                    "Override parent Twig blocks…",
                ));
                items.push(PickItem::new("open-parent", "Open parent Twig template…"));
            } else {
                items.push(PickItem::new("add-parent", "Add parent Twig template…"));
            }
            items.push(
                PickItem::new("compare-block", "Compare versioned Twig block…")
                    .description("Place the caret on a block declaration with version metadata"),
            );
        }
        if ["twig", "javascript", "typescript", "vue", "php"].contains(&editor.language().as_str())
        {
            items.push(PickItem::new("insert-translation", "Insert translation…"));
        }
    }
    for (id, label) in [
        ("new-file", "New file…"),
        ("new-admin-module", "New Administration module…"),
        ("find-template", "Find Twig template…"),
        ("routes", "Browse routes…"),
        ("service", "Locate service…"),
        ("storefront-snippets", "Browse Storefront snippets…"),
        ("admin-snippets", "Browse Administration snippets…"),
        ("extensions", "Browse extensions…"),
        ("console", "Run console task…"),
        ("project-overview", "Project overview"),
        ("status", "Server connection status"),
        ("reindex", "Rebuild index"),
        ("documentation", "Documentation"),
    ] {
        items.push(PickItem::new(id, label));
    }
    host::pick("Shopware tools", &items)?.ok_or(Error::Cancelled)
}

fn preview(project: &Project, action: &FileAction) -> Result<(), Error> {
    review(project, action, ReviewContext::EditorCommand).map(|_| ())
}

fn review_file_action(project: &Project, action: &FileAction) -> Result<(), Error> {
    review(project, action, ReviewContext::FileAction).map(|_| ())
}

enum ReviewContext {
    FileAction,
    EditorCommand,
    ScaffoldCommand,
}

fn review(
    project: &Project,
    action: &FileAction,
    context: ReviewContext,
) -> Result<BTreeMap<String, Option<String>>, Error> {
    let diff_tabs = !matches!(context, ReviewContext::FileAction);
    let mut files = BTreeMap::new();
    for op in &action.operations {
        if let FileOperation::Create { path, text, .. } = op {
            if project.exists(path)? {
                return Err(Error::Invalid(format!("File already exists: {path}")));
            }
            files.insert(path.clone(), (None, text.clone()));
        }
    }
    for (path, changes) in &action.edits {
        if !files.contains_key(path) {
            let before = project.read_file(path)?;
            files.insert(path.clone(), (Some(before.clone()), before));
        }
        let (_, after) = files.get_mut(path).unwrap();
        let mut replacements = Vec::new();
        for edit in changes {
            let start = text::offset(after, edit.range.start).ok_or("Invalid UTF-16 edit start")?;
            let end = text::offset(after, edit.range.end).ok_or("Invalid UTF-16 edit end")?;
            if text::position(after, start) != edit.range.start
                || text::position(after, end) != edit.range.end
            {
                return Err(Error::Invalid(
                    "Server edit is outside the document or splits a UTF-16 character".into(),
                ));
            }
            replacements.push((start, end, &edit.text));
        }
        replacements.sort_by_key(|(start, end, _)| (*start, *end));
        if replacements
            .windows(2)
            .any(|p| p[0].1 > p[1].0 || p[0].0 == p[1].0)
        {
            return Err(Error::Invalid("Overlapping server edits".into()));
        }
        for (start, end, new) in replacements.into_iter().rev() {
            after.replace_range(start..end, new);
        }
    }
    if diff_tabs {
        for (path, (before, after)) in &files {
            host::open_file_diff(
                &FileDiff {
                    left: before.clone(),
                    right: Some(after.clone()),
                    title: Some(action.title.clone()),
                    ..Default::default()
                },
                Some(path),
            )?;
        }
    }
    let details = if matches!(context, ReviewContext::ScaffoldCommand) {
        format!(
            "Review the {} file change(s) in the diff tabs. Continue to prepare them, then press Alt+Enter in the source file to apply the entire scaffold in one undoable action. No files have been written yet.",
            files.len()
        )
    } else if diff_tabs {
        format!(
            "Apply the {} file change(s) shown in the diff tabs? You can undo the entire action in one step.",
            files.len()
        )
    } else {
        let paths = files
            .iter()
            .map(|(path, (before, after))| {
                format!(
                    "{} {path} ({} lines)",
                    if before.is_some() { "Update" } else { "Create" },
                    after.lines().count()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{}\n\n{paths}\n\nApply these changes? You can undo the entire action in one step.",
            action.title
        )
    };
    let title = if matches!(context, ReviewContext::ScaffoldCommand) {
        "Prepare Shopware scaffold?"
    } else {
        "Apply Shopware changes?"
    };
    if !host::confirm(title, &details)? {
        return Err(Error::Cancelled);
    }
    // Return only the plan that was reviewed, even if another editor changed
    // a destination while a confirmation dialog was open.
    let originals = files
        .into_iter()
        .map(|(path, (before, _))| (path, before))
        .collect();
    check_originals(project, &originals)?;
    Ok(originals)
}

fn check_originals(
    project: &Project,
    files: &BTreeMap<String, Option<String>>,
) -> Result<(), Error> {
    for (path, before) in files {
        match before {
            Some(before) if project.read_file(path)? != *before => return Err(Error::Stale),
            None if project.exists(path)? => return Err(Error::Stale),
            _ => {}
        }
    }
    Ok(())
}

impl Shopware {
    fn prepare_scaffold(
        &mut self,
        project: &Project,
        invocation: &Invocation,
        kind: Option<&str>,
    ) -> Result<(), Error> {
        self.pending = None;
        let doc = if let Some(editor) = invocation.editor() {
            let snapshot = editor.document()?;
            Document {
                path: editor.path(),
                language: editor.language(),
                version: snapshot.version,
                text: snapshot.text,
            }
        } else {
            let path = format!("{}/composer.json", project.root()?.trim_end_matches('/'));
            Document {
                text: project.read_file(&path)?,
                path,
                language: "json".into(),
                version: 0,
            }
        };
        let selected = invocation.selected_paths();
        let directory = selected
            .first()
            .map(|path| -> Result<&str, Error> {
                Ok(
                    if project.stat(path)?.kind == openidea_plugin::FileKind::Directory {
                        path.as_str()
                    } else {
                        path.rsplit_once('/').map_or(path.as_str(), |(dir, _)| dir)
                    },
                )
            })
            .transpose()?;
        let response = scaffold_in(project, &doc, protocol::catalog(project)?, kind, directory)?;
        let title = if kind == Some("admin-module") {
            "Administration Module"
        } else {
            "New File"
        };
        let action = edits::action_from_response(&project.root()?, &response, title)?;
        let originals = review(project, &action, ReviewContext::ScaffoldCommand)?;
        self.generation = self.generation.wrapping_add(1);
        self.pending = Some(PendingScaffold {
            generation: self.generation,
            path: doc.path.clone(),
            source: doc.text,
            action,
            originals,
        });
        host::open_location(&doc.path, 0, 0)?;
        host::notify(
            NotificationLevel::Info,
            "Shopware scaffold ready",
            "Press Alt+Enter in the focused file and choose Apply prepared to create all reviewed files in one undoable action.",
        );
        Ok(())
    }
}

impl openidea_plugin::providers::Providers for Shopware {
    fn completion(
        &mut self,
        doc: &Document,
        at: openidea_plugin::Position,
        _trigger: Option<&str>,
    ) -> Vec<openidea_plugin::providers::CompletionItem> {
        use openidea_plugin::providers::{CompletionItem, CompletionKind};
        if !project_scope::document_supported(doc) {
            return vec![];
        }
        let before = &doc.text[..text::offset(&doc.text, at).unwrap_or(0)];
        let word: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let word: String = word.chars().rev().collect();
        if !word.starts_with("sw") {
            return vec![];
        }
        let source = match doc.language.as_str() {
            "php" => include_str!("../snippets/php.json"),
            "twig" => include_str!("../snippets/twig.json"),
            "javascript" => include_str!("../snippets/javascript.json"),
            "xml" => include_str!("../snippets/xml.json"),
            "markdown" => include_str!("../snippets/markdown.json"),
            _ => return vec![],
        };
        let Ok(Value::Object(snippets)) = serde_json::from_str::<Value>(source) else {
            return vec![];
        };
        snippets
            .iter()
            .filter_map(|(name, snippet)| {
                let prefix = snippet["prefix"].as_str()?;
                if !prefix.starts_with(&word) {
                    return None;
                }
                let body = snippet["body"].as_str().map(str::to_owned).or_else(|| {
                    snippet["body"].as_array().map(|lines| {
                        lines
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                })?;
                let mut item = CompletionItem::new(prefix, CompletionKind::Snippet);
                item.detail = Some(name.clone());
                item.insert_text = body;
                item.snippet = true;
                Some(item)
            })
            .collect()
    }
}

register_plugin!(Shopware, providers, file_actions);

#[cfg(test)]
mod tests;
#[cfg(test)]
mod workflow_tests;
