// codechi:test rit
//! Typed v2 similar recall: strict decode, one dispatcher round-trip on a
//! scratch in-memory estate with no registered corpus (the lane takes its
//! empty path and the envelope carries zero matches), and one round-trip on an
//! estate with an attached float-vector corpus, which proves each row carries its room.

use std::sync::Arc;

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    v2::similar_recall::V2SimilarRecallRequest,
};
use serving_lib::{JSONRPCRequest, JsonValue};
use corpus_kit::EmbeddingModelConfig;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use serde_json::json;
use synapsekit::FloatSimHashEmbeddingProvider;
use uuid::Uuid;

fn dispatcher() -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA", "test", "test-build", None)
}

fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc":"2.0",
        "id":1,
        "method":"tools/call",
        "params":{"name":tool,"arguments":arguments},
    })).unwrap())
    .expect("valid JSON-RPC request");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("serializable response")
}

#[test]
fn decode_requires_query_and_defaults_limit() {
    let missing = V2SimilarRecallRequest::decode(&JsonValue::Object(Default::default()));
    assert!(missing.is_err(), "a missing query must be refused");
    let request = V2SimilarRecallRequest::decode(&JsonValue::Object(
        [("query".to_owned(), JsonValue::String("api timeout".to_owned()))].into_iter().collect(),
    ))
    .unwrap();
    assert_eq!(request.query, "api timeout");
    assert_eq!(request.limit, 10);
}

#[test]
fn dispatcher_round_trip_returns_a_result_envelope() {
    let dispatcher = dispatcher();
    let error = call(&dispatcher, "moot_recall_similar", json!({"limit": 5}));
    assert_eq!(error["error"]["code"], -32602, "missing query must be rejected by the typed decoder");
    let response = call(&dispatcher, "moot_recall_similar", json!({"query":"api timeout request gives up"}));
    assert_eq!(response["result"]["isError"], false);
    assert_eq!(response["result"]["structuredContent"]["tool"], "moot_recall_similar");
    assert!(response["result"]["structuredContent"]["data"]["matches"].is_array());
}

// A drawer filed into wing "W", room "Kitchen" and indexed into an attached corpus whose float lane returns it must
// come back with room "Kitchen", not the recipe's "".
#[test]
fn similar_recall_row_carries_the_filed_drawers_room_name() {
    const NOW: i64 = 1_780_000_000_000;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    // Every text embeds to the same unit vector, so the filed drawer is the
    // float lane's nearest hit for any query.
    let provider = FloatSimHashEmbeddingProvider::new("room-names-float", "1", 17, |_| Ok(vec![1.0, 0.0, 0.0, 0.0]));
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let drawer_id = {
        let mut coordinator = registry.coord.lock().expect("coordinator");
        let mut frame = CaptureFrame::new("the kettle was descaled on sunday", CaptureChannel::Typed, "Kitchen",
            LatticeAnchor::udc("0"), "similar-room-tests", "test-embed-v1");
        frame.wing = Some("W".to_string());
        let drawer = coordinator.capture(&handle, frame, NOW).expect("file the drawer into room Kitchen");
        let corpus = crate::attached_corpus_support::attached_corpus(&coordinator, &handle, storage, vec![
            EmbeddingModelConfig::Pretrained { provider: Box::new(provider) },
        ]);
        corpus.index_content(&drawer.id, NOW).expect("index the drawer");
        coordinator.register_corpus(&handle, corpus).expect("register_corpus for the similar-recall Kitchen corpus");
        drawer.id
    };
    let dispatcher = Dispatcher::new(registry, "ARIA", "test", "test-build", None);

    let response = call(&dispatcher, "moot_recall_similar", json!({"query":"kettle descaled"}));

    assert_eq!(response["result"]["isError"], false, "{response}");
    let matches = response["result"]["structuredContent"]["data"]["matches"]
        .as_array().expect("matches array");
    assert_eq!(matches.len(), 1, "fixture: the float lane must return the filed drawer: {response}");
    assert_eq!(matches[0]["memory_id"], drawer_id.to_lowercase(), "{response}");
    assert_eq!(matches[0]["room"], "Kitchen", "the row must carry its drawer's room display name: {response}");
}
