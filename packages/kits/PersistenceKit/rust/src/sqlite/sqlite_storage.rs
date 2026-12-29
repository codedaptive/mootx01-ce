//! The SQLite storage handle: `SqliteStorage`.

use super::*;

pub struct SqliteStorage {
    pub(super) config: EstateConfiguration,
    /// See `Storage::encryption_pending`: decided once in `new`, from the file
    /// as it was at open (ruling R-32).
    pub(super) encryption_pending: bool,
    pub(super) inner: Arc<Mutex<Inner>>,
    pub(super) observers: Arc<ObserverRegistry>,
    /// Owns the whole transaction bracket — not just one nest_begin/
    /// nest_commit/nest_rollback call — across both entry points that can
    /// open one on this connection: `transaction()` and `append_rows`. There
    /// is ONE connection per instance, and on the SAME connection a
    /// concurrent second `BEGIN IMMEDIATE` is not SQLITE_BUSY (that applies
    /// across connections) — it is "cannot start a transaction within a
    /// transaction". Two in-process threads legitimately share one instance
    /// (e.g. the corpus ingest queue's background drain loop and the
    /// foreground `await_ingest_drain` pump), so the bracket must self-serialize
    /// and must not let an unrelated thread's independent bracket silently nest
    /// inside this one via the shared `tx_depth` counter — see `TxCoordinator`.
    /// Cloned into `SqliteRowStore`, `SqliteBlobStore`, `SqliteAuditLog` and
    /// `SqliteDatasetStoreShim` so every entry point shares one owner, and so
    /// every plain write from another thread waits for an open bracket instead
    /// of joining it.
    pub(super) tx_coord: Arc<TxCoordinator>,
    pub(super) cache: Option<Arc<CachingRowStore>>,
    pub(super) invalidator: Option<crate::cache_invalidator::CacheInvalidatorRunner>,
}
