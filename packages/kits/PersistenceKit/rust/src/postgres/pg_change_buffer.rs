//! `PgChangeBuffer`: a transaction's notifications, held until COMMIT.

use super::*;

/// A row or blob notification awaiting the outer transaction's outcome.
pub(super) enum PgPendingChange {
    Row(TableChange),
    Blob(BlobChange),
}

/// Write-ordered notifications delivered only after a successful COMMIT.
#[derive(Default)]
pub(super) struct PgChangeBuffer {
    changes: Vec<PgPendingChange>,
}

impl PgChangeBuffer {
    /// Record a row change without delivering it.
    pub(super) fn record_row(&mut self, change: TableChange) {
        self.changes.push(PgPendingChange::Row(change));
    }

    /// Record a blob change without delivering it.
    pub(super) fn record_blob(&mut self, change: BlobChange) {
        self.changes.push(PgPendingChange::Blob(change));
    }

    /// Take all recorded changes in write order, leaving the buffer empty.
    pub(super) fn drain(&mut self) -> Vec<PgPendingChange> {
        std::mem::take(&mut self.changes)
    }

    /// Drop all changes when the transaction does not commit.
    pub(super) fn discard(&mut self) {
        self.changes.clear();
    }
}
