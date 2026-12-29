use super::*;

impl SqliteStorage {
    pub fn read_snapshot(
        &self,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.tx_coord.acquire();
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if inner.tx_depth > 0 || inner.read_snapshot_owner.is_some() {
            return Err(StorageError::TransactionConflict {
                detail: "read_snapshot: a transaction or read snapshot is already open on this thread".to_owned(),
            });
        }
        if let Err(error) = begin_snapshot(&inner.conn) {
            drop(inner);
            self.tx_coord.release_if_closed(0);
            return Err(error);
        }
        inner.read_snapshot_owner = Some(std::thread::current().id());
        drop(inner);
        let mut unwind = SnapshotUnwind { inner: &self.inner, coord: &self.tx_coord, armed: true };
        let outcome = block(self);
        unwind.armed = false;
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let result = match outcome {
            Ok(()) => inner.conn.execute_batch("COMMIT").map_err(|e| map_sql_err(e, "read_snapshot commit")),
            Err(error) => {
                let _ = inner.conn.execute_batch("ROLLBACK");
                Err(error)
            }
        };
        inner.read_snapshot_owner = None;
        drop(inner);
        self.tx_coord.release_if_closed(0);
        result
    }
}

fn begin_snapshot(conn: &Connection) -> StorageResult<()> {
    conn.execute_batch("BEGIN DEFERRED").map_err(|e| map_sql_err(e, "read_snapshot begin"))?;
    if let Err(e) = conn.query_row("PRAGMA schema_version", [], |r| r.get::<_, i64>(0)) {
        let _ = conn.execute_batch("ROLLBACK");
        return Err(map_sql_err(e, "read_snapshot begin"));
    }
    Ok(())
}

struct SnapshotUnwind<'a> {
    inner: &'a Mutex<Inner>,
    coord: &'a TxCoordinator,
    armed: bool,
}

impl Drop for SnapshotUnwind<'_> {
    fn drop(&mut self) {
        if self.armed {
            let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = inner.conn.execute_batch("ROLLBACK");
            inner.read_snapshot_owner = None;
            drop(inner);
            self.inner.clear_poison();
            self.coord.release_if_closed(0);
        }
    }
}
