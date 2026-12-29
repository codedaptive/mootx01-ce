//! DirtyDrain: one atomic drain of the dirty-set at all three resolutions.

use super::DirtyKey;

// MARK: - DirtyDrain

/// One atomic drain of the dirty-set, at all three resolutions the session
/// tracks. Draining is all-or-nothing: a caller can never take the keys and
/// leave the table-granularity dirt behind, which is what would let a
/// value-less change fall out of the cycle unnoticed.
#[derive(Debug, Clone, Default)]
pub struct DirtyDrain {
    /// Rows the session could name, because their change carried its
    /// primary-key values.
    pub keys: Vec<DirtyKey>,
    /// Tables carrying at least one change the session could NOT name, but
    /// CAN re-scan. Each is re-read in full and reconciled against the
    /// destination during the sync run.
    pub rescan_tables: Vec<String>,
    /// Tables carrying a change the session can neither name nor re-scan,
    /// because the table declares no primary key and reconciliation has no
    /// column set to compare on. A cycle carrying any of these is INCOMPLETE.
    pub unresolvable_tables: Vec<String>,
}

impl DirtyDrain {
    /// True only when the session observed nothing at all. Changes the session
    /// could not key are NOT nothing, and must never collapse into this signal
    /// — that collapse is the whole of the silence.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.rescan_tables.is_empty() && self.unresolvable_tables.is_empty()
    }
}
