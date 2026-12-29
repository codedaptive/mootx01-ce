// Not a test file: the GLK estate, capture frame and hybrid recall request the
// encode-intake tests share. Both test programs include it: the unit program by
// `mod` (tests/main.rs), the integration program by path (integration/main.rs).
#![allow(dead_code)]

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

pub(crate) const NOW: i64 = 1_700_000_000_000; // capture instant, millis since epoch

/// Provision a GLK estate (mounts Corpus + VectorStore + the dedicated encode
/// queue). Mirrors the Swift `provisionGLKEstate()` helper. One in-memory
/// storage backs both the LocusKit estate and the Corpus/VectorStore.
pub(crate) fn provision_glk_estate() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let storage_dyn: Arc<dyn Storage> = storage;

    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Encode Intake Test Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    // Deterministic embedding model — reproducible, no CoreML.
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("owner-encode-intake-tests"),
            params,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    (coord, handle)
}

pub(crate) fn capture_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "encode-intake-tests",
        // "000" is the canonical unclassified sentinel (UDC root) — the
        // capture_with_mode seam classifies non-empty content on the way in
        // (one-door principle).
        LatticeAnchor::udc("000"),
        "encode-intake-tests",
        "test-model-v1",
    )
}

/// A hybrid recall request with the given query text (matches every newly
/// captured unconfirmed row, scored raw).
pub(crate) fn hybrid_request(query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query.to_string())
}
