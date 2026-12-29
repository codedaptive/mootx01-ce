// codechi:test rit
//! Rust mirror of P02RepresentationRecallTests.swift, using the same native
//! source/query fixture. This is a representation wiring proof, not adoption evidence.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::{EmbeddingModelConfig, FloatLaneOutcome};
use corpus_kit_providers::RandomIndexingProvider;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use serde::Deserialize;
use serde_json::json;
use synapsekit::{RIRepresentation, VectorStore};
use uuid::Uuid;

const NOW_MILLIS: i64 = 1_700_000_000_000;
const PROFILES: [RIRepresentation; 3] = [
    RIRepresentation::Fp32_2048, RIRepresentation::Int8_2048, RIRepresentation::Int8_512,
];

#[derive(Deserialize)]
struct Source { key: String, text: String, wing: String }
#[derive(Deserialize)]
struct Fixture { query: String, sources: Vec<Source> }
fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P01-signal-only.json"))
        .expect("same P02 native source/query fixture as Swift")
}

fn source_id(key: &str) -> &'static str {
    match key {
        "semantic-only" => "02000000-0000-4000-8000-000000000001",
        "lexical-decoy" => "02000000-0000-4000-8000-000000000002",
        "out-of-scope" => "02000000-0000-4000-8000-000000000003",
        "noise-one" => "02000000-0000-4000-8000-000000000004",
        "noise-two" => "02000000-0000-4000-8000-000000000005",
        _ => panic!("unknown P02 fixture key: {key}"),
    }
}

#[test]
// slow: the fixture is trained and queried under all three native RI representations to compare persisted payloads and profile-specific serving receipts.
fn native_profile_readers() {
    let fixture = fixture();
    let mut coordinator = EstateCoordinator::new();
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MILLIS, None).unwrap());
    let handle = coordinator.open(estate.clone(), OwnerCredentials::new("p02-native-owner"), 0, 100).unwrap();
    let mut ids = HashMap::new();
    for source in &fixture.sources {
        let mut frame = CaptureFrame::new(
            &source.text, CaptureChannel::Typed, "p02-native", LatticeAnchor::udc("000"),
            "p02-tests", RIRepresentation::Fp32_2048.model_id(),
        );
        frame.wing = Some(source.wing.clone());
        let drawer = coordinator.capture(&handle, frame, NOW_MILLIS).unwrap();
        let id = source_id(&source.key).to_string();
        let mut stable_drawer = drawer.clone();
        stable_drawer.id = id.clone();
        stable_drawer.lineage_id = Uuid::parse_str(&id).unwrap();
        estate.add_drawer(&stable_drawer, NOW_MILLIS).unwrap();
        estate.expunge_gated(&drawer.id, "p02-tests",
            Some("Remove temporary capture used to resolve the fixture room"), NOW_MILLIS, true,
            AdjectiveSensitivity::Secret, false).unwrap();
        ids.insert(source.key.clone(), id);
    }
    let allowed: HashSet<_> = fixture.sources.iter().filter(|source| source.wing == "Engineering")
        .map(|source| ids[&source.key].clone()).collect();
    let mut profile_generations = HashSet::new();
    for profile in PROFILES {
        let backing = coordinator.inventory_snapshot_storage(&handle).unwrap();
        let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::with_representation(profile)),
        }]);
        for source in &fixture.sources {
            let id = &ids[&source.key];
            assert!(corpus.index_content(id, NOW_MILLIS).unwrap(), "fixture drawer {id} must index");
        }
        corpus.reindex(NOW_MILLIS).unwrap();
        register_attached(&mut coordinator, &handle, corpus.clone());
        if profile != RIRepresentation::Fp32_2048 {
            let farthest = corpus.float_farthest_per_signal(&fixture.query, 4, synapsekit::FloatMetric::Cosine);
            let farthest_outcome = &farthest.iter().find(|(model, _)| *model == profile.model_id())
                .expect("int8 farthest signal").1;
            assert!(matches!(farthest_outcome, FloatLaneOutcome::StoreError(_)),
                "int8 farthest reads must expose the unsupported float lane");
            let non_cosine = corpus.float_nearest_per_signal(&fixture.query, 4, synapsekit::FloatMetric::L2);
            let non_cosine_outcome = &non_cosine.iter().find(|(model, _)| *model == profile.model_id())
                .expect("int8 non-cosine signal").1;
            assert!(matches!(non_cosine_outcome, FloatLaneOutcome::StoreError(_)),
                "int8 non-cosine reads must expose the unsupported float lane");
        }
        let basis = corpus.provider_generations().into_iter()
            .find(|(model, _)| model == profile.model_id()).expect("published profile basis").1;
        assert!(!basis.is_empty());
        profile_generations.insert(basis.clone());
        let vectors = VectorStore::open(backing).unwrap();
        let mut payload_bytes = 0;
        for source in &fixture.sources {
            let payload = vectors.get_payload(&ids[&source.key], 1, profile.model_id()).unwrap()
                .expect("stored native numeric representation");
            assert_eq!(payload.kind, profile.kind());
            assert_eq!(payload.dim as usize, profile.dimensions());
            profile.validate(&payload).unwrap();
            payload_bytes += payload.bytes.len();
        }
        let request = |filter| SignalReadRequest {
            query: fixture.query.clone(),
            signal: SignalSelector { kind: SignalKind::Dense, model: profile.model_id().into(), scope: SignalScope::Estate },
            mode: "only".into(), filter, limit: 4, budget: Some(16),
        };
        let started = Instant::now();
        let result = coordinator.query_signal(&handle, request(Filter::All(vec![
            Filter::Unconfirmed, Filter::InWing("Engineering".into()),
        ])), NOW_MILLIS).unwrap();
        let elapsed = started.elapsed().as_secs_f64() * 1000.;
        assert!(!result.items.is_empty());
        assert!(result.items.iter().all(|item| allowed.contains(&item.id)));
        assert_eq!(result.read_receipt.availability, "available");
        assert_eq!(result.read_receipt.resolved_model_id.as_deref(), Some(profile.model_id()));
        assert_eq!(result.read_receipt.representation.as_deref(), Some(
            if profile == RIRepresentation::Fp32_2048 { "fp32" } else { profile.raw_value() },
        ));
        assert_eq!(result.read_receipt.generation.as_deref(), Some(basis.as_str()));
        assert_eq!(result.read_receipt.candidate_origin, "selected_signal");
        assert_eq!(result.read_receipt.fallback, "none");
        let ranks: Vec<_> = result.items.iter().filter_map(|item| {
            fixture.sources.iter().find(|source| ids[&source.key] == item.id).map(|source| source.key.as_str())
        }).collect();
        println!("P02_NATIVE_COMPARISON {}", json!({
            "profile": profile.raw_value(), "sourceCount": fixture.sources.len(),
            "query": fixture.query, "limit": 4, "budget": 16, "rankedFixtureKeys": ranks,
            "numericPayloadBytes": payload_bytes, "queryMilliseconds": elapsed,
        }));
        let empty = coordinator.query_signal(&handle,
            request(Filter::InWing("No such authorized wing".into())), NOW_MILLIS).unwrap();
        assert!(empty.items.is_empty());
        assert_eq!(empty.read_receipt.generation.as_deref(), Some(basis.as_str()));
        assert_eq!(empty.read_receipt.fallback, "none");
    }
    assert_eq!(profile_generations.len(), 3, "profile identity participates in persisted basis identity");
    coordinator.close(&handle).unwrap();
}
