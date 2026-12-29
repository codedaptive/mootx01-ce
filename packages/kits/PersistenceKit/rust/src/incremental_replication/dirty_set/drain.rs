//! DirtySet: drain, restore, and the counts tests read.

use super::DirtySet;
use crate::incremental_replication::DirtyDrain;

impl DirtySet {
    /// Drain everything accumulated since the last drain, sorted for
    /// deterministic sync ordering. All three sets are cleared atomically —
    /// see `DirtyDrain`.
    pub fn drain(&self) -> DirtyDrain {
        let mut entries = self.entries.lock().unwrap();
        let mut rescan = self.rescan_tables.lock().unwrap();
        let mut unresolvable = self.unresolvable_tables.lock().unwrap();
        let drained = DirtyDrain {
            keys: entries.iter().cloned().collect(),
            rescan_tables: rescan.iter().cloned().collect(),
            unresolvable_tables: unresolvable.iter().cloned().collect(),
        };
        entries.clear();
        rescan.clear();
        unresolvable.clear();
        drained
    }

    /// Restore previously-drained keys into the dirty-set after a failed sync run.
    ///
    /// RETRY-PRESERVATION CONTRACT: when sync aborts after a drain, the caller
    /// restores the drained keys so a subsequent retry re-attempts the same rows.
    ///
    /// Union semantics: keys dirtied DURING the failed run (accumulated between
    /// the drain and the restore call) are preserved unchanged. `BTreeSet::insert`
    /// is a no-op when the element already exists, so newer dirt for the same row
    /// is never overwritten by a stale restored key. This is correct: the newer
    /// event subsumes the restored one, and retrying with it is safe and sufficient.
    ///
    /// All three resolutions are restored together. Restoring only the keys
    /// would drop the table-granularity dirt on a failed run, which is the same
    /// silent loss this session exists to prevent — just moved to the retry path.
    ///
    /// Locks are taken in the same order as `drain` (entries, rescan,
    /// unresolvable); nothing in this type takes them in any other order.
    pub fn restore(&self, drained: &DirtyDrain) {
        let mut entries = self.entries.lock().unwrap();
        let mut rescan = self.rescan_tables.lock().unwrap();
        let mut unresolvable = self.unresolvable_tables.lock().unwrap();
        for key in &drained.keys {
            entries.insert(key.clone());
        }
        for table in &drained.rescan_tables {
            rescan.insert(table.clone());
        }
        for table in &drained.unresolvable_tables {
            unresolvable.insert(table.clone());
        }
    }

    /// Count of individually-named dirty rows — for tests. Table-granularity
    /// dirt is deliberately NOT counted here: one entry stands for an unknown
    /// number of rows, so folding it into this number would make the count mean
    /// two different things. Use `pending_rescan_tables` for that.
    pub fn count(&self) -> usize {
        self.entries.lock().unwrap().len()
    }

    /// Tables awaiting a whole-table re-scan, sorted — for tests.
    pub fn pending_rescan_tables(&self) -> Vec<String> {
        self.rescan_tables.lock().unwrap().iter().cloned().collect()
    }

    /// Tables carrying a change that can be neither named nor reconciled,
    /// sorted — for tests.
    pub fn pending_unresolvable_tables(&self) -> Vec<String> {
        self.unresolvable_tables
            .lock()
            .unwrap()
            .iter()
            .cloned()
            .collect()
    }
}
