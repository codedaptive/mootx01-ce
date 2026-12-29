// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use crate::test_support::SelectedV2Session;

#[test]
fn memory_tool_under_live_grant() {
    let mut failures = Vec::new();
    for (command, marker, expected_text) in [
        ("create", "create-result", "File created successfully at: /memories/grant.txt"),
        ("str_replace", "replace-result", "The memory file has been edited."),
        ("insert", "insert-result", "The file /memories/grant.txt has been edited."),
    ] {
        let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare());
        let path = JsonValue::String("/memories/grant.txt".to_owned());
        if command != "create" {
            let seed = BTreeMap::from([
                ("command".to_owned(), JsonValue::String("create".to_owned())),
                ("path".to_owned(), path.clone()),
                ("file_text".to_owned(), JsonValue::String("original text".to_owned())),
            ]);
            let reply = session.call("memory", &seed).expect("seed returns a tool result");
            assert_ne!(reply["isError"], true, "seed: {reply}");
        }
        session.unlock("secret");
        let mut args = BTreeMap::from([
            ("command".to_owned(), JsonValue::String(command.to_owned())),
            ("path".to_owned(), path),
        ]);
        match command {
            "create" => { args.insert("file_text".to_owned(), JsonValue::String(marker.to_owned())); }
            "str_replace" => {
                args.insert("old_str".to_owned(), JsonValue::String("original".to_owned()));
                args.insert("new_str".to_owned(), JsonValue::String(marker.to_owned()));
            }
            "insert" => {
                args.insert("insert_line".to_owned(), JsonValue::Integer(1));
                args.insert("insert_text".to_owned(), JsonValue::String(marker.to_owned()));
            }
            _ => unreachable!(),
        }
        let reply = session.call("memory", &args).expect("memory returns a tool result");
        let coord = session.coord.lock().expect("coordinator lock");
        let drawers = coord.all_drawers(&session.default.handle).expect("all drawers");
        let tier = drawers.iter().find(|d| d.content.contains(marker)).map(|d| d.adjective_sensitivity());
        if reply["isError"] == true || reply["content"][0]["text"] != expected_text || tier != Some(AdjectiveSensitivity::Normal) {
            failures.push(format!("{command}: isError={}, text={}, stored tier={tier:?}; expected text={expected_text:?}, tier=Normal", reply["isError"], reply["content"][0]["text"]));
        }
    }
    assert!(failures.is_empty(), "memory tool cases failed:\n{}", failures.join("\n"));
}
