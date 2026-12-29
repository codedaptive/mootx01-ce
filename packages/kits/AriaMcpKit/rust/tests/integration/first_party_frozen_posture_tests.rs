// codechi:test rit
use std::collections::BTreeSet;

use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    estate_posture::EstatePosture,
    estate_registry::EstateRegistry,
    first_party_provider,
    tool_mutation_inventory::is_frozen_refused,
};
use locus_kit::kg_fact::KGFact;
use serde_json::{json, Value};

use crate::first_party_call_support::{call, filed_memory};
use crate::test_support::SelectedV2Session;

#[test]
fn first_party_frozen_refuses_the_refused_set() {
    let expected = [
        ("moot_file_memory", "estate is frozen (serve --frozen): moot_file_memory is a mutating tool and was refused"),
        ("moot_update_memory", "estate is frozen (serve --frozen): moot_update_memory is a mutating tool and was refused"),
        ("moot_withdraw_memory", "estate is frozen (serve --frozen): moot_withdraw_memory is a mutating tool and was refused"),
        ("moot_erase_memory", "estate is frozen (serve --frozen): moot_erase_memory is a mutating tool and was refused"),
        ("moot_confirm_memory", "estate is frozen (serve --frozen): moot_confirm_memory is a mutating tool and was refused"),
        ("moot_move_memory", "estate is frozen (serve --frozen): moot_move_memory is a mutating tool and was refused"),
        ("moot_link_memories", "estate is frozen (serve --frozen): moot_link_memories is a mutating tool and was refused"),
        ("moot_review_tunnel", "estate is frozen (serve --frozen): moot_review_tunnel is a mutating tool and was refused"),
        ("moot_file_fact", "estate is frozen (serve --frozen): moot_file_fact is a mutating tool and was refused"),
        ("moot_retire_fact", "estate is frozen (serve --frozen): moot_retire_fact is a mutating tool and was refused"),
        ("moot_review_fact", "estate is frozen (serve --frozen): moot_review_fact is a mutating tool and was refused"),
    ];
    let expected_names: BTreeSet<_> = expected.iter().map(|(name, _)| *name).collect();
    let catalog = first_party_provider::descriptors();
    assert_eq!(catalog.iter().filter(|d| is_frozen_refused(&d.public_name)).map(|d| d.public_name.as_str()).collect::<BTreeSet<_>>(), expected_names);
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/aria_v2_frozen_refusal_calls.json"))).unwrap();
    let cases: Vec<_> = fixture["calls"].as_array().unwrap().iter().chain(fixture["read_calls"].as_array().unwrap()).collect();
    let mut observed = BTreeSet::new();
    let mut failures = Vec::new();
    for descriptor in &catalog {
        let name = descriptor.public_name.as_str();
        let outcome = std::panic::catch_unwind(|| {
            let vector = cases.iter().find(|row| row["tool"] == name).unwrap_or_else(|| panic!("{name}: missing fixture"));
            let mut arguments = vector["arguments"].clone();
            let registry = EstateRegistry::new_inmemory();
            let fact_id = uuid::Uuid::new_v4().to_string();
            let mut fact = KGFact::new(fact_id.clone(), "frozen seed".into(), "relation".into(), "object".into(), String::new(), 1_700_000_000_000);
            fact.operational_bitmap = KGFact::PROVISIONAL_MASK;
            registry.default.store.add_kg_fact(&fact).unwrap();
            let mut session = SelectedV2Session::new(registry);
            let first_id = filed_memory(&session, "frozen seed first", "frozen");
            let second_id = filed_memory(&session, "frozen seed second", "frozen");
            let tunnel = call(&session, None, "moot_link_memories", json!({"from_id":first_id, "to_id":second_id, "relationship":"references", "proposed":true}));
            assert_eq!(tunnel["isError"], false, "{name}: {tunnel}");
            for (key, value) in [("memory_id", first_id.as_str()), ("from_id", first_id.as_str()), ("to_id", second_id.as_str()), ("fact_id", fact_id.as_str()), ("tunnel_id", tunnel["structuredContent"]["data"]["tunnel_id"].as_str().unwrap())] {
                if arguments.get(key).is_some() { arguments[key] = json!(value); }
            }
            session.dispatcher = session.dispatcher.with_posture(EstatePosture::Frozen);
            let storage = session.default.store.storage().unwrap();
            let snapshot = || ["drawers", "kg_facts", "tunnels"].map(|table| {
                let mut rows: Vec<_> = storage.row_store().query(table, None, &[], None, None).unwrap().iter().map(|row| format!("{:?}", row.values)).collect();
                rows.sort();
                rows
            });
            let before = snapshot();
            let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
            let result = call(&session, Some(&lane), name, arguments);
            let refused = result["structuredContent"]["error"]["code"] == "estate_frozen";
            if let Some((_, message)) = expected.iter().find(|(tool, _)| *tool == name) {
                assert_eq!(snapshot(), before, "{name}: frozen call changed estate rows");
                assert_eq!(result["isError"], true, "{name}: {result}");
                assert_eq!(result["structuredContent"]["error"]["code"], "estate_frozen", "{name}: {result}");
                assert_eq!(result["structuredContent"]["error"]["message"], *message, "{name}: {result}");
                assert_eq!(result["structuredContent"]["error"]["retryable"], false, "{name}: {result}");
            } else {
                assert!(!refused, "{name}: {result}");
            }
            refused
        });
        match outcome { Ok(true) => { observed.insert(name); }, Ok(false) => {}, Err(_) => failures.push(name) }
    }
    assert!(failures.is_empty(), "frozen catalog rows failed: {failures:?}");
    assert_eq!(observed, expected_names, "observed frozen refusal set");
}

#[test]
fn first_party_frozen_search_writes_no_recall_trace() {
    let mut session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = filed_memory(&session, "frozen trace singular observation", "frozen");
    session.dispatcher = session.dispatcher.with_posture(EstatePosture::Frozen);
    let before = session.default.store.count_recall_traces().unwrap();
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let search = call(&session, Some(&lane), "moot_memory_search", json!({"query":"frozen trace singular observation"}));
    assert_eq!(search["isError"], false, "{search}");
    assert!(search["structuredContent"]["data"]["results"].as_array().unwrap().iter().any(|row| row["memory_id"] == id), "{search}");
    assert_eq!(session.default.store.count_recall_traces().unwrap(), before);
}
