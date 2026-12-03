use openidea_plugin::{ContextValue, Error, Project, host, providers::Document};
use serde_json::Value;

// Keep these in sync with the workspaceContains predicates in plugin.toml.
// The workbench evaluates them per project even before an editor is opened.
pub const INSTALLED_CORE_MARKERS: &[&str] = &[
    "vendor/shopware/core/Kernel.php",
    "vendor/shopware/platform/src/Core/Kernel.php",
];

pub fn supported(project: &Project) -> bool {
    let Ok(root) = project.root() else {
        return false;
    };
    let composer = project
        .read_file(&format!("{root}/composer.json"))
        .ok()
        .and_then(|source| serde_json::from_str::<Value>(&source).ok());
    if composer.is_some_and(|composer| {
        composer["type"] == "shopware-platform-plugin"
            || composer["extra"]["shopware-plugin-class"].is_string()
            || [
                "shopware/core",
                "shopware/storefront",
                "shopware/administration",
                "shopware/platform",
                "shopware/production",
                "shopware/development",
            ]
            .contains(&composer["name"].as_str().unwrap_or(""))
            || ["require", "require-dev"].iter().any(|key| {
                composer[key]
                    .as_object()
                    .is_some_and(|deps| deps.keys().any(|name| name.starts_with("shopware/")))
            })
    }) {
        return true;
    }
    if INSTALLED_CORE_MARKERS
        .iter()
        .any(|path| project.exists(&format!("{root}/{path}")).unwrap_or(false))
    {
        return true;
    }
    project
        .read_file(&format!("{root}/manifest.xml"))
        .is_ok_and(|manifest| {
            manifest.contains("shopware")
                && manifest.contains("manifest-")
                && manifest.contains(".xsd")
        })
}

pub fn document_supported(doc: &Document) -> bool {
    host::project_of(&doc.path).is_some_and(|project| supported(&project))
}

pub fn refresh(project: Option<&Project>) -> Result<(), Error> {
    host::set_context("active", ContextValue::Flag(project.is_some_and(supported)))
}
