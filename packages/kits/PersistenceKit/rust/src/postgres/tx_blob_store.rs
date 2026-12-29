//! `TxBlobStore`: the transaction-scoped BlobStore.

use super::*;

// ── Transaction-scoped BlobStore ─────────────────────────────────────

pub(super) struct TxBlobStore {
    pub(super) conn: TxConn,
}

impl BlobStore for TxBlobStore {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        let mut guard = self.conn.lock()?;
        guard
            .get_mut()
            .execute(
                r#"INSERT INTO "_storagekit_blobs" ("key", "bytes") VALUES ($1, $2)
               ON CONFLICT ("key") DO UPDATE SET "bytes" = excluded.bytes"#,
                &[&key.to_string(), &bytes.to_vec()],
            )
            .map_err(|e| self.conn.statement_failed(e, "_storagekit_blobs"))?;
        self.conn.state.changes.lock().unwrap().record_blob(BlobChange {
            key: key.to_string(),
            event: BlobEvent::Put,
            bytes: Some(bytes.to_vec()),
        });
        Ok(())
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        let mut guard = self.conn.lock()?;
        let rows = guard
            .get_mut()
            .query(
                r#"SELECT "bytes" FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| self.conn.statement_failed(e, "_storagekit_blobs"))?;
        rows.first().map(|r| read_cell::<Vec<u8>>(r, 0, "_storagekit_blobs", "bytes")).transpose()
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        let mut guard = self.conn.lock()?;
        guard
            .get_mut()
            .execute(
                r#"DELETE FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| self.conn.statement_failed(e, "_storagekit_blobs"))?;
        self.conn.state.changes.lock().unwrap().record_blob(BlobChange {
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
        let mut guard = self.conn.lock()?;
        let rows = guard
            .get_mut()
            .query(
                r#"SELECT LENGTH("bytes") FROM "_storagekit_blobs" WHERE "key" = $1"#,
                &[&key.to_string()],
            )
            .map_err(|e| self.conn.statement_failed(e, "_storagekit_blobs"))?;
        // LENGTH is a non-negative INTEGER, so the widening to usize is exact.
        rows.first()
            .map(|r| read_cell::<i32>(r, 0, "_storagekit_blobs", "bytes").map(|n| n as usize))
            .transpose()
    }
    fn list_keys(&self) -> StorageResult<Vec<String>> {
        // Enumerate all blob keys stored in the Postgres transaction backend.
        // Required by the full-snapshot replication primitive (blob-replication worker).
        let mut guard = self.conn.lock()?;
        let rows = guard
            .get_mut()
            .query(r#"SELECT "key" FROM "_storagekit_blobs""#, &[])
            .map_err(|e| self.conn.statement_failed(e, "_storagekit_blobs"))?;
        rows.iter().map(|r| read_cell::<String>(r, 0, "_storagekit_blobs", "key")).collect()
    }
}
