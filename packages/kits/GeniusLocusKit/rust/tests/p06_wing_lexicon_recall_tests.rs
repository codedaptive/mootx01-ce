// codechi:test rit
use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring,
    RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Column, StoragePredicate, TypedValue};

const NOW: i64 = 1_790_000_100;

fn request(query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(RecallFrame::new(vec![Filter::Unconfirmed, Filter::InWing("Engineering".into())]),
        GLKRecallMode::CorpusOnly, GLKRecallScoring::Raw, 20,
        RecallFallbackPolicy::FailClosed, RecallOrigin::Internal).with_query_text(query)
}

#[test]
fn public_neighbor_and_expanded_recall_retrieve_a_query_miss() {
    let mut coordinator = EstateCoordinator::new();
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(estate, OwnerCredentials::new("p06-lexicon-owner"), 0, 100).unwrap();
    let backing = coordinator.inventory_snapshot_storage(&handle).unwrap();
    let corpus = attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);

    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();

    let sources = [
        ("timeout latency issue", "train-a"),
        ("timeout latency issue", "train-b"),
        ("timeout latency issue", "train-c"),
        ("latency incident beacon", "expanded-only-target"),
    ];
    let mut target_id = String::new();
    for (text, key) in sources {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "p06-lexicon",
            LatticeAnchor::udc("000"), "p06-tests", "deterministic");
        frame.wing = Some("Engineering".into());
        let drawer = coordinator.capture(&handle, frame, NOW).unwrap();
        assert!(corpus.index_content(&drawer.id, NOW).unwrap(), "captured drawer {} must index", drawer.id);
        if key == "expanded-only-target" { target_id = drawer.id; }
    }
    register_attached(&mut coordinator, &handle, corpus);

    let storage = coordinator.inventory_snapshot_storage(&handle).unwrap();
    let rows = storage.row_store().query("nodes", Some(&StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("nodes", "depth"), TypedValue::Int(1)),
        StoragePredicate::IsNull(Column::new("nodes", "tombstoned_hlc")),
    ])), &[], None, None).unwrap();
    let wing_id = rows.iter().find_map(|row| {
        if row.get("display_name") != Some(&TypedValue::Text("Engineering".into())) { return None; }
        match row.get("id") {
            Some(TypedValue::Uuid(id)) => Some(id.to_string().to_lowercase()),
            Some(TypedValue::Text(id)) => Some(id.to_lowercase()),
            _ => None,
        }
    }).expect("canonical Engineering wing UUID");

    let built = coordinator.rebuild_wing_lexicon(&handle, &wing_id, NOW, 32).unwrap();
    assert!(built.completed && built.new_generation.is_some());
    let neighbours = coordinator.query_wing_lexicon(&handle, &wing_id, "timeout", 32).unwrap();
    assert_eq!(neighbours.read_receipt.availability, "available");
    assert!(neighbours.items.iter().any(|item| item.id == "latency"));

    let ordinary_request = request("timeout");
    let ordinary = coordinator.recall_scored(&handle, ordinary_request.clone(), NOW).unwrap();
    assert!(!ordinary.hits.iter().any(|hit| hit.id == target_id));
    let default_expansion = coordinator.recall_with_wing_lexicon(
        &handle, ordinary_request.clone(), &wing_id, 0, 128, NOW).unwrap();
    assert_eq!(default_expansion.hits.iter().map(|hit| &hit.id).collect::<Vec<_>>(),
        ordinary.hits.iter().map(|hit| &hit.id).collect::<Vec<_>>());

    let expanded = coordinator.recall_with_wing_lexicon(
        &handle, ordinary_request, &wing_id, 32, 128, NOW).unwrap();
    assert!(expanded.hits.iter().any(|hit| hit.id == target_id),
        "Q05 expanded recall must retrieve a source indexed only under its neighbor term");
}
