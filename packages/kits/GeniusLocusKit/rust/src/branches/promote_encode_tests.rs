// codechi:test rit
// promote_encode_tests.rs — the promote verb feeds the encode queue: promoted
// rows are BM25-searchable after the drain.

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

use crate::coordinator::EstateCoordinator;

// BR-8: promoted rows are enqueued for BM25/vector encoding via
// `capture_with_mode(Regular)`, not bypassing the encode queue via bare
// `Estate::capture`. After `await_encode_drain`, the promoted memory is
// BM25-searchable through the coordinator's hybrid recall path.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn br8_promoted_rows_are_semantically_searchable_after_drain() {
    use crate::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
    use crate::recall::{
        GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath,
        RecallFallbackPolicy, RecallOrigin,
    };
    use corpus_kit::corpus::EmbeddingModelConfig;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::filter::{Filter, RecallFrame};
    use persistence_kit::inmemory::InMemoryStorage;
    use std::sync::Arc;

    const T: i64 = 1_700_000_000_000;

    // Provision a GLK estate (corpus-backed so BM25 lane is live).
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    // The classifier's token is taken before the store opens on the storage.
    let new_database = match crate::estate_database_classifier::classify(storage.as_ref()) {
        Ok(crate::estate_database_classifier::EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), T, None).unwrap(),
    );
    let storage_dyn: Arc<dyn persistence_kit::storage::Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "br8-branch-encode-test".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("owner-br8"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate for br8");

    // Seed one row into the parent, derive a branch, add a new row
    // into the branch only (the post-derivation "new" row).
    let seed_frame = CaptureFrame::new(
        "seed row — present at derivation, not promoted",
        CaptureChannel::Typed,
        "lab",
        LatticeAnchor::udc("000"),
        "br8-agent",
        "test-model-v1",
    );
    // The seed only distinguishes the parent's snapshot from the promoted row;
    // only the post-derivation row needs the encode path under test.
    coord
        .estate_for(&handle).expect("parent estate")
        .capture(seed_frame, T)
        .expect("seed capture");

    let bid = coord
        .glk_derive_branch("br8-branch", &handle, T)
        .expect("derive branch");

    // Capture a distinctive phrase into the branch (post-derivation row).
    let branch_frame = CaptureFrame::new(
        "tangerine-unique-phrase-for-promote-encode-test",
        CaptureChannel::Typed,
        "lab",
        LatticeAnchor::udc("000"),
        "br8-agent",
        "test-model-v1",
    );
    coord
        .branch_handle_for(bid)
        .expect("branch exists")
        .capture(branch_frame, T)
        .expect("branch capture");

    // Promote the branch: post-derivation row should route through
    // capture_with_mode(Regular), enqueuing onto the Corpus ingest queue.
    let promoted = coord
        .glk_promote_branch(bid, &handle, T)
        .expect("promote branch");
    assert_eq!(promoted, 1, "exactly one post-derivation row promoted");

    // Drain the encode queue so the promoted row is indexed in BM25.
    coord
        .await_encode_drain(&handle)
        .expect("encode drain after promote");

    // Verify the promoted row is reachable via the BM25 (corpus) lane.
    let recall_req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Raw,
        10,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
    .with_query_text("tangerine-unique-phrase-for-promote-encode-test".to_string());

    let results = coord
        .recall_scored(&handle, recall_req, T)
        .expect("hybrid recall after promote");

    let found = results.hits.iter().any(|hit| {
        hit.sources.contains(&RecallEvidencePath::CorpusBm25)
    });
    assert!(
        found,
        "promoted row must be reachable via CorpusBm25 lane after drain; got {} hits",
        results.hits.len()
    );
}
