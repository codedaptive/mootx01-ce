// codechi:test rit
// Past 150 lines: its three encode-drain tests run 35 to 58 lines each, moved whole.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::WriteMode;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use crate::encode_intake_support::{capture_frame, hybrid_request, provision_glk_estate, NOW};

// MARK: - await_encode_drain settles a regular write

/// await_encode_drain() returns once the encode queue is empty: after a regular
/// write it returns with the corpus_encode lane at 0 pending and 0 in flight, and
/// the written drawer recalls.
#[test]
fn await_encode_drain_returns_when_empty() {
    use genius_locus_kit::coordinator::DrainStatus;

    let (mut coord, handle) = provision_glk_estate();
    let drawer = coord
        .capture_with_mode(
            &handle,
            capture_frame("quartz feldspar mica granite drain probe"),
            NOW,
            WriteMode::Regular,
        )
        .expect("regular capture");
    coord.await_encode_drain(&handle).expect("await_encode_drain");

    let statuses = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    let encode = statuses
        .iter()
        .find(|s| s.name == DrainStatus::CORPUS_ENCODE_NAME)
        .expect("a GLK estate reports the corpus_encode lane");
    assert_eq!(
        (encode.pending, encode.in_flight),
        (0, 0),
        "the encode queue is empty when await_encode_drain returns; got {encode:?}"
    );
    let result = coord
        .recall_scored(&handle, hybrid_request("feldspar granite"), NOW + 1)
        .expect("recall_scored");
    assert!(
        result
            .hits
            .iter()
            .any(|h| h.drawer.as_ref().map(|d| d.id.as_str()) == Some(drawer.id.as_str())),
        "the drained drawer recalls"
    );
}

// MARK: - LocusOnly estate degrades both modes to row-only (no encode queue)

/// A LocusOnly estate registers no Corpus, so it mounts no encode queue and both
/// write modes degrade to row-only without error: each row is stored, no
/// corpus_encode lane is reported, and await_encode_drain is a no-op.
#[test]
fn locus_only_degrades_both_modes_to_row_only() {
    use genius_locus_kit::coordinator::DrainStatus;

    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "LocusOnly Estate".to_string(),
        kind: EstateKind::LocusOnly,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "PersonalLifeMgmt".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("owner"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision LocusOnly");

    // Both modes store the row and return Ok; no corpus to feed.
    let regular = coord
        .capture_with_mode(&handle, capture_frame("a note"), NOW, WriteMode::Regular)
        .expect("regular on locus-only");
    let impatient = coord
        .capture_with_mode(&handle, capture_frame("b note"), NOW + 1, WriteMode::Impatient)
        .expect("impatient on locus-only");
    for (drawer, content) in [(&regular, "a note"), (&impatient, "b note")] {
        let stored = coord
            .estate_for(&handle)
            .expect("estate")
            .get_drawer(&drawer.id)
            .expect("read")
            .expect("the row is stored");
        assert_eq!(stored.content, content, "the stored row keeps the captured content");
    }
    assert!(
        !coord
            .drain_statuses_at(&handle, NOW + 1)
            .expect("drain_statuses")
            .iter()
            .any(|s| s.name == DrainStatus::CORPUS_ENCODE_NAME),
        "a LocusOnly estate reports no corpus_encode lane"
    );
    // await_encode_drain is a no-op when no queue is mounted.
    coord.await_encode_drain(&handle).expect("no-op drain");
}

// MARK: - Blocked-encode lane

/// A record the encode drain gave up on is off both queue frontiers, so the
/// `corpus_encode` lane reads idle while the record has no index. The
/// `corpus_encode_blocked` lane carries it as pending, so a settle loop or
/// build barrier that reads every lane cannot call the estate complete; the
/// finisher's `encode_settled` gate still keys on the queue alone. Twin of
/// Swift `BlockedEncodeDrainLaneTests`.
#[test]
fn a_blocked_encode_record_is_owed_on_its_own_lane() {
    use genius_locus_kit::coordinator::DrainStatus;

    let (mut coord, handle) = provision_glk_estate();
    let healthy = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    assert!(
        !healthy
            .iter()
            .any(|s| s.name == DrainStatus::CORPUS_ENCODE_BLOCKED_NAME),
        "a healthy estate renders no blocked lane"
    );

    // A failure that is not a busy store: the drain spends its attempt budget
    // and replies Blocked.
    let corpus = coord.corpus_for(&handle).expect("corpus registered");
    corpus.arm_ingest_failure_hook(Some(Box::new(|_id: &str| {
        Err(corpus_kit::CorpusKitError::StoreUnavailable(
            "SqliteFailure(Error { code: DiskFull, extended_code: 13 }, None)".to_string(),
        ))
    })));
    coord
        .capture_with_mode(
            &handle,
            capture_frame("quince marmalade blocked encode record"),
            NOW,
            WriteMode::Regular,
        )
        .expect("regular capture");
    coord.await_encode_drain(&handle).expect("await_encode_drain");

    let statuses = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    let encode = statuses
        .iter()
        .find(|s| s.name == DrainStatus::CORPUS_ENCODE_NAME)
        .expect("corpus_encode lane");
    assert_eq!((encode.pending, encode.in_flight), (0, 0), "the queue reads idle");
    let blocked = statuses
        .iter()
        .find(|s| s.name == DrainStatus::CORPUS_ENCODE_BLOCKED_NAME)
        .expect("the blocked record is reported on its own lane");
    assert_eq!(blocked.pending, 1);
    assert!(blocked.is_draining(), "owed work reads as draining to a barrier");
    assert!(
        DrainStatus::encode_settled(&statuses),
        "the finisher's gate keys on the queue, not on the blocked lane"
    );
}
