//! Translate the server's edit plan to a native, atomic, undoable OpenIDEA action.
//! Destructive resource operations and versioned edits cannot be represented safely
//! by this SDK, so reject them before returning any operations to the host.
use openidea_plugin::{
    Error, Position, Range, TextEdit,
    file_actions::{FileAction, FileOperation},
};
use percent_encoding::percent_decode_str;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use url::Url;

pub fn file_uri(path: &str) -> Result<String, Error> {
    let path = path.replace('\\', "/");
    let path = if path.as_bytes().get(1) == Some(&b':') {
        format!("/{path}")
    } else {
        path
    };
    if !path.starts_with('/') || path.starts_with("//") {
        return Err(Error::Invalid("Expected a local absolute path".into()));
    }
    let mut uri = Url::parse("file:///").unwrap();
    uri.set_path(&path);
    Ok(uri.to_string())
}

pub fn local_path(uri: &str) -> Result<String, Error> {
    let uri = Url::parse(uri).map_err(|e| Error::Invalid(e.to_string()))?;
    if uri.scheme() != "file"
        || uri
            .host_str()
            .is_some_and(|s| !s.is_empty() && s != "localhost")
        || uri.query().is_some()
        || uri.fragment().is_some()
    {
        return Err(Error::Invalid("Expected a local file URI".into()));
    }
    let path = percent_decode_str(uri.path())
        .decode_utf8()
        .map_err(|e| Error::Invalid(e.to_string()))?
        .into_owned();
    if path.chars().any(char::is_control) || path.contains('\\') {
        return Err(Error::Invalid("Invalid file path".into()));
    }
    Ok(if path.as_bytes().get(2) == Some(&b':') {
        path[1..].into()
    } else {
        path
    })
}

pub fn within_root(root: &str, uri: &str) -> Result<String, Error> {
    let path = local_path(uri)?;
    let root = root.replace('\\', "/");
    let root = root.trim_end_matches('/');
    if path.split('/').any(|p| p == ".." || p == ".")
        || path
            .strip_prefix(root)
            .is_none_or(|rest| !rest.starts_with('/'))
    {
        return Err(Error::Invalid(format!(
            "Target is outside the project: {path}"
        )));
    }
    Ok(path)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LspEdit {
    range: LspRange,
    new_text: String,
}
#[derive(Deserialize)]
struct LspRange {
    start: LspPosition,
    end: LspPosition,
}
#[derive(Deserialize)]
struct LspPosition {
    line: u32,
    character: u32,
}

fn text_edits(value: &Value) -> Result<Vec<TextEdit>, Error> {
    let edits: Vec<LspEdit> =
        serde_json::from_value(value.clone()).map_err(|e| Error::Invalid(e.to_string()))?;
    edits
        .into_iter()
        .map(|edit| {
            let start = Position {
                line: edit.range.start.line,
                character: edit.range.start.character,
            };
            let end = Position {
                line: edit.range.end.line,
                character: edit.range.end.character,
            };
            if (start.line, start.character) > (end.line, end.character) {
                return Err(Error::Invalid("Reversed edit range".into()));
            }
            Ok(TextEdit {
                range: Range { start, end },
                text: edit.new_text,
            })
        })
        .collect()
}

pub fn action_from_response(
    root: &str,
    response: &Value,
    title: &str,
) -> Result<FileAction, Error> {
    let mut action = FileAction {
        title: title.into(),
        kind: Some("refactor.rewrite".into()),
        ..Default::default()
    };
    // Symfony's single-file scaffolds use a simpler response than Shopware's generators.
    if let (Some(uri), Some(content)) = (response["fileUri"].as_str(), response["content"].as_str())
    {
        let path = within_root(root, uri)?;
        action.operations.push(FileOperation::Create {
            path: path.clone(),
            text: content.into(),
            overwrite: false,
        });
        action.open = Some(path);
        return Ok(action);
    }
    let edit = response
        .get("edit")
        .and_then(Value::as_object)
        .ok_or_else(|| Error::Invalid("Server returned no workspace edit".into()))?;
    let mut created = BTreeSet::new();
    let mut edited = BTreeSet::new();
    if let Some(changes) = edit.get("documentChanges") {
        for change in changes.as_array().ok_or("Invalid documentChanges")? {
            if let Some(kind) = change.get("kind") {
                if kind != "create"
                    || change["options"]["overwrite"] == true
                    || change["options"]["ignoreIfExists"] == true
                {
                    return Err(Error::Invalid(
                        "This action cannot rename, delete, overwrite or silently skip files"
                            .into(),
                    ));
                }
                let path = within_root(root, change["uri"].as_str().ok_or("Missing create URI")?)?;
                if !created.insert(path.clone()) || edited.contains(&path) {
                    return Err(Error::Invalid(
                        "Duplicate or out-of-order file creation".into(),
                    ));
                }
                action.operations.push(FileOperation::Create {
                    path,
                    text: String::new(),
                    overwrite: false,
                });
            } else {
                let document = &change["textDocument"];
                if !document["version"].is_null() {
                    return Err(Error::Invalid(
                        "Versioned server edits require a newer adapter".into(),
                    ));
                }
                add_edits(
                    root,
                    document["uri"].as_str().ok_or("Missing document URI")?,
                    &change["edits"],
                    &mut action,
                    &mut edited,
                )?;
            }
        }
    }
    if let Some(changes) = edit.get("changes") {
        for (uri, edits) in changes.as_object().ok_or("Invalid changes")? {
            add_edits(root, uri, edits, &mut action, &mut edited)?;
        }
    }
    if action.operations.is_empty() && action.edits.is_empty() {
        return Err(Error::Invalid("Server returned an empty edit".into()));
    }
    if let Some(uri) = response["primaryFileUri"]
        .as_str()
        .or_else(|| response["uri"].as_str())
    {
        action.open = Some(within_root(root, uri)?);
    }
    Ok(action)
}

fn add_edits(
    root: &str,
    uri: &str,
    edits: &Value,
    action: &mut FileAction,
    seen: &mut BTreeSet<String>,
) -> Result<(), Error> {
    let path = within_root(root, uri)?;
    if !seen.insert(path.clone()) {
        return Err(Error::Invalid(
            "Multiple edit groups for one file are not supported".into(),
        ));
    }
    action.edits.push((path, text_edits(edits)?));
    Ok(())
}
