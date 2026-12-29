//! The SQLite `DatasetStore`: `SqliteDatasetStoreShim`.

use super::*;

/// SQLite implementation of `DatasetStore`.
///
/// Shares `Arc<Mutex<Inner>>` with `SqliteStorage` so all dataset operations
/// are serialized on the same SQLite connection as RowStore and BlobStore.
/// Created by `Storage::dataset_store()` on `SqliteStorage`.
pub struct SqliteDatasetStoreShim {
    pub(super) inner: Arc<Mutex<Inner>>,
    /// Shared with `SqliteStorage` and `SqliteRowStore` — see
    /// `TxCoordinator`.
    pub(super) tx_coord: Arc<TxCoordinator>,
}
