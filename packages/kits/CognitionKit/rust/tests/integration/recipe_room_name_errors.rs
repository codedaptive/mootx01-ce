//! Recipe callers must surface a failed room-node read rather than return rows
//! with missing names: connected recall, scoped recall, and estate divergence
//! return `RecipeRunError::Substrate` with operation `try_resolve_drawer_node_names`.
//! The failure comes from a corrupted node row in a real estate (an
//! `EstateCoordinator` over a drawer store), so this is an integration test.
//! Estate divergence also surfaces a failed recall (a closed estate handle) as
//! operation `recall`.

use std::{collections::BTreeMap, sync::Arc};

use cognition_kit::connected_recall::{run_connected_recall, CONNECTED_DEFAULT_STEPS};
use cognition_kit::scoped_recall::{
    run_scoped_recall, SCOPED_DEFAULT_FACT_MATCHES, SCOPED_DEFAULT_SCOPE_HITS,
    SCOPED_DEFAULT_SEED_FACTS,
};
use cognition_kit::{try_run_estate_divergence, RecipeRunError, SubstrateError};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::support::attached_corpus::attached_corpus;
use crate::support::flat_provider::FlatProvider;

const NOW: i64 = 1_700_000_000;
const CONTENT: &str = "Bruno Petrov said the aunt email address is aunt@example.com";

struct Fixture {
    coord: EstateCoordinator,
    handle: EstateHandle,
    store: Arc<dyn DrawerStore>,
    drawer_id: String,
    parent_id: String,
}

fn fixture() -> Fixture {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100).unwrap();
    let mut frame = CaptureFrame::new(
        CONTENT, CaptureChannel::Typed, "ledger", LatticeAnchor::udc("0"), "alice", "test-v1",
    );
    frame.wing = Some("w".to_string());
    let drawer = coord.capture(&handle, frame, NOW).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Pretrained { provider: Box::new(FlatProvider) }]);
    corpus.index_content(&drawer.id, NOW).unwrap();
    coord.register_corpus(&handle, corpus).expect("register the attached corpus");
    Fixture { coord, handle, store, drawer_id: drawer.id, parent_id: drawer.parent_node_id }
}

fn corrupt_room(fixture: &Fixture) {
    let rows = fixture.store.storage().unwrap().row_store();
    let updated = rows.update(
        "nodes",
        BTreeMap::from([("created_hlc".to_string(), TypedValue::Text("invalid".to_string()))]),
        &StoragePredicate::Eq(Column::new("nodes", "id"), TypedValue::Text(fixture.parent_id.clone())),
    ).unwrap();
    assert_eq!(updated, 1, "the captured drawer's parent must be corrupted");
    assert!(fixture.coord.try_resolve_drawer_node_names(&fixture.handle, &[fixture.parent_id.clone()]).is_err());
}

fn substrate_error<T: std::fmt::Debug>(result: Result<T, RecipeRunError>) -> SubstrateError {
    match result {
        Err(RecipeRunError::Substrate(error)) => error,
        other => panic!("expected substrate error, got {other:?}"),
    }
}

/// Opens a second estate on the fixture's coordinator with one ledger capture;
/// returns its handle and the captured drawer's parent node id.
fn second_estate(f: &mut Fixture) -> (EstateHandle, String) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let b = f.coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    let mut capture = CaptureFrame::new(
        CONTENT, CaptureChannel::Typed, "ledger", LatticeAnchor::udc("0"), "alice", "test-v1",
    );
    capture.wing = Some("w".to_string());
    let drawer = f.coord.capture(&b, capture, NOW).unwrap();
    (b, drawer.parent_node_id)
}

#[test]
fn estate_divergence_surfaces_room_node_read_failure() {
    let mut f = fixture();
    let (b, b_parent_id) = second_estate(&mut f);
    assert_ne!(f.parent_id, b_parent_id);

    let frame = || RecallFrame::new(vec![Filter::Unconfirmed]);
    let result = try_run_estate_divergence(&f.coord, &f.handle, &b, frame, NOW + 10).unwrap();
    assert_eq!((result.a_count, result.b_count), (1, 1));
    assert!(result.divergence.jensen_shannon.abs() < 1e-5);

    corrupt_room(&f);
    assert!(f.coord.recall(&f.handle, frame(), NOW + 10).is_ok());
    let error = substrate_error(try_run_estate_divergence(
        &f.coord, &f.handle, &b, frame, NOW + 10,
    ));
    assert_eq!(error.operation, "try_resolve_drawer_node_names");
}

#[test]
fn estate_divergence_surfaces_recall_failure() {
    let mut f = fixture();
    let (b, _) = second_estate(&mut f);
    f.coord.close(&b).unwrap();
    let frame = || RecallFrame::new(vec![Filter::Unconfirmed]);
    // A closed handle is stale: recall on it fails.
    assert!(f.coord.recall(&b, frame(), NOW + 10).is_err());
    let error = substrate_error(try_run_estate_divergence(
        &f.coord, &f.handle, &b, frame, NOW + 10,
    ));
    assert_eq!(error.operation, "recall");
}

#[test]
fn connected_recall_surfaces_room_node_read_failure() {
    let f = fixture();
    // An empty wing skips the wing-scoped tunnel read (`recall_tunnels`), which
    // would fail first on the corrupted node and hide the name-resolution error.
    let run = || run_connected_recall(
        &f.coord, &f.handle, "Bruno Petrov", "", Filter::Unconfirmed, 10,
        CONNECTED_DEFAULT_STEPS, NOW + 10,
    );
    assert!(run().unwrap().iter().any(|row| row.id == f.drawer_id));
    corrupt_room(&f);
    let error = substrate_error(run());
    assert_eq!(error.operation, "try_resolve_drawer_node_names");
}

#[test]
fn scoped_recall_surfaces_room_node_read_failure() {
    let f = fixture();
    let run = || run_scoped_recall(
        &f.coord, &f.handle, "Bruno Petrov", "aunt email address", "", Filter::Unconfirmed, 10,
        SCOPED_DEFAULT_SCOPE_HITS, SCOPED_DEFAULT_SEED_FACTS, SCOPED_DEFAULT_FACT_MATCHES, NOW + 10,
    );
    assert!(run().unwrap().iter().any(|row| row.id == f.drawer_id));
    corrupt_room(&f);
    let error = substrate_error(run());
    assert_eq!(error.operation, "try_resolve_drawer_node_names");
}
