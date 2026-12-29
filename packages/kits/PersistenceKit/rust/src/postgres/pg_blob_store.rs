//! `PgBlobStore`: the BlobStore on per-operation pool checkouts.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// BlobStore. Per-operation pool checkout.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PgBlobStore {
    pub(super) pool: Arc<Pool>,
    pub(super) observers: Arc<ObserverRegistry>,
}

impl BlobStore for PgBlobStore {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        let mut conn = self.pool.checkout()?;
        conn.get_mut()
            .execute(
                r#"INSERT INTO "_storagekit_blobs" ("key", "bytes") VALUES ($1, $2)
                   ON CONFLICT ("key") DO UPDATE SET "bytes" = excluded.bytes"#,
                &[&key.to_string(), &bytes.to_vec()],
            )
            .map_err(|e| map_pg_err(e, "_storagekit_blobs"))?;
        self.observers.blobs.emit(BlobChange {
            key: key.to_string(),
            event: BlobEvent::Put,
            bytes: Some(bytes.to_vec()),
        });
        Ok(())
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        let mut conn = self.pool.checkout()?;
        let rows = conn
            .get_mut()
            .query(
                r#"SELECT "bytes" FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| map_pg_err(e, "_storagekit_blobs"))?;
        rows.first().map(|r| read_cell::<Vec<u8>>(r, 0, "_storagekit_blobs", "bytes")).transpose()
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        let mut conn = self.pool.checkout()?;
        conn.get_mut()
            .execute(
                r#"DELETE FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| map_pg_err(e, "_storagekit_blobs"))?;
        self.observers.blobs.emit(BlobChange {
            key: key.to_string(),
            event: BlobEvent::Delete,
            bytes: None,
        });
        Ok(())
    }
    fn exists(&self, key: &str) -> StorageResult<bool> {
        Ok(self.size(key)?.is_some())
    }
    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        let mut conn = self.pool.checkout()?;
        let rows = conn
            .get_mut()
            .query(
                r#"SELECT LENGTH("bytes") FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| map_pg_err(e, "_storagekit_blobs"))?;
        // LENGTH is a non-negative INTEGER, so the widening to usize is exact.
        rows.first()
            .map(|r| read_cell::<i32>(r, 0, "_storagekit_blobs", "bytes").map(|n| n as usize))
            .transpose()
    }
    fn list_keys(&self) -> StorageResult<Vec<String>> {
        // Enumerate all blob keys stored in the Postgres pool backend.
        // Required by the full-snapshot replication primitive (blob-replication worker).
        let mut conn = self.pool.checkout()?;
        let rows = conn
            .get_mut()
            .query(r#"SELECT "key" FROM "_storagekit_blobs""#, &[])
            .map_err(|e| map_pg_err(e, "_storagekit_blobs"))?;
        rows.iter().map(|r| read_cell::<String>(r, 0, "_storagekit_blobs", "key")).collect()
    }
}
