// constructors.rs: `BasisStore::new` and `BasisStore::with_chunk_limit`.

use super::{BasisStore, CHUNK_SIZE_LIMIT};
use std::sync::Arc;

impl BasisStore {
    /// Create a `BasisStore` backed by `storage`.
    ///
    /// Uses `CHUNK_SIZE_LIMIT` (256 MB) as the per-part ceiling. For tests,
    /// use [`with_chunk_limit`] to exercise the multi-part path cheaply.
    pub fn new(storage: Arc<dyn persistence_kit::Storage>) -> Self {
        BasisStore {
            storage,
            chunk_byte_limit: CHUNK_SIZE_LIMIT,
        }
    }

    /// Create a `BasisStore` with a custom per-part byte ceiling.
    ///
    /// Pass a small value (e.g. 64 bytes) in tests to exercise the multi-part
    /// path without allocating a real 256 MB blob.
    pub fn with_chunk_limit(storage: Arc<dyn persistence_kit::Storage>, chunk_byte_limit: usize) -> Self {
        assert!(chunk_byte_limit > 0, "chunk_byte_limit must be positive");
        BasisStore { storage, chunk_byte_limit }
    }
}
