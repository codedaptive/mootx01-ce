//! `SurfacedRecallLedger`'s constructor, recorder and lookups.

use super::{LedgerEntry, SurfacedRecallLedger};

impl SurfacedRecallLedger {
    /// Create a new empty ledger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record that `drawer_ids` were just surfaced by `moot_memory_search`.
    ///
    /// `surfaced_at_secs` is the wall-clock time of the recall (Unix epoch
    /// seconds). Any existing entry for the same id is overwritten with the
    /// latest surfaced_at so the retention window stays current.
    pub fn record_surfaced(&self, drawer_ids: &[String], surfaced_at_secs: i64) {
        if let Ok(mut map) = self.inner.lock() {
            for id in drawer_ids {
                map.insert(
                    id.clone(),
                    LedgerEntry {
                        drawer_id: id.clone(),
                        surfaced_at_secs,
                    },
                );
            }
        }
    }

    /// Look up the ledger entry for `drawer_id`. Returns `None` if the id
    /// was never surfaced in this session.
    pub fn get(&self, drawer_id: &str) -> Option<LedgerEntry> {
        self.inner
            .lock()
            .ok()
            .and_then(|map| map.get(drawer_id).cloned())
    }

    /// Returns true if `drawer_id` was surfaced in this session.
    pub fn contains(&self, drawer_id: &str) -> bool {
        self.inner
            .lock()
            .ok()
            .map(|map| map.contains_key(drawer_id))
            .unwrap_or(false)
    }
}
