//! BlobDirtyAccumulator: the last-write-wins accumulator of dirty blob keys.

use crate::blob_store::BlobKey;
use crate::observer::{BlobChange, BlobEvent};
use std::collections::BTreeMap;
use std::sync::Mutex;

// MARK: - BlobDirtyAccumulator

/// Thread-safe accumulator for dirty blob keys with last-write-wins semantics.
///
/// Populated via `accumulate` when the
/// observer channel delivers a `BlobChange`; drained before each sync run via
/// `drain`.
///
/// LAST-WRITE-WINS: a subsequent `Put` for the same key replaces an earlier
/// `Put` or `Delete`. A `Delete` after a `Put` for the same key records the
/// deletion — the destination will delete it on next sync.
///
/// `entries` is a BTreeMap keyed on BlobKey for deterministic drain ordering.
pub struct BlobDirtyAccumulator {
    entries: Mutex<BTreeMap<BlobKey, BlobDirtyEntry>>,
}

/// One entry in the blob dirty accumulator.
#[derive(Clone)]
pub(crate) struct BlobDirtyEntry {
    pub event: BlobEvent,
    /// Payload for Put events; None for Delete events.
    pub bytes: Option<Vec<u8>>,
}

impl BlobDirtyAccumulator {
    pub fn new() -> Self {
        BlobDirtyAccumulator {
            entries: Mutex::new(BTreeMap::new()),
        }
    }

    /// Record a blob change. Last-write-wins: a later event for the same key
    /// always replaces the earlier one.
    pub fn accumulate(&self, change: &BlobChange) {
        let mut guard = self.entries.lock().unwrap();
        guard.insert(change.key.clone(), BlobDirtyEntry {
            event: change.event,
            bytes: change.bytes.clone(),
        });
    }

    /// Drain all accumulated entries. The accumulator is cleared atomically.
    /// Returns entries in sorted key order for deterministic sync ordering.
    pub(crate) fn drain(&self) -> Vec<(BlobKey, BlobDirtyEntry)> {
        let mut guard = self.entries.lock().unwrap();
        let drained: Vec<(BlobKey, BlobDirtyEntry)> = guard
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        guard.clear();
        drained
    }

    /// Restore previously-drained entries after a failed sync run.
    ///
    /// RETRY-PRESERVATION: union semantics — keys dirtied DURING the failed run
    /// (already in the accumulator) are never overwritten by stale restored entries.
    /// Only entries whose key is NOT yet in the accumulator are inserted.
    pub(crate) fn restore(&self, entries: &[(BlobKey, BlobDirtyEntry)]) {
        let mut guard = self.entries.lock().unwrap();
        for (key, entry) in entries {
            guard.entry(key.clone()).or_insert_with(|| entry.clone());
        }
    }

    /// Current count — for tests.
    pub fn count(&self) -> usize {
        self.entries.lock().unwrap().len()
    }

    /// Insert a Put entry with nil bytes directly into the accumulator.
    ///
    /// Used only in tests to trigger the fail-loud nil-bytes path in
    /// `sync()` without going through the observer channel.
    /// The production `accumulate()` API always carries real bytes for
    /// Put events, so this path is unreachable from non-test code.
    #[cfg(test)]
    pub(crate) fn inject_nil_bytes_put(&self, key: BlobKey) {
        let mut guard = self.entries.lock().unwrap();
        guard.insert(key, BlobDirtyEntry { event: BlobEvent::Put, bytes: None });
    }
}
