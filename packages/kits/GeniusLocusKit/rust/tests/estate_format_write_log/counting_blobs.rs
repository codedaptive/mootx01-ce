use std::sync::Arc;

use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::StorageResult;

use super::write_log::WriteLog;

/// A forwarding `BlobStore` that records its puts and deletes in the shared
/// log; reads are forwarded and not recorded.
pub(super) struct CountingBlobs {
    pub(super) inner: Arc<dyn BlobStore>,
    pub(super) log: WriteLog,
}

impl BlobStore for CountingBlobs {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        self.log.record(format!("blob.put:{key}"));
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        self.inner.get(key)
    }

    fn delete(&self, key: &str) -> StorageResult<()> {
        self.log.record(format!("blob.delete:{key}"));
        self.inner.delete(key)
    }

    fn exists(&self, key: &str) -> StorageResult<bool> {
        self.inner.exists(key)
    }

    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        self.inner.size(key)
    }

    fn list_keys(&self) -> StorageResult<Vec<String>> {
        self.inner.list_keys()
    }
}
