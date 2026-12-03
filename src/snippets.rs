use crate::{edits, protocol, twig};
use openidea_plugin::{
    Error, PickItem, Position, Project, Range, TextEdit, file_actions::FileAction, host,
    providers::Document, text,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub fn administration(doc: &Document) -> bool {
    doc.path.replace('\\', "/").contains("/app/administration/")
}
fn domain(doc: &Document) -> &'static str {
    if administration(doc) {
        "admin"
    } else {
        "storefront"
    }
}

pub fn usage(doc: &Document, key: &str) -> String {
    let escaped = key.replace('\\', "\\\\").replace('\'', "\\'");
    match doc.language.as_str() {
        "twig" if administration(doc) => format!("{{{{ $t('{escaped}') }}}}"),
        "twig" => format!("{{{{ '{escaped}'|trans|sw_sanitize }}}}"),
        "javascript" | "typescript" | "vue" => format!("this.$t('{escaped}')"),
        _ => format!("'{escaped}'"),
    }
}

fn vue_template(doc: &Document, before: &str) -> bool {
    doc.language == "vue"
        && before
            .rfind("<template")
            .is_some_and(|start| before.rfind("</template").is_none_or(|end| start > end))
}

pub fn reference(doc: &Document, key: &str, selection: Range) -> Result<String, Error> {
    selected_text(doc, selection)?;
    let before =
        &doc.text[..text::offset(&doc.text, selection.start).ok_or("Invalid selection")?];
    let escaped = key.replace('\\', "\\\\").replace('\'', "\\'");
    let in_expression = [("{{", "}}"), ("{%", "%}")].iter().any(|(open, close)| {
        before
            .rfind(open)
            .is_some_and(|start| before.rfind(close).is_none_or(|end| start > end))
    });
    if doc.language == "twig" && in_expression {
        return Ok(if administration(doc) {
            format!("$t('{escaped}')")
        } else {
            format!("'{escaped}'|trans|sw_sanitize")
        });
    }
    if vue_template(doc, before) {
        return Ok(if in_expression || inside_html_tag(before) {
            format!("$t('{escaped}')")
        } else {
            format!("{{{{ $t('{escaped}') }}}}")
        });
    }
    Ok(usage(doc, key))
}

fn inside_html_tag(before: &str) -> bool {
    before
        .rfind('<')
        .is_some_and(|start| before.rfind('>').is_none_or(|end| start > end))
}

fn extraction_default(doc: &Document, selection: Range, selected: &str) -> Result<String, Error> {
    if selected.is_empty() {
        return Ok(String::new());
    }
    let before =
        &doc.text[..text::offset(&doc.text, selection.start).ok_or("Invalid selection")?];
    if doc.language == "twig" || vue_template(doc, before) {
        if inside_html_tag(before)
            || selected.contains(['<', '>'])
            || selected.contains("{{")
            || selected.contains("{%")
            || [("{{", "}}"), ("{%", "%}")].iter().any(|(open, close)| {
                before
                    .rfind(open)
                    .is_some_and(|start| before.rfind(close).is_none_or(|end| start > end))
            })
        {
            return Err(Error::Invalid(
                "Select visible template text outside HTML and Twig tags to extract a translation."
                    .into(),
            ));
        }
        return Ok(selected.into());
    }
    let bytes = selected.as_bytes();
    if bytes.len() < 2
        || ![b'\'', b'"', b'`'].contains(&bytes[0])
        || bytes[0] != bytes[bytes.len() - 1]
        || selected.contains("${")
    {
        return Err(Error::Invalid("Select a complete static string including its quotes to extract a JavaScript translation.".into()));
    }
    Ok(selected[1..selected.len() - 1].to_owned())
}

pub fn insert(project: &Project, doc: &Document, selection: Range) -> Result<FileAction, Error> {
    let entries = protocol::list(
        project,
        &format!("shopware/snippet/{}/all", domain(doc)),
        Value::Null,
    )?;
    if entries.is_empty() {
        return Err("No translations indexed yet. Add snippet JSON files in your plugin or wait for indexing.".into());
    }
    let items: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, v)| {
            PickItem::new(&i.to_string(), crate::field(v, "key"))
                .description(crate::field(v, "text"))
        })
        .collect();
    let selected = host::pick("Insert translation", &items)?.ok_or(Error::Cancelled)?;
    let entry = entries
        .get(
            selected
                .parse::<usize>()
                .map_err(|_| Error::Invalid("Invalid translation choice".into()))?,
        )
        .ok_or("Invalid translation choice")?;
    twig::ensure_unchanged(project, doc)?;
    Ok(FileAction {
        title: "Shopware: Insert Translation".into(),
        kind: Some("refactor.rewrite".into()),
        edits: vec![(
            doc.path.clone(),
            vec![TextEdit {
                range: selection,
                text: reference(doc, crate::field(entry, "key"), selection)?,
            }],
        )],
        open: Some(doc.path.clone()),
        ..Default::default()
    })
}

#[derive(Serialize, Deserialize)]
struct SnippetFile {
    path: String,
    name: String,
    value: String,
}
#[derive(Deserialize)]
struct Files {
    paths: Option<Vec<SnippetFile>>,
}

pub fn create(project: &Project, doc: &Document, selection: Range) -> Result<FileAction, Error> {
    let selected_text = selected_text(doc, selection)?;
    let default_value = extraction_default(doc, selection, &selected_text)?;
    let key = host::input("Translation key, for example myPlugin.product.title", None)?
        .ok_or(Error::Cancelled)?;
    if !valid_key(&key) {
        return Err(Error::Invalid("Use a dotted translation key containing letters, digits, hyphens and underscores; each segment must be nonempty.".into()));
    }
    let possible: Files = protocol::request(
        project,
        &format!("shopware/snippet/{}/getPossibleSnippetFiles", domain(doc)),
        json!({"fileUri":edits::file_uri(&doc.path)?}),
    )?;
    let mut files = possible.paths.unwrap_or_default();
    if files.is_empty() {
        return Err("No snippet files were found for this plugin. Open a file inside its Resources directory.".into());
    }
    let items: Vec<_> = files
        .iter()
        .enumerate()
        .map(|(i, file)| PickItem::new(&i.to_string(), &file.name).description(&file.path))
        .collect();
    let choices = host::pick_many("Choose translation files", &items)?
        .filter(|s| !s.is_empty())
        .ok_or(Error::Cancelled)?;
    let root = project.root()?;
    let mut translations = Vec::new();
    let mut previous = default_value;
    for choice in choices {
        let file = files
            .get_mut(
                choice
                    .parse::<usize>()
                    .map_err(|_| Error::Invalid("Invalid snippet file".into()))?,
            )
            .ok_or("Invalid snippet file")?;
        let path = edits::within_root(&root, &edits::file_uri(&file.path)?)?;
        let value = host::input(&format!("{} — {key}", file.name), Some(&previous))?
            .ok_or(Error::Cancelled)?;
        if value.trim().is_empty() {
            return Err(Error::Invalid(
                "The translation value cannot be empty.".into(),
            ));
        }
        if project.exists(&path)? {
            let source = project.read_file(&path)?;
            let existing: Value = serde_json::from_str(&source).map_err(|_| {
                Error::Invalid(format!(
                    "{} contains invalid JSON. Fix it before creating a translation.",
                    file.name
                ))
            })?;
            let existing = key
                .split('.')
                .try_fold(&existing, |value, part| value.get(part));
            if existing.is_some()
                && !host::confirm(
                    "Replace existing translation?",
                    &format!("{key} already exists in {}. Replace that value?", file.name),
                )?
            {
                return Err(Error::Cancelled);
            }
        }
        file.value = value.clone();
        previous = value;
        translations.push(json!({"path":path,"name":file.name,"value":file.value}));
    }
    twig::ensure_unchanged(project, doc)?;
    let response: Value = protocol::request(
        project,
        &format!("shopware/snippet/{}/create", domain(doc)),
        json!({"fileUri":edits::file_uri(&doc.path)?,"snippetKey":key,"snippets":translations}),
    )?;
    let mut action = edits::action_from_response(&root, &response, "Shopware: Create Translation")?;
    if !selected_text.is_empty() {
        action.edits.push((
            doc.path.clone(),
            vec![TextEdit {
                range: selection,
                text: reference(doc, &key, selection)?,
            }],
        ));
        action.open = Some(doc.path.clone());
    }
    Ok(action)
}

pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

pub fn selected_text(doc: &Document, range: Range) -> Result<String, Error> {
    let start = text::offset(&doc.text, range.start).ok_or("Invalid selection start")?;
    let end = text::offset(&doc.text, range.end).ok_or("Invalid selection end")?;
    if start > end
        || text::position(&doc.text, start) != range.start
        || text::position(&doc.text, end) != range.end
    {
        return Err(Error::Invalid(
            "The selection must align with complete UTF-16 characters.".into(),
        ));
    }
    Ok(doc.text[start..end].to_owned())
}

pub fn action_data(kind: &str, range: Range) -> String {
    json!({"kind":kind,"start":{"line":range.start.line,"character":range.start.character},"end":{"line":range.end.line,"character":range.end.character}}).to_string()
}

pub fn range_from_data(data: &str) -> Result<(String, Range), Error> {
    let value: Value =
        serde_json::from_str(data).map_err(|_| Error::Invalid("Invalid action data".into()))?;
    let position = |key: &str| -> Result<Position, Error> {
        let number = |field: &str| {
            value[key][field]
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| Error::Invalid("Invalid action position".into()))
        };
        Ok(Position {
            line: number("line")?,
            character: number("character")?,
        })
    };
    Ok((
        value["kind"].as_str().ok_or("Missing action kind")?.into(),
        Range {
            start: position("start")?,
            end: position("end")?,
        },
    ))
}
