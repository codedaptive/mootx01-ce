//! Shared setup for the selected-signal tests: the fixed clock, the request
//! decoder, the P01 fixture seed over the native RI corpus, the tool call and
//! the read-receipt check.

use std::collections::HashMap;
use std::sync::Arc;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCRequest, JsonValue};
use aria_mcp::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest};
use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::RandomIndexingProvider;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn decode(arguments: Value) -> Result<V2RecallLensRequest, aria_mcp::v2::codec::V2InvalidArgument> {
    let arguments: JsonValue = serving_lib::JsonValue::try_from(arguments).expect("JSON arguments");
    V2RecallLensRequest::decode(V2RecallLensOperation::RecallShaped, &arguments)
}

#[derive(Deserialize)]
pub(super) struct Source {
    pub(super) key: String,
    pub(super) text: String,
    pub(super) wing: String,
}

#[derive(Deserialize)]
pub(super) struct Fixture {
    query: String,
    pub(super) model: String,
    model_alias: String,
    pub(super) sources: Vec<Source>,
}

pub(super) struct Seed {
    pub(super) registry: EstateRegistry,
    pub(super) fixture: Fixture,
    pub(super) ids: HashMap<String, String>,
    pub(super) bodies: HashMap<String, String>,
}

pub(super) fn seed() -> Seed {
    seed_with_source(None)
}

pub(super) fn seed_with_source(additional_source: Option<&str>) -> Seed {
    let mut fixture: Fixture = serde_json::from_str(include_str!(
        "../../../../GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json"
    ))
    .expect("shared P01 fixture");
    if let Some(text) = additional_source {
        fixture.sources.push(Source {
            key: "multiline-evidence".into(), text: text.into(), wing: "Engineering".into(),
        });
    }
    // The bare product registry avoids instantiating the default ensemble or
    // looking for encoder assets before this test installs its sole RI slot.
    let registry = EstateRegistry::new_inmemory_bare();
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let mut ids = HashMap::new();
    let mut bodies = HashMap::new();
    {
        let mut coordinator = registry.default.coord.lock().expect("coordinator");
        let corpus = crate::attached_corpus_support::attached_corpus(
            &coordinator,
            &registry.default.handle,
            storage,
            vec![EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(RandomIndexingProvider::new()),
            }],
        );
        for source in &fixture.sources {
            let mut frame = CaptureFrame::new(
                &source.text,
                CaptureChannel::Typed,
                "p01-native-signals",
                LatticeAnchor::udc("000"),
                "p01-native-tests",
                &fixture.model,
            );
            frame.wing = Some(source.wing.clone());
            frame.subject = Some(format!("P01 native {}", source.key));
            let drawer = coordinator
                .capture(&registry.default.handle, frame, NOW)
                .expect("capture source");
            corpus
                .index_content(&drawer.id, NOW)
                .expect("index source");
            bodies.insert(drawer.id.clone(), source.text.clone());
            ids.insert(source.key.clone(), drawer.id);
        }
        // Reindex trains and publishes the native basis and matching vectors.
        // Merely passing a pre-trained provider would not publish a generation.
        corpus.reindex(NOW).expect("publish native RI generation");
        coordinator.register_corpus(&registry.default.handle, corpus.clone()).expect("register_corpus for the published native RI corpus");
        coordinator.register_vector_store(&registry.default.handle, corpus.shared_vector_store());
    }
    Seed {
        registry,
        fixture,
        ids,
        bodies,
    }
}

pub(super) fn arguments(seed: &Seed, query: Option<&str>, wing: Option<&str>) -> Value {
    let mut args = json!({
        "query": query.unwrap_or(&seed.fixture.query),
        "signal": {"kind": "dense", "model": seed.fixture.model_alias, "scope": {"estate": true}},
        "mode": "only", "filter": "unconfirmed", "limit": 50,
    });
    if let Some(wing) = wing {
        args["wing"] = json!(wing);
    }
    args
}

pub(super) fn call_tool(dispatcher: &Dispatcher, tool: &str, arguments: Value) -> Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": tool, "arguments": arguments},
    })).unwrap())
    .expect("JSON-RPC request");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("JSON-RPC response")
}

pub(super) fn assert_receipt(data: &Value, model: &str) {
    assert_eq!(data["resultKind"], "sources", "{data}");
    let receipt = &data["readReceipt"];
    assert_eq!(receipt["resolvedModelID"], model, "{data}");
    assert_eq!(receipt["candidateOrigin"], "selected_signal", "{data}");
    assert_eq!(receipt["availability"], "available", "{data}");
    assert_eq!(receipt["fallback"], "none", "{data}");
    assert!(!receipt["generation"]
        .as_str()
        .expect("published RI generation")
        .is_empty());
}
