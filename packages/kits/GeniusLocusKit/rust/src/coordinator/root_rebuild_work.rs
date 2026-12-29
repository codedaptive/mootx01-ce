use std::sync::Arc;

use locus_kit::estate::Estate;

use super::RoomRollupWatch;

pub(crate) struct RootRebuildWork {
    pub(crate) estate: Estate,
    pub(crate) watch: Arc<RoomRollupWatch>,
    pub(crate) landed: u64,
    pub(crate) now_millis: i64,
}
