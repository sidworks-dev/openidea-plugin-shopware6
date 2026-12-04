//! PhpStorm's Shopware Platform categories and scaffold form, using host-owned
//! menus/tree chrome and a theme-aware, sandboxed dialog. No generation in JS.
use super::*;
use openidea_plugin::{
    FileKind,
    views::{Body, Button, TreeItem, View, ViewEvent, Viewport, Views},
};
use serde::Deserialize;

pub const PLATFORM: &str = "platform";
pub const FORM: &str = "scaffold-form";
const SHOPWARE_ICON: &str = "ext:fileIcon/sidworks.shopware6/shopware";
pub const CATEGORIES: [&str; 5] = ["Plugin", "PHP", "App", "Administration", "Symfony"];

#[derive(Default)]
pub struct State {
    sessions: BTreeMap<String, Session>,
    serial: u64,
}

struct Session {
    id: u64,
    doc: Document,
    directory: String,
    catalog: protocol::Catalog,
    category: Option<String>,
    selected: Option<String>,
    collapsed: Vec<String>,
}

pub fn category(scaffold: &protocol::Scaffold) -> &'static str {
    if scaffold.family == "symfony" {
        "Symfony"
    } else if ["plugin", "system-config"].contains(&scaffold.kind.as_str()) {
        "Plugin"
    } else if scaffold.kind.starts_with("app") {
        "App"
    } else if scaffold.kind.starts_with("admin-") || scaffold.kind.starts_with("cms-") {
        "Administration"
    } else {
        "PHP"
    }
}

fn available(scaffold: &protocol::Scaffold) -> bool {
    scaffold.workflow == "workspace-edit"
        && ["shopware", "symfony"].contains(&scaffold.family.as_str())
}

fn key(scaffold: &protocol::Scaffold) -> String {
    format!("{}:{}", scaffold.family, scaffold.kind)
}

fn document(project: &Project, invocation: &Invocation) -> Result<Document, Error> {
    if let Some(editor) = invocation.editor() {
        let snapshot = editor.document()?;
        return Ok(Document {
            path: editor.path(),
            language: editor.language(),
            version: snapshot.version,
            text: snapshot.text,
        });
    }
    let root = project.root()?;
    let (path, language) = [
        ("composer.json", "json"),
        ("manifest.xml", "xml"),
        ("vendor/shopware/core/Kernel.php", "php"),
        ("vendor/shopware/platform/src/Core/Kernel.php", "php"),
    ]
    .into_iter()
    .map(|(path, language)| (format!("{}/{path}", root.trim_end_matches('/')), language))
    .find(|(path, _)| project.exists(path).unwrap_or(false))
    .ok_or("Open a project file before creating a Shopware file")?;
    Ok(Document {
        text: project.read_file(&path)?,
        path,
        language: language.into(),
        version: 0,
    })
}

fn target_directory(
    project: &Project,
    invocation: &Invocation,
    doc: &Document,
) -> Result<String, Error> {
    if let Some(path) = invocation.selected_paths().first() {
        return Ok(if project.stat(path)?.kind == FileKind::Directory {
            path.clone()
        } else {
            path.rsplit_once('/')
                .map_or(path.as_str(), |(dir, _)| dir)
                .into()
        });
    }
    Ok(doc
        .path
        .rsplit_once(['/', '\\'])
        .map_or("", |(dir, _)| dir)
        .into())
}

impl Shopware {
    fn load_scaffolds(&mut self, project: &Project, invocation: &Invocation) -> Result<(), Error> {
        if !project_scope::supported(project) {
            return Err("Open a Shopware project first".into());
        }
        let doc = document(project, invocation)?;
        let directory = target_directory(project, invocation, &doc)?;
        let catalog = protocol::catalog(project)?;
        self.ui.serial = self.ui.serial.wrapping_add(1);
        self.ui.sessions.insert(
            project.root()?,
            Session {
                id: self.ui.serial,
                doc,
                directory,
                catalog,
                category: None,
                selected: None,
                collapsed: menu::SECTIONS
                    .iter()
                    .map(|(id, _, _)| (*id).into())
                    .collect(),
            },
        );
        Ok(())
    }

    pub(super) fn show_platform(
        &mut self,
        project: &Project,
        invocation: &Invocation,
    ) -> Result<(), Error> {
        self.load_scaffolds(project, invocation)?;
        host::refresh_view(PLATFORM);
        host::reveal_view(PLATFORM)
    }

    pub(super) fn show_scaffold_form(
        &mut self,
        project: &Project,
        invocation: &Invocation,
        command: &str,
    ) -> Result<(), Error> {
        self.load_scaffolds(project, invocation)?;
        let session = self
            .ui
            .sessions
            .get_mut(&project.root()?)
            .ok_or("Reload Shopware")?;
        session.category = match command {
            "new-plugin" => Some("Plugin"),
            "new-php" => Some("PHP"),
            "new-app" => Some("App"),
            "new-administration" => Some("Administration"),
            "new-symfony" => Some("Symfony"),
            _ => None,
        }
        .map(str::to_owned);
        if command == "new-admin-module" {
            session.selected = Some("shopware:admin-module".into());
            if let Some((src, _)) = session
                .doc
                .path
                .replace('\\', "/")
                .split_once("/Resources/")
            {
                let directory = format!("{src}/Resources/app/administration/src");
                if project.exists(&directory)? {
                    session.directory = directory;
                }
            }
        }
        host::reveal_view(FORM)?;
        // Also update an already-open form; a newly mounted page asks for ready.
        let _ = send_session(session);
        Ok(())
    }

    fn submit_scaffold(&mut self, project: &Project, submission: Submission) -> Result<(), Error> {
        let session = self
            .ui
            .sessions
            .get(&project.root()?)
            .ok_or("This form expired. Reopen New Shopware File.")?;
        if submission.session != session.id {
            return Err("This form expired. Reopen New Shopware File.".into());
        }
        let selected = session
            .catalog
            .scaffolds
            .iter()
            .find(|s| available(s) && s.family == submission.family && s.kind == submission.kind)
            .ok_or("This generator is not offered by Shopware LSP")?;
        let params = parameters(project, selected, &submission)?;
        // Retain the source snapshot the user opened the form from. Never prepare
        // an action for a different window/editor or silently accept a changed one.
        if project.read_file(&session.doc.path)? != session.doc.text {
            return Err("The source file changed. Reopen New Shopware File and try again.".into());
        }
        let doc = Document {
            path: session.doc.path.clone(),
            language: session.doc.language.clone(),
            version: session.doc.version,
            text: session.doc.text.clone(),
        };
        let title = selected.label.clone();
        let method = if selected.family == "symfony" {
            "shopware/symfony/scaffold/create"
        } else {
            "shopware/scaffold/create"
        };
        let mut response = protocol::request(project, method, params.clone())?;
        if selected.family == "shopware" && selected.kind == "admin-module" {
            response = module_scaffold::complete(project, &params, response)?;
        }
        self.prepare_generated_scaffold(project, doc, response, &title)
    }
}

fn send_session(session: &Session) -> Result<(), Error> {
    let scaffolds: Vec<Value> = session
        .catalog
        .scaffolds
        .iter()
        .filter(|s| available(s))
        .map(|s| {
            let mut value = serde_json::to_value(s).expect("catalog serializes");
            value["category"] = category(s).into();
            value["key"] = key(s).into();
            value
        })
        .collect();
    host::post_view_message(
        FORM,
        &json!({"op":"init", "session":session.id,
        "directory":session.directory,"scaffolds":scaffolds,"categories":CATEGORIES,
        "category":session.category,"selected":session.selected})
        .to_string(),
    )
}

#[derive(Deserialize)]
struct Submission {
    session: u64,
    family: String,
    kind: String,
    directory: String,
    name: String,
    #[serde(default)]
    options: BTreeMap<String, Value>,
}

fn validate_directory(project: &Project, directory: &str) -> Result<String, Error> {
    let uri = edits::file_uri(directory)?;
    edits::within_root(
        &format!("{}/", project.root()?.trim_end_matches('/')),
        &format!("{}/.target", uri.trim_end_matches('/')),
    )?;
    if project.stat(directory)?.kind != FileKind::Directory {
        return Err("Choose an existing target directory".into());
    }
    Ok(uri)
}

fn applicable(scaffold: &protocol::Scaffold, values: &BTreeMap<String, Value>, name: &str) -> bool {
    if scaffold.kind != "admin-component" {
        return true;
    }
    let overriding = values
        .get("mode")
        .and_then(Value::as_str)
        .is_some_and(|s| s != "register");
    match name {
        "target" | "method" => overriding,
        "methodGroup" | "parameters" => {
            overriding
                && values
                    .get("method")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty())
        }
        _ => true,
    }
}

fn parameters(
    project: &Project,
    scaffold: &protocol::Scaffold,
    input: &Submission,
) -> Result<Value, Error> {
    let directory = validate_directory(project, input.directory.trim())?;
    let name = if scaffold.kind == "admin-component"
        && input.options.get("mode").and_then(Value::as_str) == Some("override")
    {
        input
            .options
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
    } else {
        input.name.trim()
    };
    if name.is_empty() || name.len() > 4096 {
        return Err("Enter a name (at most 4096 bytes)".into());
    }
    for name in input.options.keys() {
        if !scaffold.options.iter().any(|f| f.name == *name) {
            return Err(format!("Unknown generator option: {name}").into());
        }
    }
    let mut params = json!({"kind":scaffold.kind, "directoryUri":directory, "name":name});
    for field in &scaffold.options {
        if !applicable(scaffold, &input.options, &field.name) {
            continue;
        }
        let value = input.options.get(&field.name).or(field.default.as_ref());
        let value =
            value.filter(|v| !v.is_null() && !v.as_str().is_some_and(|s| s.trim().is_empty()));
        let required =
            field.required || (scaffold.kind == "admin-component" && field.name == "target");
        let Some(value) = value else {
            if required {
                return Err(format!("Enter {}", field.label).into());
            }
            continue;
        };
        let valid = match field.kind.as_str() {
            "boolean" => value.is_boolean(),
            "integer" => value.as_i64().is_some(),
            "string" | "enum" => value.as_str().is_some_and(|s| s.len() <= 65536),
            _ => false,
        };
        if !valid {
            return Err(format!("Invalid value for {}", field.label).into());
        }
        if !field.choices.is_empty()
            && !value
                .as_str()
                .is_some_and(|v| field.choices.iter().any(|c| c == v))
        {
            return Err(format!("Choose a listed value for {}", field.label).into());
        }
        params[&field.name] = value.clone();
    }
    Ok(params)
}

impl Views for Shopware {
    fn render(
        &mut self,
        view: &str,
        _viewport: Option<Viewport>,
        ctx: &Invocation,
    ) -> Result<View, Error> {
        if view != PLATFORM {
            return Ok(View::message("New Shopware File"));
        }
        let Some(project) = ctx.project().filter(project_scope::supported) else {
            return Ok(View::message("Open a Shopware project to use Shopware."));
        };
        let Some(session) = self.ui.sessions.get(&project.root()?) else {
            return Ok(
                View::message("Load the generators available in this Shopware project.")
                    .button(Button::new("reload", "Load generators").icon("refresh")),
            );
        };
        let mut items = vec![
            TreeItem::new("generate", "Generate")
                .icon(SHOPWARE_ICON)
                .expandable(!session.collapsed.iter().any(|c| c == "generate")),
        ];
        for category_name in CATEGORIES {
            let children: Vec<_> = session
                .catalog
                .scaffolds
                .iter()
                .filter(|s| available(s) && category(s) == category_name)
                .collect();
            if children.is_empty() {
                continue;
            }
            items.push(
                TreeItem::new(category_name, category_name)
                    .parent("generate")
                    .icon("folder")
                    .expandable(!session.collapsed.iter().any(|c| c == category_name)),
            );
            for scaffold in children {
                items.push(
                    TreeItem::new(&key(scaffold), &format!("{}…", scaffold.label))
                        .parent(category_name)
                        .icon(SHOPWARE_ICON)
                        .detail(&scaffold.description),
                );
            }
        }
        for (section, title, icon) in menu::SECTIONS {
            items.push(
                TreeItem::new(section, title)
                    .icon(icon)
                    .expandable(!session.collapsed.iter().any(|c| c == section)),
            );
            for (id, label) in menu::actions(section, ctx) {
                items.push(
                    TreeItem::new(&format!("action:{id}"), label)
                        .parent(section)
                        .icon(icon),
                );
            }
        }
        Ok(View::new(Body::Tree(items))
            .button(Button::new("new", "New Shopware File…").icon("plus"))
            .button(Button::new("reload", "Reload generators").icon("refresh")))
    }

    fn handle(&mut self, view: &str, event: ViewEvent, ctx: &Invocation) -> Result<(), Error> {
        let project = ctx.project().ok_or("Open a Shopware project first")?;
        if !project_scope::supported(&project) {
            return Err("Open a Shopware project first".into());
        }
        let root = project.root()?;
        if view == PLATFORM {
            match event {
                ViewEvent::Button(id) if id == "reload" => self.show_platform(&project, ctx)?,
                ViewEvent::Button(id) if id == "new" => {
                    self.show_scaffold_form(&project, ctx, "new-file")?
                }
                ViewEvent::Activate(key) if key.starts_with("action:") => {
                    self.run_command(key.trim_start_matches("action:"), ctx, None)?;
                }
                ViewEvent::Activate(key) if key.contains(':') => {
                    let session = self.ui.sessions.get_mut(&root).ok_or("Reload Shopware")?;
                    session.selected = Some(key);
                    host::reveal_view(FORM)?;
                    let _ = send_session(session);
                }
                ViewEvent::Collapse(category) => {
                    if let Some(session) = self.ui.sessions.get_mut(&root)
                        && !session.collapsed.contains(&category)
                    {
                        session.collapsed.push(category);
                    }
                    host::refresh_view(PLATFORM);
                }
                ViewEvent::Expand(category) => {
                    if let Some(session) = self.ui.sessions.get_mut(&root) {
                        session.collapsed.retain(|c| c != &category);
                    }
                    host::refresh_view(PLATFORM);
                }
                _ => {}
            }
        } else if view == FORM {
            if event.closed() {
                return Ok(());
            }
            if let ViewEvent::Message(text) = event {
                let result = (|| -> Result<(), Error> {
                    let message: Value =
                        serde_json::from_str(&text).map_err(|_| "Invalid form message")?;
                    let session = self
                        .ui
                        .sessions
                        .get(&root)
                        .ok_or("This form expired. Reopen New Shopware File.")?;
                    if message["op"] == "ready" {
                        return send_session(session);
                    }
                    if message["session"].as_u64() != Some(session.id) {
                        return Err("This form expired. Reopen New Shopware File.".into());
                    }
                    match message["op"].as_str() {
                        Some("browse") => {
                            let initial =
                                message["directory"].as_str().unwrap_or(&session.directory);
                            if let Some(directory) =
                                host::pick_directory("Create in", Some(initial))?
                            {
                                validate_directory(&project, &directory)?;
                                host::post_view_message(
                                    FORM,
                                    &json!({"op":"directory","directory":directory}).to_string(),
                                )?;
                            } else {
                                host::post_view_message(FORM, r#"{"op":"idle"}"#)?;
                            }
                        }
                        Some("submit") => {
                            let submission: Submission = serde_json::from_value(message)
                                .map_err(|_| "Invalid generator parameters")?;
                            self.submit_scaffold(&project, submission)?;
                            host::post_view_message(FORM, r#"{"op":"prepared"}"#)?;
                        }
                        _ => return Err("Unknown form action".into()),
                    }
                    Ok(())
                })();
                if let Err(error) = result {
                    host::post_view_message(FORM, &json!({"op":"error", "message": if matches!(error, Error::Cancelled) { "Creation cancelled. You can adjust the form or close it.".into() } else {error.to_string()}}).to_string())?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;

    fn setup() -> MockHost {
        let mock = MockHost::install().with_capabilities(&[
            "project.read",
            "editor.read",
            "editor.write",
            "lsp:shopware-lsp",
        ]);
        mock.set_project_root(Some("/project"));
        mock.add_file(
            "/project/composer.json",
            r#"{"require":{"shopware/core":"*"}}"#,
        );
        mock.add_dir("/project/target");
        mock.set_language_server_response("shopware-lsp", "shopware/integration/catalog", r#"{"protocolVersion":1,"scaffolds":[{"family":"shopware","kind":"plugin","label":"Plugin Skeleton","description":"Create a plugin","workflow":"workspace-edit"}]}"#);
        mock
    }

    fn definition(kind: &str, family: &str) -> protocol::Scaffold {
        serde_json::from_value(json!({"kind":kind,"family":family,"label":kind,"description":"","workflow":"workspace-edit"})).unwrap()
    }

    fn submission() -> Submission {
        serde_json::from_value(json!({"session":1,"family":"shopware","kind":"plugin","name":"DemoPlugin","directory":"/project/target","options":{}})).unwrap()
    }

    #[test]
    fn categories_match_the_official_phpstorm_adapter() {
        for (kind, family, expected) in [
            ("plugin", "shopware", "Plugin"),
            ("system-config", "shopware", "Plugin"),
            ("migration", "shopware", "PHP"),
            ("app-script", "shopware", "App"),
            ("admin-module", "shopware", "Administration"),
            ("cms-element", "shopware", "Administration"),
            ("controller", "symfony", "Symfony"),
        ] {
            assert_eq!(category(&definition(kind, family)), expected);
        }
    }

    #[test]
    fn form_opens_without_generating_or_writing_files() {
        let mock = setup();
        let mut plugin = Shopware::default();
        plugin
            .run_command("new-plugin", &mock.invocation(), None)
            .unwrap();
        assert_eq!(mock.revealed_views(), vec![FORM]);
        let messages = mock.view_messages();
        let init: Value = serde_json::from_str(&messages.last().unwrap().1).unwrap();
        assert_eq!(init["category"], "Plugin");
        assert_eq!(init["categories"], json!(CATEGORIES));
        assert_eq!(init["scaffolds"][0]["key"], "shopware:plugin");
        assert_eq!(mock.language_server_requests().len(), 1);
        assert!(plugin.pending.is_none());
    }

    #[test]
    fn platform_tree_has_original_labels_and_registered_shopware_icons() {
        let mock = setup();
        let mut plugin = Shopware::default();
        plugin
            .run_command("platform", &mock.invocation(), None)
            .unwrap();
        let view = plugin.render(PLATFORM, None, &mock.invocation()).unwrap();
        let Body::Tree(items) = view.body else {
            panic!("expected native tree")
        };
        assert_eq!(items[0].label, "Generate");
        assert_eq!(items[1].label, "Plugin");
        assert_eq!(items[2].label, "Plugin Skeleton…");
        assert_eq!(items[2].icon.as_deref(), Some(SHOPWARE_ICON));
        plugin
            .handle(
                PLATFORM,
                ViewEvent::Activate("shopware:plugin".into()),
                &mock.invocation(),
            )
            .unwrap();
        assert_eq!(mock.revealed_views().last().unwrap(), FORM);
    }

    #[test]
    fn stale_form_and_unknown_generator_cannot_reach_the_server() {
        let mock = setup();
        let mut plugin = Shopware::default();
        plugin
            .run_command("new-file", &mock.invocation(), None)
            .unwrap();
        let mut input = submission();
        input.session = 0;
        assert!(
            plugin
                .submit_scaffold(&mock.invocation().project().unwrap(), input)
                .is_err()
        );
        let mut input = submission();
        input.kind = "arbitrary".into();
        assert!(
            plugin
                .submit_scaffold(&mock.invocation().project().unwrap(), input)
                .is_err()
        );
        assert_eq!(mock.language_server_requests().len(), 1);
    }

    #[test]
    fn target_directory_must_exist_inside_the_invoking_project() {
        let mock = setup();
        let project = mock.invocation().project().unwrap();
        let scaffold = definition("plugin", "shopware");
        for path in [
            "/outside",
            "/project/../outside",
            "/project/missing",
            "/project/composer.json",
        ] {
            let mut input = submission();
            input.directory = path.into();
            assert!(parameters(&project, &scaffold, &input).is_err(), "{path}");
        }
        assert!(parameters(&project, &scaffold, &submission()).is_ok());
    }

    #[test]
    fn backend_checks_required_fields_choices_and_integer_types() {
        let mock = setup();
        let project = mock.invocation().project().unwrap();
        let mut scaffold = definition("scheduled-task", "shopware");
        scaffold.options = serde_json::from_value(json!([
            {"name":"interval","label":"Interval","type":"integer","required":true},
            {"name":"mode","label":"Mode","type":"enum","choices":["one","two"]}
        ]))
        .unwrap();
        let mut input = submission();
        for options in [
            json!({}),
            json!({"interval":"300"}),
            json!({"interval":300,"mode":"other"}),
            json!({"interval":300,"unexpected":true}),
        ] {
            input.options = serde_json::from_value(options).unwrap();
            assert!(parameters(&project, &scaffold, &input).is_err());
        }
        input.options = serde_json::from_value(json!({"interval":300,"mode":"two"})).unwrap();
        assert_eq!(
            parameters(&project, &scaffold, &input).unwrap()["interval"],
            300
        );
    }

    #[test]
    fn changed_source_and_another_project_cannot_reuse_a_form() {
        let mock = setup();
        let mut plugin = Shopware::default();
        plugin
            .run_command("new-file", &mock.invocation(), None)
            .unwrap();
        mock.add_file("/project/composer.json", "changed");
        assert!(
            plugin
                .submit_scaffold(&mock.invocation().project().unwrap(), submission())
                .is_err()
        );
        mock.set_project_root(Some("/other-project"));
        assert!(
            plugin
                .submit_scaffold(&mock.invocation().project().unwrap(), submission())
                .is_err()
        );
        assert_eq!(mock.language_server_requests().len(), 1);
    }

    #[test]
    fn unsupported_projects_never_load_or_show_shopware_generators() {
        let mock = setup();
        mock.add_file(
            "/project/composer.json",
            r#"{"require":{"symfony/framework-bundle":"*"}}"#,
        );
        let mut plugin = Shopware::default();
        assert!(
            plugin
                .run_command("platform", &mock.invocation(), None)
                .is_err()
        );
        assert!(matches!(
            plugin
                .render(PLATFORM, None, &mock.invocation())
                .unwrap()
                .body,
            Body::Message(_)
        ));
        assert!(mock.language_server_requests().is_empty());
    }

    #[test]
    fn app_form_opens_without_a_composer_file_or_editor() {
        let mock = setup();
        mock.set_project_root(Some("/app"));
        mock.add_file("/app/manifest.xml", "<manifest xsi:noNamespaceSchemaLocation=\"https://www.shopware.com/schemas/app/manifest-1.0.xsd\"/>");
        let mut plugin = Shopware::default();
        plugin
            .run_command("new-app", &mock.invocation(), None)
            .unwrap();
        assert_eq!(mock.revealed_views(), vec![FORM]);
        assert_eq!(plugin.ui.sessions["/app"].doc.path, "/app/manifest.xml");
    }
}
