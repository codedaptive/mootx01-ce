// codechi:test rit
//! Signal discovery: recipes and estate status publish the same capability
//! contract, missing or registered, without invoking any embedding provider.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use corpus_kit::EmbeddingModelConfig;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use serde_json::json;
use synapsekit::FloatSimHashEmbeddingProvider;
use uuid::Uuid;

use super::support::{call_tool, NOW};

fn verify_discovery(registered: bool) {
    let registry = EstateRegistry::new_inmemory_bare();
    let inference_calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&inference_calls);
    let provider = FloatSimHashEmbeddingProvider::new("random-indexing-v1", "1", 17, move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    });
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let coordinator = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    {
        let mut coordinator = coordinator.lock().expect("coordinator");
        let drawer = coordinator.capture(&handle, CaptureFrame::new(
            "Discovery fixture has a published source vector.", CaptureChannel::Typed, "p01-discovery",
            LatticeAnchor::udc("000"), "p01-discovery-tests", "random-indexing-v1"), NOW)
            .expect("capture discovery fixture");
        let corpus = crate::attached_corpus_support::attached_corpus(&coordinator, &handle, storage, vec![
            EmbeddingModelConfig::Pretrained { provider: Box::new(provider) },
        ]);
        // The spy proves discovery exclusion, not model quality. The native tests
        // in `dispatcher_evidence.rs` separately exercise the actual RI
        // training/publication path.
        corpus.index_content(&drawer.id, NOW).expect("publish discovery fixture");
        assert!(inference_calls.load(Ordering::SeqCst) > 0,
            "positive control must prove the inference spy is connected");
        if registered { coordinator.register_corpus(&handle, corpus).expect("register_corpus for the discovery fixture corpus"); }
        assert!(!coordinator.is_pair_scorer_registered(&handle));
        assert!(coordinator.registered_span_encoder(&handle).is_none());
    }
    inference_calls.store(0, Ordering::SeqCst);
    let dispatcher = Dispatcher::new(registry, "p01-discovery", "test", "test", None);
    let status = call_tool(&dispatcher, "moot_estate_status", json!({}));
    assert_eq!(status["result"]["isError"], false, "{status}");
    let signals = status["result"]["structuredContent"]["data"]["signals"]
        .as_array().expect("estate status signals");
    assert_eq!(signals.len(), 1, "only the implemented RI capability is published");
    let capability = &signals[0];
    assert_eq!(capability["kind"], "dense");
    assert_eq!(capability["model"], "ri");
    assert_eq!(capability["resolvedModelID"], "random-indexing-v1");
    assert_eq!(capability["supportedScopes"], json!(["estate"]));
    assert_eq!(capability["resultKind"], "sources");
    assert_eq!(capability["availability"], if registered { "available" } else { "missing" });
    if registered {
        assert!(capability["reason"].as_str().is_none());
    } else {
        assert!(!capability["reason"].as_str().expect("missing capability reason").is_empty());
    }
    for verbose in [false, true] {
        let recipes = call_tool(&dispatcher, "moot_list_recipes", json!({"verbose": verbose}));
        assert_eq!(recipes["result"]["isError"], false, "{recipes}");
        assert_eq!(recipes["result"]["structuredContent"]["data"]["signals"], json!(signals),
            "recipe and estate discovery must publish the same capability contract");
    }
    assert_eq!(inference_calls.load(Ordering::SeqCst), 0,
        "discovery must not invoke any registered embedding provider");
    let coordinator = coordinator.lock().expect("coordinator");
    assert!(!coordinator.is_pair_scorer_registered(&handle));
    assert!(coordinator.registered_span_encoder(&handle).is_none());
    // The default test build has no cold-load cross-encoder runtime. The
    // registration assertions do not claim enabled-factory execution coverage.
}

#[test]
fn missing_signal_discovery_matches_recipes_and_estate_status_without_inference() {
    verify_discovery(false);
}

#[test]
fn registered_signal_discovery_matches_recipes_and_estate_status_without_inference() {
    verify_discovery(true);
}
