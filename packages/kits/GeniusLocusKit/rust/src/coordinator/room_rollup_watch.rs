use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct RoomRollupWatch {
    pub(crate) pending: Mutex<Option<HashMap<uuid::Uuid, i64>>>,
    pub(crate) root_rebuild_owed: AtomicBool,
    pub(crate) rollups_landed: AtomicU64,
}
