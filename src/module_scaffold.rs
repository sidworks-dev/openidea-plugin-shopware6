//! Compose the upstream module and component generators into a usable module.
//! The server's module skeleton references an index component but does not
//! generate it or register its locale files. Keep those pieces in one action.
use crate::{edits, protocol};
use openidea_plugin::{Error, Project};
use serde_json::{Value, json};

pub fn complete(project: &Project, params: &Value, mut module: Value) -> Result<Value, Error> {
    let root = project.root()?;
    edits::action_from_response(&root, &module, "Administration module")?;
    let directory = params["directoryUri"]
        .as_str()
        .ok_or("Missing module directory")?
        .trim_end_matches('/');
    let name = params["name"].as_str().ok_or("Missing module name")?;
    let component_name = format!("{name}-index");
    let component: Value = protocol::request(
        project,
        "shopware/scaffold/create",
        json!({
            "kind":"admin-component", "directoryUri":directory, "name":component_name,
            "mode":"register", "generateTwig":true, "generateScss":true,
        }),
    )?;
    edits::action_from_response(&root, &component, "Administration index component")?;
    let main_uri = format!("{directory}/main.js");
    let primary_uri = module["primaryFileUri"]
        .as_str()
        .ok_or("Missing module entry point")?
        .to_owned();
    let changes = module["edit"]["documentChanges"]
        .as_array_mut()
        .ok_or("Unsupported module edit format; no files were changed")?;
    let mut enriched = false;
    for change in changes.iter_mut() {
        if change["textDocument"]["uri"] != primary_uri {
            continue;
        }
        let edits = change["edits"]
            .as_array_mut()
            .ok_or("Missing module edits")?;
        if edits.len() != 1
            || edits[0]["range"]
                != json!({"start":{"line":0,"character":0},"end":{"line":0,"character":0}})
        {
            return Err("Unsupported generated module format; no files were changed".into());
        }
        let source = edits[0]["newText"]
            .as_str()
            .ok_or("Missing module source")?;
        let marker = format!("Module.register('{name}', {{\n");
        if source.matches(&marker).count() != 1 {
            return Err("Unsupported module registration format; no files were changed".into());
        }
        let navigation = json!([{
            "id":name, "label":format!("{name}.general.title"),
            "path":format!("{}.index",name.replace('-',".")),
            "icon":params.get("icon").and_then(Value::as_str).unwrap_or("regular-cube"),
            "color":params.get("color").and_then(Value::as_str).unwrap_or("#189EFF"),
            "position":100,
        }]);
        let source = source.replacen(
            &marker,
            &format!(
                "{marker}    snippets: {{ 'en-GB': enGB, 'de-DE': deDE }},\n    navigation: {},\n",
                serde_json::to_string(&navigation).unwrap()
            ),
            1,
        );
        edits[0]["newText"] = json!(format!(
            "import '../../component/{component_name}';\nimport enGB from './snippet/en-GB.json';\nimport deDE from './snippet/de-DE.json';\n\n{source}"
        ));
        enriched = true;
    }
    if !enriched {
        return Err("No generated module registration found; no files were changed".into());
    }
    for change in component["edit"]["documentChanges"]
        .as_array()
        .ok_or("Unsupported component edit format")?
    {
        // The module generator already registers itself in main.js. Its new
        // component is imported from the module, so avoid a second main.js edit.
        if change["uri"] == main_uri || change["textDocument"]["uri"] == main_uri {
            continue;
        }
        changes.push(change.clone());
    }
    edits::action_from_response(&root, &module, "Administration module")?;
    Ok(module)
}
