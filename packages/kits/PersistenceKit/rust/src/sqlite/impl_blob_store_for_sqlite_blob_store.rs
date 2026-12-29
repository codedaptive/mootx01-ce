//! `BlobStore for SqliteBlobStore`.

use super::*;

impl BlobStore for SqliteBlobStore {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            guard
                .conn
                .execute(
                    r#"INSERT INTO "_storagekit_blobs" ("key", "bytes") VALUES (?, ?)
                       ON CONFLICT("key") DO UPDATE SET "bytes" = excluded.bytes"#,
                    params_from_iter(vec![
                        SqlValue::Text(key.to_string()),
                        SqlValue::Blob(bytes.to_vec()),
                    ]),
                )
                .map_err(|e| map_sql_err(e, "_storagekit_blobs"))?;
            guard.record(PendingNotification::Blob(BlobChange {
                key: key.to_string(),
                event: BlobEvent::Put,
                bytes: Some(bytes.to_vec()),
            }));
            Ok(())
        })
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        let guard = self.inner.lock().unwrap();
        guard
            .conn
            .query_row(
                r#"SELECT "bytes" FROM "_storagekit_blobs" WHERE "key" = ?"#,
                params_from_iter(vec![SqlValue::Text(key.to_string())]),
                |r| r.get::<_, Vec<u8>>(0),
            )
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(map_sql_err(other, "_storagekit_blobs")),
            })
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            guard
                .conn
                .execute(
                    r#"DELETE FROM "_storagekit_blobs" WHERE "key" = ?"#,
                    params_from_iter(vec![SqlValue::Text(key.to_string())]),
                )
                .map_err(|e| map_sql_err(e, "_storagekit_blobs"))?;
            guard.record(PendingNotification::Blob(BlobChange {
                key: key.to_string(),
                event: BlobEvent::Delete,
                bytes: None,
            }));
            Ok(())
        })
    }
    fn exists(&self, key: &str) -> StorageResult<bool> {
        Ok(self.size(key)?.is_some())
    }
    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        let guard = self.inner.lock().unwrap();
        guard
            .conn
            .query_row(
                r#"SELECT LENGTH("bytes") FROM "_storagekit_blobs" WHERE "key" = ?"#,
                params_from_iter(vec![SqlValue::Text(key.to_string())]),
                |r| r.get::<_, i64>(0),
            )
            .map(|n| Some(n as usize))
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                other => Err(map_sql_err(other, "_storagekit_blobs")),
            })
    }
    fn list_keys(&self) -> StorageResult<Vec<String>> {
        // Enumerate all blob keys stored in the SQLite backend.
        // Required by the full-snapshot replication primitive; added to
        // fulfil BlobStore trait contract (blob-replication worker).
        let guard = self.inner.lock().unwrap();
        let mut stmt = guard
            .conn
            .prepare(r#"SELECT "key" FROM "_storagekit_blobs""#)
            .map_err(|e| map_sql_err(e, "_storagekit_blobs"))?;
        let keys: Result<Vec<String>, _> = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| map_sql_err(e, "_storagekit_blobs"))?
            .collect::<Result<_, _>>()
            .map_err(|e| map_sql_err(e, "_storagekit_blobs"));
        keys
    }
}
