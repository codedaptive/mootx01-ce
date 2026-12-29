// codechi:test rit
//! Characterises connected recall with an empty wing, including the complete
//! ordered results. The Swift twin is `connectedRecallEmptyWingNormalCapture`
//! in `Tests/CognitionKitTests/ConnectedRecallTests.swift`.
//!
//! Both estates register a corpus and vector store and index only the anchor;
//! scored recall can also propose its tunnel neighbours in either port. The
//! recipe's walk reads associations in both ports, but Rust skips the tunnel
//! read for an empty wing while Swift reads tunnels whose source wing is empty.

use std::sync::Arc;

use cognition_kit::connected_recall::{run_connected_recall, ConnectedMatch, CONNECTED_DEFAULT_STEPS};
use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::RandomIndexingProvider;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::verbs::frames::AssociateFrame;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::VectorStore;
use uuid::Uuid;

use crate::support::attached_corpus::attached_corpus;

const NOW: i64 = 1_700_000_000_000;
const QUERY: &str = "quarterly reconciliation ledger";
const CONTENT: &str = "The quarterly reconciliation ledger closed at 4217 pounds.";

struct Estate {
    coord: EstateCoordinator,
    handle: EstateHandle,
    store: Arc<dyn DrawerStore>,
}

fn memory_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )))
}

fn open_estate() -> Estate {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100).unwrap();
    Estate { coord, handle, store }
}

fn capture(estate: &Estate, room: &str, content: &str) -> Drawer {
    let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "tester", "test-model-v1");
    frame.wing = Some("w".to_string());
    estate.coord.capture(&estate.handle, frame, NOW).unwrap()
}

fn index_anchor(estate: &mut Estate, drawer: &Drawer) {
    let corpus = attached_corpus(
        &estate.coord,
        &estate.handle,
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
    );
    // No reindex: on an attached engine it walks every active drawer of the
    // estate, and this corpus holds only the anchor.
    corpus.index_content(&drawer.id, NOW).unwrap();
    let vectors = Arc::new(VectorStore::open(memory_storage()).unwrap());
    vectors.add_vector(&drawer.id, &corpus.embed(&drawer.content).unwrap(), &corpus.model_id(), "1", NOW).unwrap();
    estate.coord.register_corpus(&estate.handle, corpus).expect("register the attached corpus");
    estate.coord.register_vector_store(&estate.handle, vectors);
}

fn recall(estate: &Estate) -> Vec<ConnectedMatch> {
    run_connected_recall(&estate.coord, &estate.handle, QUERY, "", Filter::Unconfirmed, 10, CONNECTED_DEFAULT_STEPS, NOW + 2_000).unwrap()
}

fn rows(matches: &[ConnectedMatch]) -> Vec<(&str, &str, &str, &str)> {
    matches.iter().map(|m| (m.id.as_str(), m.source.as_str(), m.room.as_str(), m.content.as_str())).collect()
}

// slow: live estate and corpus reindex
#[test]
fn connected_recall_empty_wing_normal_capture() {
    let mut estate = open_estate();
    let anchor = capture(&estate, "ledger", CONTENT);
    let tunnel_target = capture(&estate, "hall", "Tunnel target note.");
    let association_target = capture(&estate, "archive", "Association target note.");
    index_anchor(&mut estate, &anchor);
    let mut tunnel = Tunnel::new(Uuid::from_u128(0x7001).to_string(), "w".into(), "ledger".into(), "w".into(), "hall".into(), "relates".into(), "tester".into(), NOW);
    tunnel.kind = TunnelKind::References;
    tunnel.source_drawer_id = Some(anchor.id.clone());
    tunnel.target_drawer_id = Some(tunnel_target.id.clone());
    estate.store.add_tunnel(&tunnel).unwrap();
    estate.coord.associate(&estate.handle, AssociateFrame { a: anchor.id.clone(), b: association_target.id.clone(), weight: 1.0 }, NOW).unwrap();

    // Swift returns A/both/ledger, then W1/anchor/hall and W2/walk/archive,
    // with W1 and W2 tied at 1/62 and ordered by id. Scored recall proposes
    // W1 as a tunnel neighbour; Swift's empty-wing tunnel read finds no rows
    // because capture refuses an empty source wing.
    let mut tied = vec![
        (tunnel_target.id.as_str(), "anchor", "hall", "Tunnel target note."),
        (association_target.id.as_str(), "walk", "archive", "Association target note."),
    ];
    tied.sort_by_key(|row| row.0);
    let mut expected = vec![(anchor.id.as_str(), "both", "ledger", CONTENT)];
    expected.extend(tied);
    assert_eq!(rows(&recall(&estate)), expected);
}
