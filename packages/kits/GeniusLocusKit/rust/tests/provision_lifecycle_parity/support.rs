// Shared setup for the provision_lifecycle_parity pieces: stores, provision params, and
// node-tree name lookups.

use std::sync::Arc;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::{EstateHandle, NewEstateDatabase};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

/// Resolve (wing_name, room_name) for a drawer via the coordinator's
/// node-tree lookup (node-tree integrity: Drawer no longer has wing/room fields).
pub(super) fn resolve_names(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    drawers: &[genius_locus_kit::Drawer],
) -> std::collections::HashMap<String, (String, String)> {
    let node_ids: Vec<String> = drawers.iter().map(|d| d.parent_node_id.clone()).collect();
    coord.try_resolve_drawer_node_names(handle, &node_ids).expect("resolve node names")
}

/// Get the wing display name for a single drawer from a pre-resolved names map.
pub(super) fn wing_of(
    names: &std::collections::HashMap<String, (String, String)>,
    drawer: &genius_locus_kit::Drawer,
) -> String {
    names.get(&drawer.parent_node_id)
        .map(|(w, _)| w.clone())
        .unwrap_or_default()
}

/// Get the room display name for a single drawer from a pre-resolved names map.
pub(super) fn room_of(
    names: &std::collections::HashMap<String, (String, String)>,
    drawer: &genius_locus_kit::Drawer,
) -> String {
    names.get(&drawer.parent_node_id)
        .map(|(_, r)| r.clone())
        .unwrap_or_default()
}

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────

pub(super) const NOW: i64 = 1_700_000_000;

// MARK: - Helpers

/// The classifier's token for a storage no store has opened yet.
pub(super) fn token(storage: &dyn Storage) -> NewEstateDatabase {
    match classify(storage) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    }
}

/// Create a paired (DrawerStore, Storage) from a single InMemoryStorage so one
/// in-memory instance backs both the LocusKit estate and the Corpus/VectorStore.
/// This is the idiomatic pattern for tests — mirrors Swift's single InMemoryStorage.
/// The classifier's token is taken first, before the store opens on the storage.
pub(super) fn make_stores() -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = token(storage.as_ref());
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    (new_database, store as Arc<dyn DrawerStore>, storage as Arc<dyn Storage>)
}

pub(super) fn glk_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}

pub(super) fn corpus_only_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::CorpusOnly,
        zoom_window_low: 2,
        zoom_window_high: 8,
        framework_profile: "CorpusTest".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}

pub(super) fn locus_only_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::LocusOnly,
        zoom_window_low: 0,
        zoom_window_high: 5,
        framework_profile: "MinimalProfile".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}
