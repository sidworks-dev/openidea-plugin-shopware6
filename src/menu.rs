//! A single Shopware entry point. Context menus expose sections; the status
//! menu uses the host's supported headers and real separators.
use super::*;
use openidea_plugin::{StatusItem, StatusMenuEntry};

pub const SECTIONS: [(&str, &str, &str); 4] = [
    ("twig-tools", "Twig", "file-code"),
    ("translation-tools", "Translations", "file-json"),
    ("project-tools", "Project", "folder-open"),
    ("developer-tools", "Development", "terminal"),
];

pub fn actions(section: &str, invocation: &Invocation) -> Vec<(&'static str, &'static str)> {
    match section {
        "twig-tools" => {
            let mut items = vec![("find-template", "Find Twig Template…")];
            if let Some(editor) = invocation.editor().filter(|e| e.language() == "twig") {
                if editor
                    .document()
                    .is_ok_and(|doc| twig::has_parent(&doc.text))
                {
                    items.extend([
                        ("parent-blocks", "Override Parent Twig Blocks…"),
                        ("open-parent", "Open Parent Twig Template…"),
                    ]);
                } else {
                    items.push(("add-parent", "Add Parent Twig Template…"));
                }
                items.push(("compare-block", "Compare Versioned Twig Block…"));
            }
            items
        }
        "translation-tools" => {
            let mut items = vec![
                ("storefront-snippets", "Browse Storefront Snippets…"),
                ("admin-snippets", "Browse Administration Snippets…"),
            ];
            if invocation.editor().is_some_and(|e| {
                ["twig", "javascript", "typescript", "vue", "php"].contains(&e.language().as_str())
            }) {
                items.push(("insert-translation", "Insert Translation…"));
            }
            items
        }
        "project-tools" => vec![
            ("project-overview", "Project Overview"),
            ("routes", "Browse Routes…"),
            ("service", "Locate Service…"),
            ("extensions", "Browse Extensions…"),
        ],
        "developer-tools" => vec![
            ("console", "Run Console Task…"),
            ("status", "Server Status and Capabilities"),
            ("reindex", "Rebuild Index"),
            ("documentation", "Documentation"),
        ],
        _ => vec![],
    }
}

pub fn pick(section: &str, invocation: &Invocation) -> Result<String, Error> {
    let title = SECTIONS
        .iter()
        .find(|(id, _, _)| *id == section)
        .map(|(_, title, _)| *title)
        .ok_or("Unknown Shopware section")?;
    let items = actions(section, invocation)
        .into_iter()
        .map(|(id, label)| PickItem::new(id, label))
        .collect::<Vec<_>>();
    host::pick(&format!("Shopware — {title}"), &items)?.ok_or(Error::Cancelled)
}

pub fn entries(invocation: &Invocation) -> Vec<StatusMenuEntry> {
    let mut items = vec![
        StatusMenuEntry::Header("Generate".into()),
        StatusMenuEntry::action("New File…", "new-file"),
        StatusMenuEntry::action("New Administration Module…", "new-admin-module"),
    ];
    for (id, label) in [
        ("new-plugin", "Plugin…"),
        ("new-php", "PHP…"),
        ("new-app", "App…"),
        ("new-administration", "Administration…"),
        ("new-symfony", "Symfony…"),
    ] {
        items.push(StatusMenuEntry::action(label, id));
    }
    for (section, title, _) in SECTIONS {
        items.push(StatusMenuEntry::Separator);
        items.push(StatusMenuEntry::Header(title.into()));
        items.extend(
            actions(section, invocation)
                .into_iter()
                .map(|(id, label)| StatusMenuEntry::action(label, id)),
        );
    }
    items
}

pub fn refresh(invocation: &Invocation) {
    if invocation
        .project()
        .is_some_and(|p| project_scope::supported(&p))
    {
        let _ = host::set_window_status_item_menu(
            "shopware",
            &StatusItem {
                text: "Shopware".into(),
                tooltip: Some("Generate · Twig · Translations · Project · Development".into()),
                command: None,
            },
            &entries(invocation),
        );
    } else {
        let _ = host::remove_window_status_item("shopware");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;
    #[test]
    fn central_menu_has_native_headers_and_separators_between_sections() {
        let mock = MockHost::install();
        let items = entries(&mock.invocation());
        assert_eq!(
            items
                .iter()
                .filter(|i| matches!(i, StatusMenuEntry::Separator))
                .count(),
            4
        );
        let headers: Vec<_> = items
            .iter()
            .filter_map(|i| {
                if let StatusMenuEntry::Header(h) = i {
                    Some(h.as_str())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            headers,
            vec!["Generate", "Twig", "Translations", "Project", "Development"]
        );
        assert!(!matches!(items.last(), Some(StatusMenuEntry::Separator)));
    }
    #[test]
    fn twig_section_omits_editor_only_actions_without_a_twig_editor() {
        let mock = MockHost::install();
        assert_eq!(
            actions("twig-tools", &mock.invocation()),
            vec![("find-template", "Find Twig Template…")]
        );
        assert_eq!(actions("translation-tools", &mock.invocation()).len(), 2);
    }

    #[test]
    fn status_menu_is_removed_when_the_window_is_no_longer_a_shopware_project() {
        let mock = MockHost::install().with_capabilities(&["project.read"]);
        mock.set_project_root(Some("/project"));
        mock.add_file(
            "/project/composer.json",
            r#"{"require":{"shopware/core":"*"}}"#,
        );
        refresh(&mock.invocation());
        assert_eq!(mock.status_items()["shopware"].text, "Shopware");
        assert!(
            mock.status_menu("shopware")
                .iter()
                .any(|entry| matches!(entry, StatusMenuEntry::Separator))
        );
        mock.add_file(
            "/project/composer.json",
            r#"{"require":{"symfony/framework-bundle":"*"}}"#,
        );
        refresh(&mock.invocation());
        assert!(!mock.status_items().contains_key("shopware"));
    }
}
