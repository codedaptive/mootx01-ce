use super::CHUNKS_TABLE;
use crate::erasure_store::ERASURES_TABLE;

/// A table whose sync-tagged writes the seam guards.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GuardedTable {
    /// `chunks`.
    Chunks,
    /// `corpus_erasures`.
    Erasures,
}

impl GuardedTable {
    /// The guarded table `table` names, if any. The comparison ignores ASCII case because
    /// SQLite's table-name resolution does, and folds no other letter because SQLite's does not:
    /// a name SQLite resolves to a guarded table is guarded, and no other (SPEC § 13.4).
    pub(super) fn named(table: &str) -> Option<Self> {
        if table.eq_ignore_ascii_case(CHUNKS_TABLE) {
            Some(GuardedTable::Chunks)
        } else if table.eq_ignore_ascii_case(ERASURES_TABLE) {
            Some(GuardedTable::Erasures)
        } else {
            None
        }
    }
}
