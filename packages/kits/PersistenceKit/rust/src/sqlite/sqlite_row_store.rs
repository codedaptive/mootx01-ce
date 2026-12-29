//! The SQLite `RowStore`: `SqliteRowStore`.

use super::*;

pub(super) struct SqliteRowStore {
    /// The connection, and with it the change-notification buffer: every
    /// write reports its change through `Inner::record`.
    pub(super) inner: Arc<Mutex<Inner>>,
    /// At-rest encryption config. Plaintext mode is the default and makes all
    /// crypto helpers no-ops, so call sites that predate encryption are
    /// unaffected.
    pub(super) encryption_config: EstateEncryptionConfig,
    /// AEAD provider used by the crypto helpers. Defaults to
    /// `AesGcmAeadProvider`; injectable for testing (e.g. a fixed-nonce
    /// wrapper for cross-port fixture verification).
    pub(super) aead_provider: Arc<dyn AeadProvider>,
    /// Shared with `SqliteStorage` and `SqliteDatasetStoreShim`:
    /// owns the transaction bracket across every entry point on this
    /// connection so an unrelated thread's independent begin/commit pair
    /// can never be silently absorbed into another thread's still-open
    /// bracket, and so the row writes in its `RowStore` impl take a `WriteTurn` (a write
    /// from another thread waits for an open bracket instead of joining
    /// it). See `TxCoordinator`.
    pub(super) tx_coord: Arc<TxCoordinator>,
}
