// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{frame, open_one, NOW};

// -----------------------------------------------------------------------
// Blocks write through their own handle (PERSISTENCEKIT_SPEC B-2a)
// -----------------------------------------------------------------------

/// `capture_batch` writes the batch in LocusKit's source transaction, a block
/// that writes through its own handle; the SSC facts follow, one write per
/// drawer, after it commits. `BlockHandleOnlyStorage` refuses a write through
/// the storage's outer row store while a block is open, so a batch block that
/// wrote through `storage.row_store()` fails here.
#[test]
fn capture_batch_blocks_write_through_their_own_handle() {
    use persistence_kit::test_support::BlockHandleOnlyStorage;
    use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let wrapped: Arc<dyn Storage> = Arc::new(BlockHandleOnlyStorage::new(Arc::clone(&base)));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(wrapped, NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let drawers = coord
        .capture_batch(&handle, vec![frame("Cryptography secures communication."), frame("Rivers carry sediment.")], NOW)
        .expect("capture_batch through the blocks' own handles");
    assert_eq!(drawers.len(), 2);
    assert_eq!(base.row_store().count("drawers", None).unwrap(), 2);
}

/// `capture_batch` writes every imported drawer's SSC facts after the batch
/// commits (one write per drawer, as Swift `captureBatch`).
// slow: both anchored SSC-facts fixtures require the bundled FDC canon; two source drawers are required to verify every batch row is enriched.
#[test]
fn capture_batch_writes_each_drawers_ssc_facts() {
    let (mut coord, handle) = open_one();
    let anchored = "Sanjay loves painting in Brazil and runs marathons in Rio.";
    let expected = genius_locus_kit::brain::enrichment_stage::facts(anchored)
        .expect("fixture content must anchor facts");
    let drawers = coord
        .capture_batch(&handle, vec![frame(anchored), frame("Priya reviewed the Geneva contract with Sarah.")], NOW)
        .expect("capture_batch");
    let estate = coord.estate_for(&handle).expect("estate");
    let first = estate.drawer_by_id(&drawers[0].id).expect("read").expect("row");
    assert_eq!(first.ssc_facts.as_deref(), Some(expected.as_str()));
    let second = estate.drawer_by_id(&drawers[1].id).expect("read").expect("row");
    assert_eq!(second.ssc_facts, genius_locus_kit::brain::enrichment_stage::facts(
        "Priya reviewed the Geneva contract with Sarah."), "every imported drawer's facts are written");
}
