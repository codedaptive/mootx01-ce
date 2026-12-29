// codechi:test rit
//! `shaped_recall::run_signal` projects each stored-signal source into a
//! `PreciseMatch` whose `room` is the room display name from the caller's
//! `node_names` map (keyed by parent node id), `""` when the id is absent from
//! the map (SPEC § 4.10). The signal result items themselves keep the raw
//! parent node id: AriaMcpKit reads those as ids.
//!
//! Fixture: the GeniusLocusKit P01 signal-only fixture and its scripted
//! provider (`signal_only_recall_tests.rs`), with each source captured into
//! its own room so the parent node ids differ.

use std::collections::HashMap;
use std::sync::Arc;

use cognition_kit::shaped_recall;
use corpus_kit::EmbeddingModelConfig;
use engram_lib::Engram;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use serde::Deserialize;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::support::attached_corpus::attached_corpus;

const NOW: i64 = 1_700_000_000;

#[derive(Clone, Deserialize)]
struct Source { key: String, text: String, wing: String, vector: Vec<f32> }
#[derive(Clone, Deserialize)]
struct Fixture { query: String, model: String, model_alias: String, query_vector: Vec<f32>, sources: Vec<Source> }

/// Scripted float provider: the fixture's vectors, by text.
struct Provider { model: String, fixture: Fixture }
impl EmbeddingProvider for Provider {
    fn model_id(&self) -> &str { &self.model }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text == self.fixture.query { return Ok(self.fixture.query_vector.clone()); }
        Ok(self.fixture.sources.iter().find(|s| s.text == text)
            .map(|s| s.vector.clone()).unwrap_or_else(|| vec![0.0, 0.0, 0.0, 1.0]))
    }
}

#[test]
fn signal_projection_rooms() {
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json")).unwrap();
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("room-owner"), 0, 100).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Pretrained {
        provider: Box::new(Provider { model: fixture.model.clone(), fixture: fixture.clone() }),
    }]);
    let mut parents: HashMap<String, String> = HashMap::new();
    for source in &fixture.sources {
        let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, &source.key,
            LatticeAnchor::udc("000"), "room-tests", "room-test");
        frame.wing = Some(source.wing.clone());
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        corpus.index_content(&drawer.id, NOW).unwrap();
        parents.insert(drawer.id.clone(), drawer.parent_node_id.clone());
    }
    coord.register_corpus(&handle, corpus.clone()).expect("register the attached corpus");
    coord.register_vector_store(&handle, corpus.shared_vector_store());

    let request = SignalReadRequest {
        query: fixture.query.clone(),
        signal: SignalSelector { kind: SignalKind::Dense, model: fixture.model_alias.clone(), scope: SignalScope::Estate },
        mode: "only".to_string(), filter: Filter::Unconfirmed, limit: 10, budget: None,
    };
    // A first read finds the rows, so the map can name exactly one of them.
    let probe = shaped_recall::run_signal(&coord, &handle, request.clone(), NOW + 1, &HashMap::new()).unwrap();
    let items = &probe.selected_signal_result.as_ref().expect("signal result").items;
    assert!(items.len() >= 2, "the fixture must return at least two sources; got {items:?}");
    let named_id = items[0].id.clone();
    let named_parent = parents[&named_id].clone();
    let node_names = HashMap::from([(named_parent.clone(), ("w".to_string(), "named-room".to_string()))]);

    let output = shaped_recall::run_signal(&coord, &handle, request, NOW + 1, &node_names).unwrap();
    let result = output.selected_signal_result.as_ref().unwrap();
    for item in &result.items {
        assert_eq!(item.room, parents[&item.id], "signal result items keep the raw parent node id");
    }
    assert_eq!(output.matches.len(), result.items.len());
    for m in &output.matches {
        let want = if m.id == named_id { "named-room" } else { "" };
        assert_eq!(m.room, want, "projected match {} must carry the mapped room name, \"\" when unmapped", m.id);
    }
}
