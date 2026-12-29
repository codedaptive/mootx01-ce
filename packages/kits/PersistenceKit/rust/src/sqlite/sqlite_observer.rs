//! The SQLite `StorageObserver`: `SqliteObserver`.

use super::*;

pub(super) struct SqliteObserver {
    pub(super) observers: Arc<ObserverRegistry>,
}
