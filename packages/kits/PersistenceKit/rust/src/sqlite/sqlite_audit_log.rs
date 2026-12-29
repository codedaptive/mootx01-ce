//! The SQLite `AuditLog`: `SqliteAuditLog`.

use super::*;

pub(super) struct SqliteAuditLog {
    pub(super) inner: Arc<Mutex<Inner>>,
    /// Shared bracket owner: audit appends take a `WriteTurn` so a write from
    /// another thread never joins an open bracket.
    pub(super) tx_coord: Arc<TxCoordinator>,
}
