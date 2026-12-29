// codechi:test rit
// basis_retrain_owed_tests.rs — a handle not in the registry answers false (spec B-2).
// Swift twin: Tests/Integration/GeniusLocusKitIntegrationTests/StaleHandleSiblingTests+Defaults.swift.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// An open estate with an attached default-ensemble Corpus. Random indexing is
/// trainable and nothing has trained it, so the Corpus owes a retrain.
fn open_with_untrained_corpus() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("basis-retrain-owed-tests"), 0, 999).unwrap();
    let corpus = crate::attached_corpus::attached_corpus(
        &coord,
        &handle,
        corpus_kit_providers::default_ensemble(),
    );
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    (coord, handle)
}

#[test]
fn a_mid_close_handle_owes_no_basis_retrain() {
    let (mut coord, handle) = open_with_untrained_corpus();
    let open = coord.basis_retrain_owed(&handle);
    assert!(matches!(open, Ok(true)), "a never-trained corpus owes; got {open:?}");

    // Close drops the registry entry; putting the Corpus back leaves the
    // mid-close state: a Corpus registered with no registry entry.
    let corpus = coord.corpus_for(&handle).expect("corpus registered");
    coord.close(&handle).expect("close");
    coord.register_corpus(&handle, corpus).expect("re-register corpus");

    let mid_close = coord.basis_retrain_owed(&handle);
    assert!(matches!(mid_close, Ok(false)), "got {mid_close:?}");
}
