use crate::{block_at, document_project, edits, protocol};
use openidea_plugin::{
    ContentDiff, Error, PickItem, Project, Range, TextEdit, file_actions::FileAction, host,
    providers::Document, text,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Blocks {
    parent: String,
    blocks: Option<Vec<String>>,
}
#[derive(Deserialize)]
struct Templates {
    templates: Option<Vec<String>>,
}
#[derive(Deserialize)]
struct Generated {
    content: String,
}

pub fn storefront(doc: &Document) -> bool {
    doc.language == "twig"
        && doc
            .path
            .replace('\\', "/")
            .contains("/Resources/views/storefront/")
}

pub fn has_parent(source: &str) -> bool {
    // Affordance detection only; the server parses and validates the actual
    // inheritance, including unsaved edits, when the action is selected.
    source.split("{%").skip(1).any(|tag| {
        matches!(
            tag.trim_start_matches('-').split_whitespace().next(),
            Some("extends" | "sw_extends")
        )
    })
}

pub fn parent_blocks(project: &Project, doc: &Document) -> Result<FileAction, Error> {
    let params = json!({"fileUri": edits::file_uri(&doc.path)?, "source": doc.text});
    let candidates: Blocks = protocol::request(
        project,
        "shopware/symfony/twig/blocks/candidates",
        params.clone(),
    )?;
    if candidates.parent.is_empty() {
        return Err("This template has no static extends or sw_extends declaration. Add a parent template first.".into());
    }
    let blocks = candidates.blocks.unwrap_or_default();
    if blocks.is_empty() {
        return Err(format!("No additional blocks found in {}. The blocks may already be overridden; otherwise wait for indexing or check the parent path.", candidates.parent).into());
    }
    let items: Vec<_> = blocks
        .iter()
        .map(|name| PickItem::new(name, name))
        .collect();
    let selected = host::pick_many(
        &format!("Override blocks from {}", candidates.parent),
        &items,
    )?
    .filter(|s| !s.is_empty())
    .ok_or(Error::Cancelled)?;
    ensure_unchanged(project, doc)?;
    let generated: Generated = protocol::request(
        project,
        "shopware/symfony/twig/blocks/generate",
        json!({
            "fileUri": edits::file_uri(&doc.path)?, "source": doc.text, "selectedBlocks": selected,
        }),
    )?;
    ensure_unchanged(project, doc)?;
    let newline = if doc.text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let content = generated
        .content
        .replace("$0", "")
        .replace("\r\n", "\n")
        .replace('\n', newline);
    let separator = if doc.text.is_empty() || doc.text.ends_with(&format!("{newline}{newline}")) {
        "".into()
    } else if doc.text.ends_with(newline) {
        newline.to_string()
    } else {
        format!("{newline}{newline}")
    };
    insert(
        doc,
        text::position(&doc.text, doc.text.len()),
        format!("{separator}{content}"),
        "Shopware: Override Parent Twig Blocks",
    )
}

pub fn add_parent(project: &Project, doc: &Document) -> Result<FileAction, Error> {
    if has_parent(&doc.text) {
        return Err("This template already contains an extends declaration. Edit its parent path or use Override Parent Twig Blocks.".into());
    }
    let candidates: Templates = protocol::request(
        project,
        "shopware/symfony/twig/extends/candidates",
        json!({"fileUri": edits::file_uri(&doc.path)?, "source": doc.text}),
    )?;
    let templates = candidates.templates.unwrap_or_default();
    if templates.is_empty() {
        return Err("No parent templates found yet. Wait for indexing or check that the project's vendor dependencies are available.".into());
    }
    let items: Vec<_> = templates
        .iter()
        .map(|name| PickItem::new(name, name))
        .collect();
    let selected = host::pick("Choose parent Twig template", &items)?.ok_or(Error::Cancelled)?;
    ensure_unchanged(project, doc)?;
    let generated: Generated = protocol::request(
        project,
        "shopware/symfony/twig/extends/generate",
        json!({"fileUri": edits::file_uri(&doc.path)?, "source": doc.text, "template": selected}),
    )?;
    ensure_unchanged(project, doc)?;
    let mut content = generated.content;
    if storefront(doc) {
        content = content.replacen("{% extends ", "{% sw_extends ", 1);
    }
    if doc.text.contains("\r\n") {
        content = content.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    insert(
        doc,
        Default::default(),
        content,
        "Shopware: Add Parent Twig Template",
    )
}

fn insert(
    doc: &Document,
    at: openidea_plugin::Position,
    content: String,
    title: &str,
) -> Result<FileAction, Error> {
    if content.trim().is_empty() {
        return Err("The language server returned no generated content.".into());
    }
    Ok(FileAction {
        title: title.into(),
        kind: Some("refactor.rewrite".into()),
        edits: vec![(
            doc.path.clone(),
            vec![TextEdit {
                range: Range { start: at, end: at },
                text: content,
            }],
        )],
        open: Some(doc.path.clone()),
        ..Default::default()
    })
}

pub fn ensure_unchanged(project: &Project, doc: &Document) -> Result<(), Error> {
    if project.read_file(&doc.path)? != doc.text {
        return Err(Error::Stale);
    }
    Ok(())
}

pub fn compare_block(project: &Project, doc: &Document, line: u32) -> Result<(), Error> {
    let block = block_at(&doc.text, line)
        .ok_or("Place the caret on a Twig block declaration to compare its versions.")?;
    let result: Value = protocol::request(
        project,
        "shopware/twig/getBlockDiff",
        json!({"textUri": edits::file_uri(&doc.path)?, "blockName": block}),
    )?;
    if let Some(message) = result["message"].as_str() {
        return Err(format!(
            "{message}. Historical comparison requires a versioned Shopware core block."
        )
        .into());
    }
    let original = result["originalContent"]
        .as_str()
        .ok_or("The server returned no historical block content.")?;
    let current = result["currentContent"]
        .as_str()
        .ok_or("The server returned no current block content.")?;
    host::open_diff(
        &ContentDiff {
            left: original.into(),
            right: current.into(),
            left_label: Some(format!(
                "Shopware {}",
                result["originalVersion"].as_str().unwrap_or("original")
            )),
            right_label: Some(format!(
                "Shopware {}",
                result["currentVersion"].as_str().unwrap_or("current")
            )),
            title: Some(format!("Upstream versions of {block}")),
        },
        Some(&doc.path),
    )
}

pub fn find_template(project: &Project, query: Option<&str>) -> Result<(), Error> {
    let query = match query {
        Some(q) => q.to_owned(),
        None => host::input("Template name or part of its path", None)?.ok_or(Error::Cancelled)?,
    };
    if query.trim().is_empty() {
        return Err(Error::Invalid(
            "Enter part of a template name, for example cms-block-text.".into(),
        ));
    }
    let templates = protocol::list(
        project,
        "shopware/symfony/analytics/twig/templateUsages",
        json!({"template":query}),
    )?;
    let mut locations = Vec::new();
    for template in templates {
        for file in template["files"].as_array().into_iter().flatten() {
            locations.push(json!({"label":template["template"], "description":file["fileUri"], "uri":file["fileUri"], "line":file["line"]}));
        }
    }
    crate::choose_location(
        project,
        "Twig template definitions",
        &locations,
        crate::generic_item,
    )
}

pub fn open_parent(project: &Project, doc: &Document) -> Result<(), Error> {
    let candidates: Blocks = protocol::request(
        project,
        "shopware/symfony/twig/blocks/candidates",
        json!({"fileUri":edits::file_uri(&doc.path)?,"source":doc.text}),
    )?;
    if candidates.parent.is_empty() {
        return Err(
            "This template has no parent declaration. Use Add Parent Twig Template first.".into(),
        );
    }
    find_template(project, Some(&candidates.parent))
}

pub fn create_action(doc: &Document, id: &str) -> Result<FileAction, Error> {
    let project = document_project(doc)?;
    protocol::catalog(&project)?;
    match id {
        "parent-blocks" => parent_blocks(&project, doc),
        "add-parent" => add_parent(&project, doc),
        _ => Err(Error::Invalid("Unknown Twig action".into())),
    }
}
