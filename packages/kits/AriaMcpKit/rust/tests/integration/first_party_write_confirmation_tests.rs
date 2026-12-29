// codechi:test rit
use std::collections::BTreeSet;

use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    first_party_provider,
};
use serving_lib::{JSONRPCRequest, ResponsePayload};
use locus_kit::kg_fact::KGFact;
use serde_json::{json, Value};

#[test]
fn provider_write_replies_are_confirmations_only() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../Tests/Conformance/aria_v2_write_confirmation_vectors.json"))).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let mut failed = Vec::new();
    for case_name in [
        "file_memory.defaults_omitted", "update_memory.default", "withdraw_memory.default",
        "erase_memory.tombstoned", "confirm_memory.default", "move_memory.default",
        "link_memories.proposed_omitted", "review_tunnel.accept", "file_fact.event_time_omitted",
        "retire_fact.default", "review_fact.accept",
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let vector = cases.iter().find(|row| row["case"] == case_name).unwrap();
            let tool = vector["tool"].as_str().unwrap();
            let mut arguments = vector["arguments"].clone();
            let registry = EstateRegistry::new_inmemory();
            let fact_id = uuid::Uuid::new_v4().to_string();
            let mut fact = KGFact::new(fact_id.clone(), "r370 seed".into(), "r370 relation".into(),
                "r370 object".into(), String::new(), 1_700_000_000_000);
            fact.operational_bitmap = KGFact::PROVISIONAL_MASK;
            registry.default.store.add_kg_fact(&fact).unwrap();
            let dispatcher = Dispatcher::new(registry, "test", "1", "test", None);
            let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
            let open = |name: &str, args: Value| {
                let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                    "params":{"name":name,"arguments":args}})).unwrap()).unwrap();
                let ResponsePayload::Result(result) = dispatcher.handle(&request).payload else { panic!("{case_name}: seed {name}") };
                let result = serving_lib::to_sj(result);
                assert_eq!(result["isError"], false, "{case_name}: {result}");
                result
            };
            let first = open("moot_file_memory", json!({"content":"r370 seed one", "subject":"r370 seed one",
                "location":"r370 seed room", "wing":"main", "exportability":"public", "impatient":true}));
            let second = open("moot_file_memory", json!({"content":"r370 seed two", "subject":"r370 seed two",
                "location":"r370 seed room", "wing":"main", "exportability":"public", "impatient":true}));
            let first_id = first["structuredContent"]["data"]["memory_id"].as_str().unwrap();
            let second_id = second["structuredContent"]["data"]["memory_id"].as_str().unwrap();
            if arguments.get("memory_id").is_some() { arguments["memory_id"] = json!(first_id); }
            if arguments.get("from_id").is_some() { arguments["from_id"] = json!(first_id); }
            if arguments.get("to_id").is_some() { arguments["to_id"] = json!(second_id); }
            if arguments.get("fact_id").is_some() { arguments["fact_id"] = json!(fact_id); }
            if arguments.get("tunnel_id").is_some() {
                let proposal = open("moot_link_memories", json!({"from_id":first_id,"to_id":second_id,
                    "relationship":"references","proposed":true}));
                arguments["tunnel_id"] = proposal["structuredContent"]["data"]["tunnel_id"].clone();
            }
            let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                "params":{"name":tool,"arguments":arguments,"first_party_provider":first_party_provider::compatibility()}})).unwrap()).unwrap();
            let ResponsePayload::Result(result) = dispatcher.handle_authenticated(&request, &lane).unwrap().payload
                else { panic!("{case_name}: provider must return a result") };
            let result = serving_lib::to_sj(result);
            assert_eq!(result["isError"], false, "{case_name}: {result}");
            let data = result["structuredContent"]["data"].as_object().unwrap();
            let expected = vector["data"].as_object().unwrap();
            assert_eq!(data.keys().collect::<BTreeSet<_>>(), expected.keys().collect::<BTreeSet<_>>(), "{case_name}: {result}");
            if let Some(placement) = expected.get("placement") {
                assert_eq!(data["placement"].as_object().unwrap().keys().collect::<BTreeSet<_>>(),
                    placement.as_object().unwrap().keys().collect::<BTreeSet<_>>(), "{case_name}");
            }
            let mut text = vector["text"].as_str().unwrap().to_owned();
            for key in ["memory_id", "tunnel_id"] {
                if expected.contains_key(key) {
                    text = text.replace(vector["server"][key].as_str().unwrap(), data[key].as_str().unwrap());
                }
            }
            assert_eq!(result["content"][0]["text"], text, "{case_name}");
            let serialized = result.to_string().to_lowercase();
            for key in vector["no_echo"].as_array().unwrap() {
                let key = key.as_str().unwrap();
                let sent = arguments[key].as_str().unwrap().to_lowercase();
                assert!(!serialized.contains(&sent), "{case_name}: echoed {key}: {result}");
            }
        });
        if outcome.is_err() { failed.push(case_name); }
    }
    assert!(failed.is_empty(), "provider confirmation rows failed: {failed:?}");
}
