use crate::protocol;
use openidea_plugin::{
    ContentTab, Error, PickItem, Project,
    host::{self, Command},
};
use serde_json::Value;
use std::hash::{Hash, Hasher};

pub fn overview(project: &Project) -> Result<(), Error> {
    let root = project.root()?;
    let composer = read_json(project, "composer.json").unwrap_or(Value::Null);
    let lock = read_json(project, "composer.lock").unwrap_or(Value::Null);
    let mut content = format!(
        "# Shopware project\n\nProject: `{}`\n\nRoot: `{root}`\n\n",
        composer["name"].as_str().unwrap_or("unnamed")
    );
    content.push_str("## Environment\n\n");
    let ddev_path = if project.exists(".ddev/config.yml")? {
        ".ddev/config.yml"
    } else {
        ".ddev/config.yaml"
    };
    for (label, path) in [
        ("Vendor autoloader", "vendor/autoload.php"),
        ("Console", "bin/console"),
        ("DDEV configuration", ddev_path),
        ("Committed LSP configuration", ".config/shopware/lsp.yaml"),
    ] {
        content.push_str(&format!(
            "- {label}: {} (`{path}`)\n",
            if project.exists(path)? {
                "available"
            } else {
                "not present"
            }
        ));
    }
    content.push_str("\n## Shopware versions\n\n");
    let mut found = false;
    for package in lock["packages"].as_array().into_iter().flatten() {
        let name = package["name"].as_str().unwrap_or("");
        if [
            "shopware/core",
            "shopware/storefront",
            "shopware/administration",
        ]
        .contains(&name)
        {
            found = true;
            content.push_str(&format!(
                "- `{name}`: `{}`\n",
                package["version"].as_str().unwrap_or("unknown")
            ));
        }
    }
    if !found {
        content.push_str("No installed Shopware versions were found in composer.lock. Open the complete Shopware project for full framework analysis.\n");
    }
    content.push_str("\n## Language server\n\n");
    match protocol::catalog(project) {
        Ok(catalog) => content.push_str(&format!(
            "Connected; integration protocol {}; {} scaffold types.\n",
            catalog.protocol_version,
            catalog.scaffolds.len()
        )),
        Err(error) => content.push_str(&format!(
            "{error}\n\nOpen a PHP or Twig file to start the language server.\n"
        )),
    }
    content.push_str("\n## Useful actions\n\nUse the Shopware status-bar menu or the Shopware context menu for Generate, Twig, Translations, Project and Development actions. Find Action also accepts `Shopware`.\n\nConsole actions use DDEV when this project contains .ddev/config.yaml; otherwise they use local PHP. Optional process permissions can be granted in the plugin's Permissions page.\n");
    host::open_content_tab(&ContentTab {
        key: "shopware-project".into(),
        title: "Shopware Project".into(),
        language: Some("markdown".into()),
        content,
        read_only: true,
        ..Default::default()
    })
}

fn read_json(project: &Project, path: &str) -> Result<Value, Error> {
    serde_json::from_str(&project.read_file(path)?)
        .map_err(|e| Error::Invalid(format!("{path}: {e}")))
}

pub fn console(project: &Project) -> Result<(), Error> {
    if !project.exists("bin/console")? {
        return Err("This project has no bin/console. Open the complete Shopware project to run console tasks.".into());
    }
    let tasks = [
        (
            "about",
            "Project information",
            "Show the Symfony and PHP environment",
        ),
        (
            "plugin:list",
            "List plugins",
            "Show installed plugins and activation state",
        ),
        (
            "plugin:refresh",
            "Refresh plugins",
            "Discover added and removed plugin packages",
        ),
        (
            "cache:clear",
            "Clear cache",
            "Rebuild the application cache",
        ),
        (
            "theme:compile",
            "Compile themes",
            "Compile Storefront theme assets",
        ),
        (
            "dal:refresh:index",
            "Rebuild DAL indexes",
            "Refresh database-backed entity indexes",
        ),
        ("debug:router", "Inspect routes", "List registered routes"),
        (
            "debug:container",
            "Inspect services",
            "List container services",
        ),
        (
            "custom",
            "Other console command…",
            "Enter a command and optional arguments",
        ),
    ];
    let items: Vec<_> = tasks
        .iter()
        .map(|(key, label, description)| PickItem::new(key, label).description(description))
        .collect();
    let choice = host::pick("Shopware console", &items)?.ok_or(Error::Cancelled)?;
    let (name, args) = if choice == "custom" {
        let name = host::input("Console command, for example plugin:refresh", None)?
            .ok_or(Error::Cancelled)?;
        if name.is_empty()
            || name.starts_with('-')
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '_' || c == '-')
        {
            return Err(Error::Invalid(
                "Enter a console command name without spaces or options.".into(),
            ));
        }
        let args = host::input_multiline(
            "Arguments, one per line (optional; do not add shell quotes)",
            Some(""),
        )?
        .ok_or(Error::Cancelled)?;
        (
            name,
            args.lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect::<Vec<_>>(),
        )
    } else {
        (choice, vec![])
    };
    let ddev = project.exists(".ddev/config.yaml")? || project.exists(".ddev/config.yml")?;
    let command = console_command(ddev, &name, &args);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    command.program.hash(&mut hasher);
    command.args.hash(&mut hasher);
    let key = format!("console-{:x}", hasher.finish());
    match host::open_terminal_session_in(&key, &format!("Shopware: {name}"), &command, "") {
        Err(Error::Denied(capability)) => {
            host::open_permissions()?;
            Err(format!("Allow {capability} in the plugin's Permissions page, then run this console action again.").into())
        }
        result => result.map(|_| ()),
    }
}

pub fn console_command(ddev: bool, name: &str, args: &[String]) -> Command {
    let command = if ddev {
        Command::new("ddev").args(["exec", "php", "bin/console"])
    } else {
        Command::new("php").arg("bin/console")
    };
    command.arg(name).args(args)
}
