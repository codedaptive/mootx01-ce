// codechi:test rit
//! Drain lane membership, report order, and status through the live v2 dispatcher.
//! Rust twins of Tests/Integration/AriaMCPIntegrationTests/AriaV2DrainStatusLaneTests.swift.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::{EstateOpening, EstateRegistry},
};
use serving_lib::JSONRPCRequest;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
use serde_json::json;

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

#[test]
fn drain_status_lists_lanes_in_genius_locus_kit_report_order() {
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let coord = registry.coord.clone();
    let handle = registry.default.handle.clone();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    // Only lane names are compared, and a lane's name does not depend on the
    // instant, so a fixed instant here agrees with the dispatcher's own read.
    let now_ms: i64 = 1_700_000_000_000;
    let expected: Vec<_> = coord.lock().unwrap().drain_statuses_at(&handle, now_ms).unwrap()
        .into_iter().map(|status| status.name).collect();
    let response = call(&dispatcher, "moot_drain_status", json!({}));
    let drains = response["result"]["structuredContent"]["data"]["drains"].as_array().unwrap();
    let actual: Vec<_> = drains.iter().map(|lane| lane["name"].as_str().unwrap()).collect();
    assert!(expected.len() >= 4, "{expected:?}");
    assert!(expected.windows(2).any(|pair| pair[0] > pair[1]), "{expected:?}");
    assert_eq!(actual, expected);
}

#[test]
fn drain_status_lists_fact_extraction_always() {
    for (case, extraction_on) in [("on", true), ("off", false)] {
        let registry = EstateRegistry::new_inmemory_bare();
        if extraction_on {
            let coord = registry.coord.lock().unwrap();
            let handle = &registry.default.handle;
            coord.provision_preference(handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0)
                .expect("provision On");
            coord.permit_fact_extraction_for_testing(handle, 1_700_000_000_000).expect("open permit");
        }
        let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
        let response = call(&dispatcher, "moot_drain_status", json!({}));
        assert_eq!(response["result"]["isError"], false, "{case}: {response}");
        let drains = response["result"]["structuredContent"]["data"]["drains"].as_array().unwrap();
        assert_eq!(drains.len(), 1, "{case}: {drains:?}");
        let lane = &drains[0];
        assert_eq!(lane["name"], "fact_extraction", "{case}: {lane}");
        assert_eq!(lane["state"], "idle", "{case}: {lane}");
        assert_eq!(lane["pending"], 0, "{case}: {lane}");
        if extraction_on {
            assert_eq!(lane["rejected"], 0, "{case}: {lane}");
            assert!(lane["detail"].as_str().unwrap().contains("ready: 0"), "{case}: {lane}");
        } else {
            assert!(lane.get("rejected").is_none(), "{case}: {lane}");
            assert_eq!(lane["detail"], "fact_extraction off", "{case}: {lane}");
        }
    }
}

#[test]
fn drain_status_lists_span_lanes_while_provider_is_encoder() {
    for (case, provision_encoder) in [("no provider", false), ("encoder not loaded", true)] {
        let registry = EstateRegistry::new_inmemory_bare();
        if provision_encoder {
            registry.coord.lock().unwrap()
                .provision_default_encoder_if_absent(&registry.default.handle)
                .expect("provision encoder");
        }
        let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
        let response = call(&dispatcher, "moot_drain_status", json!({}));
        assert_eq!(response["result"]["isError"], false, "{case}: {response}");
        let drains = response["result"]["structuredContent"]["data"]["drains"].as_array().unwrap();
        let span = drains.iter().find(|lane| lane["name"] == "span_encode");
        let vectors = drains.iter().find(|lane| lane["name"] == "facts.vectors");
        assert_eq!(span.is_some(), provision_encoder, "{case}: {drains:?}");
        assert_eq!(vectors.is_some(), provision_encoder, "{case}: {drains:?}");
        if let (Some(span), Some(vectors)) = (span, vectors) {
            assert_eq!(span["pending"], 0, "{case}: {span}");
            assert_eq!(vectors["pending"], 0, "{case}: {vectors}");
            assert!(span["detail"].is_string(), "{case}: {span}");
            assert_eq!(span["detail"], vectors["detail"], "{case}");
        }
    }
}

#[test]
fn drain_status_lists_derived_lanes_while_corpus_is_registered() {
    for (case, registry, has_corpus) in [
        ("bare", EstateRegistry::new_inmemory_bare(), false),
        ("corpus", EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT), true),
    ] {
        let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
        let response = call(&dispatcher, "moot_drain_status", json!({}));
        assert_eq!(response["result"]["isError"], false, "{case}: {response}");
        let drains = response["result"]["structuredContent"]["data"]["drains"].as_array().unwrap();
        for name in ["retrain_basis", "wing_lexicon", "room_topics", "lattice_score"] {
            let lane = drains.iter().find(|lane| lane["name"] == name);
            assert_eq!(lane.is_some(), has_corpus, "{case}: {name}: {drains:?}");
            if let Some(lane) = lane {
                assert!(lane["detail"].as_str().unwrap().starts_with("signal:"), "{case}: {lane}");
            }
        }
    }
}
