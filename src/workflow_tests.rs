use super::*;
use openidea_plugin::{Position, mock::MockHost};

fn host() -> MockHost {
    let mock = MockHost::install().with_capabilities(&[
        "project.read",
        "lsp:shopware-lsp",
        "editor.read",
        "editor.write",
    ]);
    mock.set_project_root(Some("/project"));
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/integration/catalog",
        r#"{"protocolVersion":1,"scaffolds":[]}"#,
    );
    mock
}

fn child(mock: &MockHost) -> Document {
    let doc = Document {
        path: "/project/custom/plugins/Demo/src/Resources/views/storefront/child.html.twig".into(),
        language: "twig".into(),
        version: 1,
        text: "{% sw_extends '@Storefront/storefront/block/cms-block-text.html.twig' %}\n\n".into(),
    };
    mock.add_file(&doc.path, &doc.text);
    mock.set_language_server_response("shopware-lsp","shopware/symfony/twig/blocks/candidates",r#"{"parent":"@Storefront/storefront/block/cms-block-text.html.twig","blocks":["block_text","block_text_inner"]}"#);
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/symfony/twig/blocks/generate",
        r#"{"content":"{% block block_text %}\n    $0\n{% endblock %}\n"}"#,
    );
    doc
}

#[test]
fn file_action_recovers_its_project_without_an_invoking_window() {
    let mock = host();
    let doc = child(&mock);
    mock.set_project_root(None);
    mock.add_project("/project");
    assert!(host::invoking_project().is_none());
    mock.answer_next_prompt(Some(&["block_text"]));
    mock.answer_next_prompt(Some(&["yes"]));
    let action = Shopware
        .file_actions(&doc, Range::default())
        .into_iter()
        .find(|a| a.data.as_deref() == Some("parent-blocks"))
        .unwrap();
    let resolved = Shopware.resolve_file_action(&doc, action).unwrap();
    assert_eq!(resolved.edits[0].0, doc.path);
    assert!(
        resolved.edits[0].1[0]
            .text
            .contains("{% block block_text %}")
    );
    assert!(!resolved.edits[0].1[0].text.contains("$0"));
}

#[test]
fn project_lookup_follows_the_document_instead_of_another_project_tab() {
    let mock = host();
    let doc = child(&mock);
    mock.set_project_root(Some("/another-project"));
    mock.add_project("/project");
    assert_eq!(document_project(&doc).unwrap().root().unwrap(), "/project");
}

#[test]
fn an_extends_only_template_has_a_parent_block_action_on_an_empty_line() {
    let mock = host();
    let doc = child(&mock);
    let at = Position {
        line: 2,
        character: 0,
    };
    let actions = Shopware.file_actions(&doc, Range { start: at, end: at });
    assert_eq!(actions[0].data.as_deref(), Some("parent-blocks"));
    assert!(mock.language_server_requests().is_empty());
}

#[test]
fn parent_block_requests_include_unsaved_source_and_preserve_crlf() {
    let mock = host();
    let mut doc = child(&mock);
    doc.text = doc.text.replace('\n', "\r\n");
    mock.open_editor(&doc.path, "twig", &doc.text, &[(2, 0, 2, 0)]);
    mock.answer_next_prompt(Some(&["block_text", "block_text_inner"]));
    let result = twig::parent_blocks(&document_project(&doc).unwrap(), &doc).unwrap();
    assert_eq!(
        result.edits[0].1[0].range.start,
        Position {
            line: 2,
            character: 0
        }
    );
    assert!(result.edits[0].1[0].text.contains("\r\n"));
    let requests = mock.language_server_requests();
    let request = requests.last().unwrap();
    let params: Value = serde_json::from_str(request.params.as_ref().unwrap()).unwrap();
    assert_eq!(params["source"], doc.text);
    assert_eq!(
        params["selectedBlocks"],
        json!(["block_text", "block_text_inner"])
    );
}

#[test]
fn parent_block_command_edits_the_open_buffer_without_saving_it() {
    let mock = host();
    let doc = child(&mock);
    mock.open_editor(&doc.path, "twig", &doc.text, &[(2, 0, 2, 0)]);
    mock.answer_next_prompt(Some(&["block_text"]));
    mock.answer_next_prompt(Some(&["yes"]));
    Shopware
        .run_command("parent-blocks", &mock.invocation(), None)
        .unwrap();
    assert!(mock.editor_text().starts_with(&doc.text));
    assert!(mock.editor_text().contains("{% block block_text %}"));
    assert_eq!(mock.editor_version(), 2);
    assert!(!mock.opened_diffs().is_empty());
}

#[test]
fn cancelling_parent_block_selection_leaves_the_buffer_unchanged() {
    let mock = host();
    let doc = child(&mock);
    mock.open_editor(&doc.path, "twig", &doc.text, &[(2, 0, 2, 0)]);
    assert_eq!(
        Shopware.run_command("parent-blocks", &mock.invocation(), None),
        Err(Error::Cancelled)
    );
    assert_eq!(mock.editor_text(), doc.text);
}

#[test]
fn changed_source_is_not_used_for_stale_generation() {
    let mock = host();
    let doc = child(&mock);
    mock.open_editor(&doc.path, "twig", &doc.text, &[(2, 0, 2, 0)]);
    mock.type_in_editor("Changed while the picker was open");
    mock.answer_next_prompt(Some(&["block_text"]));
    assert_eq!(
        twig::parent_blocks(&document_project(&doc).unwrap(), &doc),
        Err(Error::Stale)
    );
    assert!(
        mock.language_server_requests()
            .iter()
            .all(|r| !r.method.ends_with("/generate"))
    );
}

#[test]
fn choosing_a_parent_uses_shopware_extends_and_keeps_existing_content() {
    let mock = host();
    let mut doc = child(&mock);
    doc.text = "<main>Existing content</main>\n".into();
    mock.add_file(&doc.path, &doc.text);
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/symfony/twig/extends/candidates",
        r#"{"templates":["@Storefront/storefront/base.html.twig"]}"#,
    );
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/symfony/twig/extends/generate",
        r#"{"content":"{% extends '@Storefront/storefront/base.html.twig' %}\n"}"#,
    );
    mock.answer_next_prompt(Some(&["@Storefront/storefront/base.html.twig"]));
    let result = twig::add_parent(&document_project(&doc).unwrap(), &doc).unwrap();
    assert!(result.edits[0].1[0].text.starts_with("{% sw_extends "));
    assert_eq!(result.edits[0].1[0].range, Range::default());
    assert_eq!(
        document_project(&doc)
            .unwrap()
            .read_file(&doc.path)
            .unwrap(),
        doc.text
    );
}

#[test]
fn translation_usage_is_contextual_and_quotes_are_escaped() {
    let mut doc = Document {
        language: "twig".into(),
        path: "/project/src/Resources/views/a.twig".into(),
        ..Default::default()
    };
    assert_eq!(
        snippets::usage(&doc, "demo.title"),
        "{{ 'demo.title'|trans|sw_sanitize }}"
    );
    doc.path = "/project/src/Resources/app/administration/src/component/a.html.twig".into();
    assert_eq!(
        snippets::usage(&doc, "demo.title"),
        "{{ $t('demo.title') }}"
    );
    doc.language = "javascript".into();
    assert_eq!(snippets::usage(&doc, "demo.it's"), "this.$t('demo.it\\'s')");
    for key in ["", "a..b", "a.[0]", "a.*", ".a", "a."] {
        assert!(!snippets::valid_key(key));
    }
}

#[test]
fn inserting_a_translation_replaces_only_the_chosen_selection() {
    let mock = host();
    let mut doc = child(&mock);
    doc.text = "Hello world".into();
    mock.add_file(&doc.path, &doc.text);
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/snippet/storefront/all",
        r#"[{"key":"demo.greeting","text":"Hello"}]"#,
    );
    mock.answer_next_prompt(Some(&["0"]));
    let selection = Range {
        start: Position::new(0, 0),
        end: Position::new(0, 5),
    };
    let action = snippets::insert(&document_project(&doc).unwrap(), &doc, selection).unwrap();
    assert_eq!(action.edits[0].1[0].range, selection);
    assert_eq!(
        action.edits[0].1[0].text,
        "{{ 'demo.greeting'|trans|sw_sanitize }}"
    );
}

#[test]
fn creating_and_extracting_translation_returns_one_multi_file_action() {
    let mock = host();
    let mut doc = child(&mock);
    doc.text = "Hello world".into();
    mock.add_file(&doc.path, &doc.text);
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/snippet/storefront/getPossibleSnippetFiles",
        r#"{"paths":[{"path":"/project/snippet.en-GB.json","name":"en-GB.json","value":""}]}"#,
    );
    mock.set_language_server_response("shopware-lsp","shopware/snippet/storefront/create",r#"{"edit":{"documentChanges":[{"kind":"create","uri":"file:///project/snippet.en-GB.json"},{"textDocument":{"uri":"file:///project/snippet.en-GB.json","version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"{\"demo\":{\"title\":\"Hello\"}}"}]}]}}"#);
    mock.answer_next_prompt(Some(&["demo.title"]));
    mock.answer_next_prompt(Some(&["0"]));
    mock.answer_next_prompt(Some(&["Hello"]));
    let selection = Range {
        start: Position::new(0, 0),
        end: Position::new(0, 5),
    };
    let action = snippets::create(&document_project(&doc).unwrap(), &doc, selection).unwrap();
    assert_eq!(action.operations.len(), 1);
    assert_eq!(action.edits.len(), 2);
    assert_eq!(action.edits[1].1[0].range, selection);
    assert!(
        !document_project(&doc)
            .unwrap()
            .exists("/project/snippet.en-GB.json")
            .unwrap()
    );
}

#[test]
fn ddev_and_local_console_commands_preserve_arguments_without_a_shell() {
    let args = vec!["--name=Some name; $(do-not-run)".into()];
    let ddev = project_tools::console_command(true, "debug:container", &args);
    assert_eq!(ddev.program, "ddev");
    assert_eq!(
        &ddev.args[..4],
        &["exec", "php", "bin/console", "debug:container"]
    );
    assert_eq!(ddev.args[4], args[0]);
    let local = project_tools::console_command(false, "about", &[]);
    assert_eq!(local.program, "php");
    assert_eq!(local.args, vec!["bin/console", "about"]);
}

#[test]
fn denied_console_execution_opens_the_plugin_permission_page() {
    let mock = host();
    mock.add_file("bin/console", "<?php");
    mock.add_file(".ddev/config.yaml", "type: shopware6");
    mock.answer_next_prompt(Some(&["about"]));
    let result = Shopware.run_command("console", &mock.invocation(), None);
    assert!(result.unwrap_err().to_string().contains("process:ddev"));
    assert_eq!(mock.opened_permissions(), 1);
}

#[test]
fn server_side_business_errors_have_actionable_messages() {
    let mock = host();
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/twig/getBlockDiff",
        r#"{"code":"version.not_found","message":"No version comment found for block"}"#,
    );
    let result: Result<Value, Error> = protocol::request(
        &mock.invocation().project().unwrap(),
        "shopware/twig/getBlockDiff",
        Value::Null,
    );
    assert_eq!(
        result.unwrap_err(),
        Error::Failed("No version comment found for block".into())
    );
}

fn generated_files(files: &[(&str, &str)], primary: &str) -> Value {
    let mut changes = vec![];
    for (path, source) in files {
        changes.push(json!({"kind":"create","uri":format!("file:///project/{path}")}));
        changes.push(json!({"textDocument":{"uri":format!("file:///project/{path}"),"version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":source}]}));
    }
    json!({"primaryFileUri":format!("file:///project/{primary}"),"edit":{"documentChanges":changes}})
}

#[test]
fn administration_module_includes_a_registered_page_locales_and_navigation_in_one_action() {
    let mock = host();
    let module_path = "admin/module/sid-demo/index.js";
    let module = generated_files(
        &[
            (
                module_path,
                "const { Module } = Shopware;\n\nModule.register('sid-demo', {\n    type: 'plugin',\n    routes: { index: { component: 'sid-demo-index', path: 'index' } },\n});\n",
            ),
            ("admin/main.js", "import './module/sid-demo';\n"),
        ],
        module_path,
    );
    let component = generated_files(
        &[
            (
                "admin/component/sid-demo-index/index.js",
                "Component.register('sid-demo-index', {});",
            ),
            (
                "admin/component/sid-demo-index/sid-demo-index.html.twig",
                "<div></div>",
            ),
            (
                "admin/component/sid-demo-index/sid-demo-index.scss",
                ".sid-demo-index {}",
            ),
            ("admin/main.js", "import './component/sid-demo-index';\n"),
        ],
        "admin/component/sid-demo-index/index.js",
    );
    mock.set_language_server_response(
        "shopware-lsp",
        "shopware/scaffold/create",
        &component.to_string(),
    );
    let project = mock.invocation().project().unwrap();
    let result = module_scaffold::complete(
        &project,
        &json!({"directoryUri":"file:///project/admin","name":"sid-demo"}),
        module,
    )
    .unwrap();
    let action = edits::action_from_response("/project", &result, "Module").unwrap();
    let source = &action
        .edits
        .iter()
        .find(|(path, _)| path.ends_with(module_path))
        .unwrap()
        .1[0]
        .text;
    assert!(source.contains("import '../../component/sid-demo-index'"));
    assert!(source.contains("'en-GB': enGB"));
    assert!(source.contains("\"path\":\"sid.demo.index\""));
    assert!(source.contains("component: 'sid-demo-index'"));
    assert_eq!(action.operations.len(), 5);
    assert_eq!(
        action
            .edits
            .iter()
            .filter(|(p, _)| p.ends_with("main.js"))
            .count(),
        1
    );
    assert!(!project.exists("admin/main.js").unwrap());
    preview(&project, &action).unwrap_err(); // No confirmation: no file writes.
    assert!(!project.exists("admin/main.js").unwrap());
}

#[test]
fn module_shortcut_is_lazy_and_detects_unsupported_server_catalogs() {
    let mock = host();
    let doc = child(&mock);
    let action = Shopware
        .file_actions(&doc, Range::default())
        .into_iter()
        .find(|a| a.data.as_deref() == Some("scaffold:admin-module"))
        .unwrap();
    assert!(mock.language_server_requests().is_empty());
    let error = Shopware.resolve_file_action(&doc, action).unwrap_err();
    assert!(error.to_string().contains("does not offer"));
}

#[test]
fn translation_references_fit_twig_expressions_and_vue_template_text() {
    let mock = host();
    let mut doc = child(&mock);
    doc.text = "{{  }}".into();
    let at = Range {
        start: Position::new(0, 3),
        end: Position::new(0, 3),
    };
    assert_eq!(
        snippets::reference(&doc, "demo.title", at).unwrap(),
        "'demo.title'|trans|sw_sanitize"
    );
    doc.language = "vue".into();
    doc.text = "<template>Title</template>".into();
    let at = Range {
        start: Position::new(0, 10),
        end: Position::new(0, 15),
    };
    assert_eq!(
        snippets::reference(&doc, "demo.title", at).unwrap(),
        "{{ $t('demo.title') }}"
    );
}

#[test]
fn extraction_rejects_javascript_expressions_before_asking_for_a_key() {
    let mock = host();
    let mut doc = child(&mock);
    doc.language = "javascript".into();
    doc.text = "someVariable".into();
    let range = Range {
        start: Position::new(0, 0),
        end: Position::new(0, 12),
    };
    let result = snippets::create(&document_project(&doc).unwrap(), &doc, range).unwrap_err();
    assert!(result.to_string().contains("complete static string"));
    assert!(mock.language_server_requests().is_empty());
}

#[test]
fn adding_a_second_parent_is_rejected_without_a_server_request() {
    let mock = host();
    let doc = child(&mock);
    let error = twig::add_parent(&document_project(&doc).unwrap(), &doc).unwrap_err();
    assert!(error.to_string().contains("already contains"));
    assert!(mock.language_server_requests().is_empty());
}
