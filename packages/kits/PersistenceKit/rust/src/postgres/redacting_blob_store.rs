use super::*;
use crate::BlobKey;

pub(super) struct RedactingBlobStore {
    pub(super) inner: Arc<dyn BlobStore>,
    pub(super) forms: Arc<PostgresSecretForms>,
}

impl BlobStore for RedactingBlobStore {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        self.inner.put(key, bytes).map_err(|e| e.redacted(&self.forms))
    }

    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        self.inner.get(key).map_err(|e| e.redacted(&self.forms))
    }

    fn delete(&self, key: &str) -> StorageResult<()> {
        self.inner.delete(key).map_err(|e| e.redacted(&self.forms))
    }

    fn exists(&self, key: &str) -> StorageResult<bool> {
        self.inner.exists(key).map_err(|e| e.redacted(&self.forms))
    }

    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        self.inner.size(key).map_err(|e| e.redacted(&self.forms))
    }

    fn list_keys(&self) -> StorageResult<Vec<BlobKey>> {
        self.inner.list_keys().map_err(|e| e.redacted(&self.forms))
    }
}
