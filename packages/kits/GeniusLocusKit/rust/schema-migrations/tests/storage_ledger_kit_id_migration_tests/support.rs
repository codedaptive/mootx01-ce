//! Shared setup for the 1.4 -> 1.5 kit-id tests: ledger seeding, a stamped in-memory estate
//! and the readers the tests share.

use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::STORAGE_LEDGER_KIT_ID_RENAMES;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{SchemaDeclaration, Storage};

pub(super) const NOW: i64 = 1_756_000_000_000; // millis

pub(super) fn seed_ledger(storage: &Arc<dyn Storage>, kit_id: &str, version: i32) {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let tables = if kit_id == pairs.vector_store.from {
        synapsekit::VectorStore::schema_declaration().tables
    } else if kit_id == pairs.representation_claims.from {
        synapsekit::VectorRepresentationClaims::schema_declaration().tables
    } else {
        vec![]
    };
    storage
        .open(&SchemaDeclaration::new(kit_id, version, tables))
        .expect("seed ledger row");
}

pub(super) fn version(storage: &Arc<dyn Storage>, kit_id: &str) -> i32 {
    storage
        .current_schema_version_for(kit_id)
        .expect("read ledger version")
}

/// Open an in-memory estate stamped at `stamp_version`, carrying the old
/// vector-tier ledger rows when `with_old_rows`.
pub(super) fn make_estate(
    stamp_version: EstateFormatVersion,
    with_old_rows: bool,
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Arc<dyn Storage>,
) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let storage: Arc<dyn Storage> = store
        .storage()
        .expect("InMemoryDrawerStore exposes storage");
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    if with_old_rows {
        seed_ledger(&storage, pairs.vector_store.from, 6);
        seed_ledger(&storage, pairs.representation_claims.from, 1);
    }
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(stamp_version, NOW)
        .expect("stamp estate format");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig15-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    (coord, handle, storage)
}

pub(super) fn read_stamp(storage: &Arc<dyn Storage>) -> EstateFormatVersion {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read format version")
        .expect("version must be set")
}
