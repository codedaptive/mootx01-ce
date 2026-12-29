use std::sync::Arc;

use super::RoomRollupWatch;

pub(crate) struct RootRebuildRan {
    pub(crate) watch: Arc<RoomRollupWatch>,
    pub(crate) landed: u64,
    pub(crate) result: Result<(), String>,
}
