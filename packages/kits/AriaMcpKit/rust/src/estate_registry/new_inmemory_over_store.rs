//! `EstateRegistry::new_inmemory_over_store`: an in-memory registry opened over
//! a store the caller built. Compiled only for tests and the `test-seams`
//! feature; not product API.

use std::sync::Arc;

use genius_locus_kit::NewEstateDatabase;
use locus_kit::drawer_store::DrawerStore;

use super::{new_inmemory_coordinator, open_inmemory_estate, EstateOpening, EstateRegistry};

impl EstateRegistry {
    /// Construct a registry whose default estate is a new in-memory estate
    /// opened over `store`, under `opening`, with the same coordinator setup
    /// and open path as `new_inmemory_with`. A failed open, a poisoned
    /// coordinator lock during it included, is returned as an error, never a
    /// panic.
    ///
    /// `new_database` must be `classify`'s token for `store.storage()`, minted
    /// before the store was built. A token for any other storage is refused
    /// when the open gives the estate its current layout, and the open closes
    /// the estate again and returns that error.
    ///
    /// The coordinator retains `store.storage()` as the estate's storage, so
    /// the sensitivity-read audit append goes there. A test that needs its
    /// own `Storage` under the store builds it with LocusKit's test-seams
    /// `InMemoryDrawerStore::with_dyn_storage`.
    ///
    /// Test support behind `cfg(test)` or the `test-seams` feature; not
    /// product API.
    pub fn new_inmemory_over_store(
        store: Arc<dyn DrawerStore>,
        new_database: NewEstateDatabase,
        opening: EstateOpening,
    ) -> Result<Self, String> {
        let coord = Arc::new(std::sync::Mutex::new(new_inmemory_coordinator(&opening)));
        open_inmemory_estate(&coord, store, new_database, opening).map(Self::assemble)
    }
}
