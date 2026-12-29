// codechi:test rit
//! The two Jev judge setting tools through the live v2 dispatcher.
//! `moot_jev_judge_status` takes no argument and shows the switch, its origin
//! and whether a key is set, never the key; a frozen serve answers it.
//! `moot_jev_judge_set` can only turn the judge off and clear the key:
//! `judge: on` and any key argument are refused, the key never echoed,
//! and no tool in the catalog takes a key-shaped argument. A frozen serve
//! refuses the set tool.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_posture::EstatePosture,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;
use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};

/// A made-up key shape; no real key appears in any test.
const FIXTURE_KEY: &str = "fixture-key-0001";

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

fn dispatcher(registry: EstateRegistry) -> Dispatcher {
    Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None)
}

fn table(registry: &EstateRegistry) -> EstatePreferenceTable {
    registry.coord.lock().unwrap().preference_table(&registry.default.handle).unwrap()
}

fn data(response: &serde_json::Value) -> &serde_json::Value {
    &response["result"]["structuredContent"]["data"]
}

fn state(judge: &str, origin: &str, key_set: bool) -> serde_json::Value {
    serde_json::json!({"judge": judge, "origin": origin, "key_set": key_set})
}

/// Seed the rows the CLI writes (the judge on, a key set) straight into the
/// table, as `mootx01 jev-judge on --key-stdin` would.
fn seed_on_with_key(registry: &EstateRegistry) {
    table(registry).set_jev_judge(Some("on"), Some(FIXTURE_KEY), false, true, 1_790_000_000_000).unwrap();
}

#[test]
fn status_shows_off_by_default_and_mcp_turns_the_judge_off_and_clears_the_key() {
    let registry = EstateRegistry::new_inmemory();
    let live = dispatcher(registry.clone());
    assert_eq!(*data(&call(&live, "moot_jev_judge_status", serde_json::json!({}))), state("off", "default", false));

    seed_on_with_key(&registry);
    let now = call(&live, "moot_jev_judge_status", serde_json::json!({}));
    assert_eq!(*data(&now), state("on", "setting", true));
    assert!(!now.to_string().contains(FIXTURE_KEY));

    let off = call(&live, "moot_jev_judge_set", serde_json::json!({"judge": "off"}));
    assert_eq!(*data(&off), serde_json::json!({"origin": "setting", "key_set": true}));
    assert!(!off.to_string().contains(FIXTURE_KEY));
    assert_eq!(table(&registry).value(EstatePreferenceRow::JevJudgeSwitch).unwrap().as_deref(), Some("off"));

    let cleared = call(&live, "moot_jev_judge_set", serde_json::json!({"clear_key": true}));
    assert_eq!(*data(&cleared), serde_json::json!({"judge": "off", "origin": "setting"}));
    assert_eq!(table(&registry).value(EstatePreferenceRow::JevJudgeKey).unwrap(), None);
}

#[test]
fn mcp_cannot_set_a_key_or_turn_the_judge_on_and_never_echoes_the_key() {
    let registry = EstateRegistry::new_inmemory();
    let live = dispatcher(registry.clone());
    for (arguments, path, message) in [
        (serde_json::json!({"judge": "on"}), "$.judge", "turning the Jev judge on is CLI-only"),
        (serde_json::json!({"key": FIXTURE_KEY}), "$.key", "Unknown argument 'key'."),
        (serde_json::json!({"judge": "off", "key": FIXTURE_KEY}), "$.key", "Unknown argument 'key'."),
    ] {
        let refused = call(&live, "moot_jev_judge_set", arguments.clone());
        assert_eq!(refused["error"]["code"], -32602, "{path}");
        assert_eq!(refused["error"]["data"]["path"], path, "{path}");
        assert_eq!(refused["error"]["message"], message, "{path}");
        assert!(!refused.to_string().contains(FIXTURE_KEY), "{path}");
    }
    assert!(table(&registry).values().unwrap().is_empty());
}

#[test]
fn bad_arguments_are_invalid_arguments() {
    let registry = EstateRegistry::new_inmemory();
    let live = dispatcher(registry.clone());
    for (arguments, path) in [
        (serde_json::json!({"judge": "maybe"}), "$.judge"),
        (serde_json::json!({"clear_key": false}), "$"),
        (serde_json::json!({}), "$"),
    ] {
        let refused = call(&live, "moot_jev_judge_set", arguments.clone());
        assert_eq!(refused["error"]["code"], -32602, "{arguments}");
        assert_eq!(refused["error"]["data"]["path"], path, "{arguments}");
    }
    let refused = call(&live, "moot_jev_judge_status", serde_json::json!({"judge": "on"}));
    assert_eq!(refused["error"]["message"], "moot_jev_judge_status is inspection-only in ARIA v2 and accepts no arguments");
    assert!(table(&registry).values().unwrap().is_empty());
}

#[test]
fn a_frozen_serve_answers_the_status_tool_and_refuses_the_set_tool() {
    let registry = EstateRegistry::new_inmemory();
    let frozen = dispatcher(registry.clone()).with_posture(EstatePosture::Frozen);
    assert_eq!(*data(&call(&frozen, "moot_jev_judge_status", serde_json::json!({}))), state("off", "default", false));
    let refused = call(&frozen, "moot_jev_judge_set", serde_json::json!({"judge": "off"}));
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen");
    assert!(table(&registry).values().unwrap().is_empty());
}

/// Whether `name` is a key-shaped argument name: one a credential would travel in.
fn is_key_shaped(name: &str) -> bool {
    let lower = name.to_lowercase();
    ["key", "api_key", "apikey", "secret", "token", "password", "credential", "access_token", "auth_token"]
        .contains(&lower.as_str())
        || ["_key", "_token", "_secret", "_password"].iter().any(|suffix| lower.ends_with(suffix))
}

/// Whether a property schema can carry a string: typed `string`, a type list
/// naming `string`, or untyped (an `enum`, `oneOf` or bare schema).
fn may_hold_string(property: &serde_json::Value) -> bool {
    match property.get("type") {
        None => true,
        Some(serde_json::Value::String(kind)) => kind == "string",
        Some(serde_json::Value::Array(kinds)) => kinds.iter().any(|kind| kind == "string"),
        Some(_) => false,
    }
}

/// Every property of `schema`, searched recursively, that may hold a string and
/// whose name is key-shaped, as `path.name`.
fn key_shaped_string_properties(schema: &serde_json::Value, path: &str) -> Vec<String> {
    let mut found = Vec::new();
    match schema {
        serde_json::Value::Array(items) => {
            for item in items { found.extend(key_shaped_string_properties(item, path)); }
        }
        serde_json::Value::Object(object) => {
            if let Some(serde_json::Value::Object(properties)) = object.get("properties") {
                for (name, property) in properties {
                    if is_key_shaped(name) && may_hold_string(property) {
                        found.push(format!("{path}.{name}"));
                    }
                }
            }
            for (member, value) in object { found.extend(key_shaped_string_properties(value, &format!("{path}/{member}"))); }
        }
        _ => {}
    }
    found
}

#[test]
fn no_tool_in_the_catalog_takes_a_key_shaped_argument() {
    assert!(is_key_shaped("key") && is_key_shaped("api_key") && is_key_shaped("auth_token"));
    assert!(!is_key_shaped("clear_key_set") && !is_key_shaped("keystones"));
    // Red check: a schema with a string `key` property is caught by the walk.
    let removed = serde_json::json!({"type":"object","properties":{"key":{"type":"string"},"clear_key":{"type":"boolean"}}});
    assert_eq!(key_shaped_string_properties(&removed, "moot_jev_judge_set"), vec!["moot_jev_judge_set.key".to_string()]);
    assert!(may_hold_string(&serde_json::json!({"type": ["string", "null"]})));
    assert!(may_hold_string(&serde_json::json!({"enum": ["x"]})));
    assert!(!may_hold_string(&serde_json::json!({"type": "boolean"})));
    let registry = aria_mcp::v2::catalog::selected_registry_with_vault(true);
    assert!(registry.operations().count() >= 89);
    let found: Vec<String> = registry.operations()
        .flat_map(|operation| key_shaped_string_properties(&operation.input_schema, &operation.public_name))
        .collect();
    // Named arguments that are not credentials: composed recall's
    // `sequence.key` is the ordering key ("event_time" or a chain position).
    // Each must still be found, so an exemption never outlives its argument.
    let not_credentials = ["moot_recall_composed/properties/sequence.key"];
    for path in not_credentials {
        assert!(found.iter().any(|f| f == path), "a stale exemption: {path}");
    }
    let credentials: Vec<&String> = found.iter().filter(|f| !not_credentials.contains(&f.as_str())).collect();
    assert!(credentials.is_empty(), "key-shaped tool arguments: {credentials:?}");
}
