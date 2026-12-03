use super::*;
use openidea_plugin::{Position, mock::MockHost};

fn host() -> MockHost {
    let mock = MockHost::install().with_capabilities(&["project.read", "lsp:shopware-lsp"]);
    mock.set_project_root(Some("/project"));
    mock.add_file(
        "/project/composer.json",
        r#"{"require":{"shopware/core":"*"}}"#,
    );
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/integration/catalog",
        r#"{"protocolVersion":1,"scaffolds":[]}"#,
    );
    mock
}

#[test]
fn local_uris_roundtrip_spaces_unicode_and_windows_paths() {
    for path in ["/project/a b/ü#%.twig", "C:/project/a b/file.php"] {
        assert_eq!(
            edits::local_path(&edits::file_uri(path).unwrap()).unwrap(),
            path
        );
    }
    assert_eq!(
        edits::local_path(&edits::file_uri("C:\\project\\file.php").unwrap()).unwrap(),
        "C:/project/file.php"
    );
}

#[test]
fn server_paths_stay_in_the_project() {
    for uri in [
        "file:///project-evil/a.php",
        "file:///outside.php",
        "file://other/project/a.php",
        "https://example.com/a",
        "file:///project/a%00.php",
        "file:///project/%2e%2e/outside.php",
        "file:///project/a.php?query",
        "file:///project/a%5c..%5coutside.php",
    ] {
        assert!(edits::within_root("/project", uri).is_err(), "{uri}");
    }
    assert_eq!(
        edits::within_root("/project", "file:///project/src/a.php").unwrap(),
        "/project/src/a.php"
    );
}

#[test]
fn shopware_multi_file_scaffold_becomes_one_native_action() {
    let response = json!({"primaryFileUri":"file:///project/src/A.php", "edit":{"documentChanges":[
        {"kind":"create","uri":"file:///project/src/A.php"},
        {"textDocument":{"uri":"file:///project/src/A.php","version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"<?php"}]},
        {"kind":"create","uri":"file:///project/services.xml"}
    ]}});
    let action = edits::action_from_response("/project", &response, "Generate").unwrap();
    assert_eq!(action.operations.len(), 2);
    assert_eq!(action.edits[0].1[0].text, "<?php");
    assert_eq!(action.open.as_deref(), Some("/project/src/A.php"));
}

#[test]
fn symfony_single_file_response_is_create_without_overwrite() {
    let action = edits::action_from_response(
        "/project",
        &json!({"fileUri":"file:///project/A.php","content":"<?php"}),
        "Generate",
    )
    .unwrap();
    assert!(
        matches!(&action.operations[0], FileOperation::Create { text, overwrite:false, .. } if text == "<?php")
    );
}

#[test]
fn unsafe_or_unrepresentable_server_edits_fail_before_application() {
    let edits = [
        json!({"documentChanges":[{"kind":"delete","uri":"file:///project/a"}]}),
        json!({"documentChanges":[{"kind":"rename","oldUri":"file:///project/a","newUri":"file:///project/b"}]}),
        json!({"documentChanges":[{"kind":"create","uri":"file:///project/a","options":{"overwrite":true}}]}),
        json!({"documentChanges":[{"kind":"create","uri":"file:///project/a","options":{"ignoreIfExists":true}}]}),
        json!({"documentChanges":[{"textDocument":{"uri":"file:///project/a","version":2},"edits":[]}]}),
        json!({"documentChanges":[{"kind":"create","uri":"file:///project/a"},{"kind":"create","uri":"file:///project/a"}]}),
        json!({"changes":{"file:///outside":[]}}),
        json!({}),
    ];
    for edit in edits {
        assert!(
            edits::action_from_response("/project", &json!({"edit":edit}), "Edit").is_err(),
            "{edit}"
        );
    }
}

#[test]
fn preview_applies_utf16_positions_and_opens_diffs() {
    let mock = host();
    mock.add_file("/project/a.twig", "a😀b\n");
    mock.answer_next_prompt(Some(&["yes"]));
    let action = FileAction {
        title: "Preview".into(),
        edits: vec![(
            "/project/a.twig".into(),
            vec![openidea_plugin::TextEdit {
                range: Range {
                    start: Position {
                        line: 0,
                        character: 1,
                    },
                    end: Position {
                        line: 0,
                        character: 3,
                    },
                },
                text: "X".into(),
            }],
        )],
        ..Default::default()
    };
    preview(&mock.invocation().project().unwrap(), &action).unwrap();
    assert_eq!(mock.opened_diffs()[0].0.right.as_deref(), Some("aXb\n"));
    assert_eq!(
        mock.invocation()
            .project()
            .unwrap()
            .read_file("/project/a.twig")
            .unwrap(),
        "a😀b\n"
    );
}

#[test]
fn preview_cancellation_and_file_collisions_do_not_write() {
    let mock = host();
    let action = FileAction {
        operations: vec![FileOperation::Create {
            path: "/project/a".into(),
            text: "new".into(),
            overwrite: false,
        }],
        ..Default::default()
    };
    assert_eq!(
        preview(&mock.invocation().project().unwrap(), &action),
        Err(Error::Cancelled)
    );
    assert!(
        !mock
            .invocation()
            .project()
            .unwrap()
            .exists("/project/a")
            .unwrap()
    );
    mock.add_file("/project/a", "original");
    assert!(preview(&mock.invocation().project().unwrap(), &action).is_err());
}

#[test]
fn protocol_mismatch_and_missing_permission_are_explicit() {
    let mock = host();
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/integration/catalog",
        r#"{"protocolVersion":2,"scaffolds":[]}"#,
    );
    assert!(
        Shopware::default()
            .run_command("status", &mock.invocation(), None)
            .unwrap_err()
            .to_string()
            .contains("protocol 2")
    );
    let mock = mock.with_capabilities(&["project.read"]);
    assert!(matches!(
        Shopware::default().run_command("status", &mock.invocation(), None),
        Err(Error::Denied(_))
    ));
}

#[test]
fn provider_listing_never_queries_the_server() {
    let mock = host();
    let doc = Document {
        path: "/project/src/Resources/views/storefront/a.twig".into(),
        language: "twig".into(),
        text: "{% block page_demo %}\n{% endblock %}".into(),
        version: 1,
    };
    let actions = Shopware::default().file_actions(&doc, Range::default());
    assert!(
        actions
            .iter()
            .any(|a| a.data.as_deref() == Some("block:page_demo"))
    );
    assert!(
        actions
            .iter()
            .any(|a| a.data.as_deref() == Some("add-parent"))
    );
    assert!(mock.language_server_requests().is_empty());
}

#[test]
fn storefront_blocks_and_admin_extensions_use_the_real_server_contract() {
    let mock = host();
    mock.set_language_server_response("shopware-lsp","shopware/extension/all",r#"[{"Name":"DemoPlugin","Type":0,"Path":"/project/src/DemoPlugin.php"},{"Name":"App","Type":1,"Path":"/project/app"}]"#);
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/twig/extendBlock",
        r#"{"edit":{"changes":{"file:///project/src/a.twig":[]}}}"#,
    );
    mock.answer_next_prompt(Some(&["0"]));
    let doc = Document {
        path: "/project/vendor/Resources/views/storefront/a.twig".into(),
        ..Default::default()
    };
    extend_block(&mock.invocation().project().unwrap(), &doc, "page_demo").unwrap();
    let requests = mock.language_server_requests();
    let params: Value =
        serde_json::from_str(requests.last().unwrap().params.as_ref().unwrap()).unwrap();
    assert_eq!(params["extension"], "DemoPlugin");
    assert_eq!(params["blockName"], "page_demo");
    assert_eq!(
        extension_item(&json!({"Name":"DemoPlugin","Type":0,"Path":"/project/src/DemoPlugin.php"}))
            .2
            .as_deref(),
        Some("/project/src/DemoPlugin.php")
    );
}

#[test]
fn routes_navigate_to_the_controller_instead_of_showing_raw_json() {
    let mock = host();
    mock.set_language_server_response("shopware-lsp","shopware/symfony/analytics/routes",r#"[{"name":"frontend.demo","path":"/demo","controllerUri":"file:///project/Controller.php","controllerLine":8}]"#);
    mock.answer_next_prompt(Some(&["0"]));
    Shopware::default()
        .run_command("routes", &mock.invocation(), None)
        .unwrap();
    assert_eq!(
        mock.language_server_requests().last().unwrap().method,
        "shopware/symfony/analytics/routes"
    );
    assert_eq!(
        mock.opened_locations(),
        vec![("/project/Controller.php".into(), 7, 0)]
    );
}

#[test]
fn empty_indexes_are_normal_browse_results() {
    let mock = host();
    mock.set_language_server_response("shopware-lsp", "shopware/snippet/storefront/all", "null");
    Shopware::default()
        .run_command("storefront-snippets", &mock.invocation(), None)
        .unwrap();
    assert!(mock.opened_locations().is_empty());
}

#[test]
fn preview_rejects_clamped_ranges_and_split_surrogate_pairs() {
    let mock = host();
    mock.add_file("/project/a.twig", "a😀b");
    for character in [2, 99] {
        let action = FileAction {
            edits: vec![(
                "/project/a.twig".into(),
                vec![openidea_plugin::TextEdit {
                    range: Range {
                        start: Position { line: 0, character },
                        end: Position { line: 0, character },
                    },
                    text: "X".into(),
                }],
            )],
            ..Default::default()
        };
        assert!(matches!(
            preview(&mock.invocation().project().unwrap(), &action),
            Err(Error::Invalid(_))
        ));
    }
    assert!(mock.opened_diffs().is_empty());
}

#[test]
fn resolving_a_catalog_scaffold_preserves_the_native_action_transaction() {
    let mock = host();
    mock.set_language_server_response("shopware-lsp", "shopware/integration/catalog", r#"{"protocolVersion":1,"scaffolds":[{"family":"shopware","kind":"system-config","label":"System config","description":"Config","workflow":"workspace-edit","namePlaceholder":"configuration"}]}"#);
    mock.set_language_server_response("shopware-lsp", "shopware/scaffold/create", r#"{"primaryFileUri":"file:///project/config.xml","edit":{"documentChanges":[{"kind":"create","uri":"file:///project/config.xml"},{"textDocument":{"uri":"file:///project/config.xml","version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"<config/>"}]}]}}"#);
    mock.answer_next_prompt(Some(&["0"]));
    mock.answer_next_prompt(Some(&["/project"]));
    mock.answer_next_prompt(Some(&["configuration"]));
    mock.answer_next_prompt(Some(&["yes"]));
    let doc = Document {
        path: "/project/source.php".into(),
        language: "php".into(),
        ..Default::default()
    };
    let action = Shopware::default()
        .file_actions(&doc, Range::default())
        .remove(0);
    let resolved = Shopware::default()
        .resolve_file_action(&doc, action)
        .unwrap();
    assert_eq!(resolved.operations.len(), 1);
    assert_eq!(resolved.edits.len(), 1);
    // The real host forbids opening diff tabs during FileAction resolution.
    assert!(mock.opened_diffs().is_empty());
    assert!(
        !mock
            .invocation()
            .project()
            .unwrap()
            .exists("/project/config.xml")
            .unwrap()
    );
}
