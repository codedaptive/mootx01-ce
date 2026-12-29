//! The SQLite `BlobStore`: `SqliteBlobStore`.

use super::*;

pub(super) struct SqliteBlobStore {
    pub(super) inner: Arc<Mutex<Inner>>,
    /// Shared bracket owner: blob writes take a `WriteTurn` so a write from
    /// another thread never joins an open bracket.
    pub(super) tx_coord: Arc<TxCoordinator>,
}
