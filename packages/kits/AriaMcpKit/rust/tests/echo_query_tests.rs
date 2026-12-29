// codechi:test rit
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::{JsonValue, JSONRPCError};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use crate::test_support;

const TOOLS: &[&str] = &["moot_recall_distilled", "moot_recall_vague", "moot_recall_walk"];
const QUERIES: &[&str] = &["echo query", "  echo\r\nquery\rtwo\nthree  ", " \t echo  query \t "];

fn call(session: &test_support::SelectedV2Session, tool: &str, query: &str, echo: Option<Value>) -> Result<Value, JSONRPCError> {
    let mut args = json!({"query":query, "limit":3});
    if let Some(echo) = echo { args["echo_query"] = echo; }
    let args: BTreeMap<String, JsonValue> = args.as_object().unwrap().iter()
        .map(|(key, value)| (key.clone(), JsonValue::try_from(value.clone()).unwrap())).collect();
    session.call(tool, &args)
}

fn successful(reply: Value) -> Value {
    assert_eq!(reply["isError"], false, "{reply}");
    reply
}

#[test]
fn echo_query_absent_matches_original_bytes() {
    let fixture: Value = serde_json::from_str(include_str!("../../Tests/Conformance/aria_v2_live_reply_text_parity.json")).unwrap();
    for tool in TOOLS {
        let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
        let reply = successful(call(&session, tool, "echo query", None).unwrap());
        let vector = fixture["cases"].as_array().unwrap().iter()
            .find(|c| c["tool"] == *tool && c["variant"] == "echo_absent").unwrap();
        assert_eq!(reply["content"][0]["text"], vector["text"], "{tool}");
    }
}

#[test]
fn echo_query_false_matches_absent_reply() {
    let mut failures = Vec::new();
    for tool in TOOLS {
        let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
        let absent = successful(call(&session, tool, "echo query", None).unwrap());
        match call(&session, tool, "echo query", Some(json!(false))) {
            Ok(off) => assert_eq!(off, absent, "{tool}: false must preserve every reply field and text byte"),
            Err(error) => failures.push(format!("{tool}: false must succeed: {error:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn echo_query_opt_in_changes_only_second_line() {
    let mut failures = Vec::new();
    for tool in TOOLS {
        for query in QUERIES {
            let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
            let absent = successful(call(&session, tool, query, None).unwrap());
            let mut echoed = match call(&session, tool, query, Some(json!(true))) {
                Ok(reply) => successful(reply),
                Err(error) => { failures.push(format!("{tool} {query:?}: query line requires a successful tools/call: {error:?}")); continue; }
            };
            let original_text = absent["content"][0]["text"].as_str().unwrap();
            let mut lines: Vec<&str> = echoed["content"][0]["text"].as_str().unwrap().split('\n').collect();
            let searched = if *tool == "moot_recall_vague" { query.trim() } else { query };
            let expected = searched.replace("\r\n", " ").replace('\r', " ").replace('\n', " ");
            assert!(lines.len() >= 2, "{tool}: missing echo line");
            assert_eq!(lines.remove(1), format!("query: {expected}"), "{tool}");
            let restored = lines.join("\n");
            assert_eq!(restored, original_text, "{tool}: other text lines changed");
            assert_eq!(echoed["structuredContent"], absent["structuredContent"], "{tool}: structured result changed");
            echoed["content"][0]["text"] = json!(restored);
            assert_eq!(echoed, absent, "{tool}: no other reply byte or field may change");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn test_recall_distilled_echo_query_opt_in() {
    let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let reply = successful(call(&session, "moot_recall_distilled", "test echo query", Some(json!(true))).unwrap());
    let lines: Vec<&str> = reply["content"][0]["text"].as_str().unwrap().split('\n').collect();
    assert_eq!(lines, vec!["Returned 0 distilled recall result(s).", "query: test echo query", "\u{1f331} Distilled: ~0 tokens returned vs ~0 original \u{b7} ~0 saved (0%)", "hint: This lens returned zero results. Try adjusting your query, or check moot_list_lenses for available lens options and their required arguments."]);
}

#[test]
fn echo_query_requires_boolean() {
    for tool in TOOLS {
        for value in [json!("true"), json!(1), Value::Null] {
            let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
            let error = call(&session, tool, "echo query", Some(value)).unwrap_err();
            assert_eq!(error.code, -32602, "{tool}");
            assert_eq!(error.data.as_ref().unwrap()["path"], "$.echo_query", "{tool}");
            assert_eq!(error.message, "Argument 'echo_query' must be a boolean.", "{tool}");
        }
    }
}

#[test]
fn echo_query_remains_undeclared_on_other_recalls() {
    for tool in ["moot_memory_search", "moot_recall_precise", "moot_recall_temporal", "moot_recall_connected", "moot_recall_scoped", "moot_recall_composed", "moot_recall_shaped"] {
        let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
        let error = call(&session, tool, "echo query", Some(json!(true))).unwrap_err();
        assert_eq!(error.code, -32602, "{tool}");
        assert_eq!(error.data.as_ref().unwrap()["path"], "$.echo_query", "{tool}");
        assert_eq!(error.message, "Unknown argument 'echo_query'.", "{tool}");
    }
}
