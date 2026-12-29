//! NoOpObserver: an observer whose receivers deliver nothing.

use super::{StorageEvent, StorageObserver, TableChange};
use crate::error::StorageResult;
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver};

/// A no-op observer that produces empty receivers. Useful when the backend does not
/// support change notification.
pub struct NoOpObserver;

impl NoOpObserver {
    pub fn new() -> Self {
        NoOpObserver
    }
}

impl Default for NoOpObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageObserver for NoOpObserver {
    fn observe(
        &self,
        _table: &str,
        _events: BTreeSet<StorageEvent>,
    ) -> StorageResult<Receiver<TableChange>> {
        let (_tx, rx) = channel::<TableChange>();
        // _tx is dropped immediately so rx receives no events and
        // returns Disconnected on first recv.
        Ok(rx)
    }
    // Only no-op/custom observers use the disconnected default, not persisted backends.
}
