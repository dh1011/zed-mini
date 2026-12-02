use super::*;
use serde_json::json;

#[test]
fn test_find_binding_prefers_exact_match_over_parameterized() {
    let keymap: KeymapFile = serde_json::from_value(json!([
        {
            "bindings": {
                "ctrl-tab": "agents_sidebar::ToggleThreadSwitcher",
                "ctrl-shift-tab": ["agents_sidebar::ToggleThreadSwitcher", { "select_last": true }]
            }
        }
    ]))
    .unwrap();

    let binding = find_binding_in_keymap(&keymap, "agents_sidebar::ToggleThreadSwitcher");
    assert_eq!(binding.as_deref(), Some("ctrl-tab"));
}

#[test]
fn test_find_binding_falls_back_to_parameterized_match() {
    let keymap: KeymapFile = serde_json::from_value(json!([
        {
            "bindings": {
                "ctrl-shift-tab": ["agents_sidebar::ToggleThreadSwitcher", { "select_last": true }]
            }
        }
    ]))
    .unwrap();

    let binding = find_binding_in_keymap(&keymap, "agents_sidebar::ToggleThreadSwitcher");
    assert_eq!(binding.as_deref(), Some("ctrl-shift-tab"));
}

#[test]
fn test_find_binding_prefers_exact_match_regardless_of_order() {
    let keymap: KeymapFile = serde_json::from_value(json!([
        {
            "bindings": {
                "ctrl-shift-tab": ["agents_sidebar::ToggleThreadSwitcher", { "select_last": true }],
                "ctrl-tab": "agents_sidebar::ToggleThreadSwitcher"
            }
        }
    ]))
    .unwrap();

    let binding = find_binding_in_keymap(&keymap, "agents_sidebar::ToggleThreadSwitcher");
    assert_eq!(binding.as_deref(), Some("ctrl-tab"));
}

#[test]
fn test_find_binding_later_section_overrides_earlier() {
    let keymap: KeymapFile = serde_json::from_value(json!([
        { "bindings": { "ctrl-a": "some::Action" } },
        { "bindings": { "ctrl-b": "some::Action" } }
    ]))
    .unwrap();

    let binding = find_binding_in_keymap(&keymap, "some::Action");
    assert_eq!(binding.as_deref(), Some("ctrl-b"));
}

#[test]
fn action_list_markdown_preserves_action_details() {
    let action = |name: &str, human_name: &str, docs: Option<&str>, aliases: &[&str]| {
        ActionDef {
            name: name.to_string(),
            human_name: human_name.to_string(),
            schema: None,
            deprecated_aliases: aliases.iter().map(|alias| alias.to_string()).collect(),
            deprecation_message: None,
            docs: docs.map(str::to_string),
        }
    };
    let actions = [
        action("zed::Zulu", "Zulu", None, &[]),
        action(
            "zed::Alpha",
            "Alpha",
            Some("Use `alpha`.\n\n- First step\n- Second step"),
            &["zed::OldAlpha", "zed::OlderAlpha"],
        ),
    ];
    let html = format!(
        "# All Actions\n\n{ACTION_LIST_HTML_START}<dt>Action</dt>\n{ACTION_LIST_HTML_END}\nAfter.\n"
    );
    let markdown = replace_action_list_for_markdown(&html, &actions);
    assert_eq!(
        markdown,
        concat!(
            "# All Actions\n\n## `Alpha`\n\n",
            "Use `alpha`.\n\n- First step\n- Second step\n\n",
            "Keymap Name: `zed::Alpha`\n\n",
            "Deprecated Alias(es): `zed::OldAlpha`, `zed::OlderAlpha`\n\n",
            "## `Zulu`\n\nKeymap Name: `zed::Zulu`\n\n\nAfter.\n",
        )
    );
    assert_eq!(
        replace_action_list_for_markdown("# Other\n", &actions),
        "# Other\n",
    );
}
