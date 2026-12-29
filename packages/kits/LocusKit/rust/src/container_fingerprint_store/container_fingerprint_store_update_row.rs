use super::*;

impl ContainerFingerprintStore {
    /// Read one container row, change it, and write it back as ONE
    /// transaction (LOCUSKIT_SPEC B-7b), so a concurrent writer's OR or AND
    /// is never read before it lands and then overwritten. `change` maps the
    /// current row (`None` when the container has none) to the row to write,
    /// or `None` to write nothing.
    ///
    /// The transaction first updates the row's own `updatedAt`. On
    /// PostgreSQL that takes the row lock, so a second writer waits there
    /// until the first commits and, at READ COMMITTED, then reads the
    /// committed row; SQLite's transaction is `BEGIN IMMEDIATE` and already
    /// holds the write lock. When no row exists the new one is INSERTed, not
    /// upserted: two first writers on PostgreSQL both find no row, and the
    /// second's insert waits for the first's and fails with `DuplicateKey`
    /// instead of overwriting it. That transaction rolls back and the update
    /// runs again, finding the row. Only that race retries, at most
    /// `ATTEMPTS` times; the row is never deleted by these updates, so one
    /// retry finds it.
    ///
    /// Every read and write goes through the transaction's own row store:
    /// the storage's pooled one is another connection on PostgreSQL, outside
    /// the transaction (PERSISTENCEKIT_SPEC B-2a).
    ///
    /// Preconditions (B-7b): never called inside an open storage transaction
    /// (every caller runs after its own commit; on PostgreSQL a second
    /// connection would wait on a row the outer transaction holds), and one
    /// fingerprint row per transaction (the room row and the wing roll-up are
    /// two calls), so two writers never each hold a row the other waits for.
    pub(super) fn update_row(
        &self,
        wing: &str,
        room: &str,
        now: i64,
        change: impl Fn(Option<ContainerFingerprint>) -> Option<ContainerFingerprint>,
    ) -> Result<(), LocusKitError> {
        const ATTEMPTS: usize = 3;
        let predicate = row_predicate(wing, room);
        let mut attempt = 1;
        loop {
            let mut insert_raced = false;
            let result = with_transaction(
                &*self.storage,
                IsolationLevel::ReadCommitted,
                |txn| {
                    let rows = txn.row_store();
                    let mut touch = BTreeMap::new();
                    touch.insert("updatedAt".to_string(), TypedValue::Timestamp(now));
                    let locked = rows.update(TABLE, touch, &predicate).map_err(LocusKitError::Storage)?;
                    let current = if locked == 0 {
                        None
                    } else {
                        rows.query(TABLE, Some(&predicate), &[], Some(1), None)
                            .map_err(LocusKitError::Storage)?
                            .first()
                            .map(fingerprint_from_row)
                    };
                    let Some(next) = change(current) else { return Ok(()) };
                    let values = row_values(wing, room, next, now);
                    if locked == 0 {
                        rows.insert(TABLE, values).map(|_| ()).map_err(|e| {
                            insert_raced = matches!(e, StorageError::DuplicateKey { .. });
                            LocusKitError::Storage(e)
                        })
                    } else {
                        rows.update(TABLE, values, &predicate).map(|_| ()).map_err(LocusKitError::Storage)
                    }
                },
                LocusKitError::Storage,
            );
            match result {
                Err(_) if insert_raced && attempt < ATTEMPTS => attempt += 1,
                other => return other,
            }
        }
    }
}
