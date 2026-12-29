use super::SqliteDrawerStore;
use crate::drawer_store_inmemory::DrawerStoreCore;
use crate::error::LocusKitError;
use persistence_kit::Storage;
use std::sync::Arc;
use substrate_types::hlc::HLCGenerator;

impl SqliteDrawerStore {
    pub fn from_storage(
        storage: Arc<dyn Storage>,
        now: i64,
        hlc: Option<HLCGenerator>,
        frozen: bool,
    ) -> Result<Self, LocusKitError> {
        DrawerStoreCore::open_over(storage, now, hlc, frozen).map(Self)
    }
}
