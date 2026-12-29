//! `impl Storage for PostgresStorage`.
//! Over 150 lines: one trait impl block, which Rust keeps whole.

use super::*;

impl Storage for PostgresStorage {
    /// PostgreSQL page reclamation is server-managed (autovacuum); the
    /// client cannot meaningfully estimate reclaimable bytes without
    /// superuser-level pgstattuple access, so the estimate is 0 (explicit
    /// per-backend contract).
    fn estimated_reclaimable_bytes(
        &self,
    ) -> Result<i64, crate::maintenance::MaintenanceError> {
        Ok(0)
    }

    /// Explicit no-op: dead-tuple reclamation and WAL recycling are the
    /// server's responsibility (autovacuum / checkpointer). Client-driven
    /// VACUUM FULL takes an ACCESS EXCLUSIVE lock and is an operator
    /// decision, not a substrate maintenance primitive.
    fn perform_maintenance(
        &self,
        _progress: Option<&(dyn Fn(crate::maintenance::MaintenanceProgress) + Send + Sync)>,
        _should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<crate::maintenance::MaintenanceReport, crate::maintenance::MaintenanceError>
    {
        Ok(crate::maintenance::MaintenanceReport::no_op(
            "postgresql",
            "physical reclamation is server-managed (autovacuum); no client-side maintenance is performed",
        ))
    }

    fn configuration(&self) -> &EstateConfiguration {
        &self.config
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        match &self.cache {
            Some(cache) => cache.clone(),
            None => self.base_row_store(),
        }
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Arc::new(RedactingBlobStore {
            inner: Arc::new(PgBlobStore { pool: self.pool.clone(), observers: self.observers.clone() }),
            forms: self.pool.secret_forms.clone(),
        })
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RedactingAuditLog {
            inner: Arc::new(PgAuditLog { pool: self.pool.clone() }),
            forms: self.pool.secret_forms.clone(),
        })
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        Arc::new(PgObserver {
            observers: self.observers.clone(),
        })
    }

    fn capture_inventory_snapshot(
        &self,
        limits: InventorySnapshotLimits,
    ) -> InventorySnapshotResult<InventorySnapshot> {
        self.pool
            .checkout()
            .map_err(InventorySnapshotError::from)
            .and_then(|mut connection| {
                let schema = self.schema.lock().unwrap().schema.clone();
                connection
                    .get_mut()
                    .batch_execute("BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
                    .map_err(|error| InventorySnapshotError::from(map_pg_err(error, "inventory snapshot begin")))?;
                match capture_postgres_inventory_snapshot(connection.get_mut(), schema.as_ref(), &self.config.encryption_config, limits) {
                    Ok(snapshot) => {
                        connection
                            .get_mut()
                            .batch_execute("COMMIT")
                            .map_err(|error| InventorySnapshotError::from(map_pg_err(error, "inventory snapshot commit")))?;
                        Ok(snapshot)
                    }
                    Err(error) => {
                        let _ = connection.get_mut().batch_execute("ROLLBACK");
                        Err(error)
                    }
                }
            })
            .map_err(|error| inventory_snapshot_error_redacted(error, &self.pool.secret_forms))
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        schema
            .validate_table_names()
            .and_then(|()| apply_schema(&mut self.checkout()?, &self.schema, schema))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }
    fn close(&self) -> StorageResult<()> {
        if let Some(runner) = &self.invalidator { runner.stop(); }
        self.pool.close();
        Ok(())
    }
    /// The global `schema_version` key: the maximum across kits (SPEC I-7).
    /// 0 for a fresh estate; a non-integer value is `CorruptStoredValue`
    /// (`read_meta_version`).
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.checkout()
            .and_then(|mut conn| read_meta_version(conn.get_mut(), "schema_version"))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }
    /// The per-kit key `schema_version:<kit_id>`, read through
    /// `schema_ledger_version_for`: an absent `_storagekit_meta` is 0,
    /// `Version(n)` is n, and every error (a closed pool's
    /// `BackendUnavailable`, `CorruptStoredValue`, a failed statement)
    /// propagates.
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        match self.schema_ledger_version_for(kit_id)? {
            SchemaLedgerVersion::Absent => Ok(0),
            SchemaLedgerVersion::Version(v) => Ok(v),
        }
    }

    /// The ledger's state for `kit_id` (SPEC I-7): `read_meta_ledger` for
    /// the key `schema_version:<kit_id>`, probe and read on one checked-out
    /// connection. Absent exactly when no base or partitioned table
    /// `_storagekit_meta` resolves on the pool's search path; a present ledger
    /// with no row for the kit is `Version(0)`; a non-integer value is
    /// `CorruptStoredValue`. A closed pool is `BackendUnavailable` from the
    /// checkout. Writes nothing and creates no `_storagekit_meta`.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.checkout()
            .and_then(|mut conn| read_meta_ledger(conn.get_mut(), &format!("schema_version:{kit_id}")))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    /// Whether the estate schema holds a base table named `name` (SPEC I-7).
    /// The lookup is `pg_class` at `to_regclass(quote_ident($1))`, the name
    /// bound as a parameter. It resolves through the pool's pinned
    /// `search_path` and quotes the name, exactly as a read resolves it, so it
    /// is case-sensitive: `T` does not find `t`. Present iff a row exists with
    /// `relkind` `r` (table) or `p` (partitioned table); a view, an index or a
    /// sequence of that name answers `false`. The reserved `_storagekit_`
    /// prefix is refused exactly. It reads no registry and writes nothing. A
    /// closed pool is `BackendUnavailable` and a failed statement is its
    /// mapped error; neither is reported as `false`.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        crate::storage::validate_table_exists_name(name, false)
            .and_then(|()| base_table_exists(self.checkout()?.get_mut(), name))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    /// Whether the estate schema holds the base table `_storagekit_audit`.
    /// Every open on a durable runner creates that table before the ladder
    /// (PERSISTENCEKIT_SPEC "Before the ladder"); this port does so in
    /// `apply_schema`. The lookup is the `pg_class` probe `table_exists` runs
    /// (`relkind` `r` or `p`, resolved through the pool's pinned
    /// `search_path`), on one checked-out connection, so a view of that name
    /// answers `false`. The name is fixed, so there is no identifier or
    /// prefix check. Writes nothing and runs no migration. A closed pool is
    /// `BackendUnavailable` and a failed statement is its mapped error;
    /// neither is reported as `false`.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.checkout()
            .and_then(|mut conn| base_table_exists(conn.get_mut(), "_storagekit_audit"))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        self.checkout()
            .and_then(|mut conn| has_no_tables(conn.get_mut()))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn schema_ladder_base(&self) -> Option<crate::storage::SchemaLadderBase<'_>> {
        Some(crate::storage::SchemaLadderBase {
            backend: crate::storage::schema_ladder_backend::SchemaLadderBackend::Postgres(self),
        })
    }

    fn database_has_user_tables(&self) -> StorageResult<bool> {
        self.checkout()
            .and_then(|mut conn| database_has_user_tables(conn.get_mut()))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        open_existing_schema(self, schema, true).map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        open_existing_schema(self, schema, false).map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        rename_postgres_schema_kit(self, old_kit_id, new_kit_id).map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        schema
            .validate_table_names()
            .and_then(|()| apply_schema(&mut self.checkout()?, &self.schema, schema))
            .map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        // Check out ONE connection for the entire transaction bracket. BEGIN,
        // all DML inside the block, and COMMIT/ROLLBACK all execute on this
        // single connection. Sub-stores in the block receive a
        // PgTransactionContext that wraps this same connection (via
        // Arc<Mutex<PooledClient>>), so every statement participates in the
        // same PostgreSQL transaction.
        //
        // One connection is acquired up front and wrapped in a
        // PgTransactionContext; every sub-store call inside the block routes
        // through that context's shared connection. The single-connection
        // contract is what makes the transaction real.
        let begin = match isolation {
            IsolationLevel::ReadCommitted => "BEGIN ISOLATION LEVEL READ COMMITTED",
            IsolationLevel::RepeatableRead => "BEGIN ISOLATION LEVEL REPEATABLE READ",
            IsolationLevel::Serializable => "BEGIN ISOLATION LEVEL SERIALIZABLE",
        };
        let mut bracket_conn = self.checkout()?;
        let state = Arc::new(TxState::default());
        if let Err(e) = bracket_conn.get_mut().batch_execute(begin) {
            state.changes.lock().unwrap().discard();
            if bracket_conn.get_mut().batch_execute("ROLLBACK").is_err() {
                bracket_conn.discard();
            }
            return Err(map_pg_err(e, "transaction").redacted(&self.pool.secret_forms));
        }

        let shared = Arc::new(Mutex::new(bracket_conn));
        let ctx = PgTransactionContext {
            conn: TxConn {
                client: shared.clone(),
                state: state.clone(),
            },
            schema: self.schema.clone(),
            observers: self.observers.clone(),
            encryption_config: self.config.encryption_config.clone(),
            skip_summary_sink: self.skip_summary_sink.clone(),
            forms: self.pool.secret_forms.clone(),
        };

        // A panic inside the block would otherwise drop `shared` and check the
        // connection back in with its transaction still open, so the next
        // borrower's statements would run inside it. The guard discards the
        // bracket connection on unwind instead; it is disarmed once the
        // outcome is known, so a transaction run from a Drop during another
        // panic keeps its connection.
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        let mut unwind = DiscardBracketOnUnwind { conn: shared.clone(), state: state.clone(), armed: true };

        let outcome = match run_block_then_gate(&ctx, block) {
            Ok(()) => {
                let mut conn = shared.lock().unwrap();
                if let Err(e) = conn.get_mut().batch_execute("COMMIT") {
                    state.changes.lock().unwrap().discard();
                    // A failed COMMIT ends the transaction on the server.
                    // ROLLBACK confirms the connection is usable (outside a
                    // transaction it only warns); if it fails too, the
                    // connection is in an unknown state and is discarded
                    // rather than recycled.
                    if conn.get_mut().batch_execute("ROLLBACK").is_err() {
                        conn.discard_in_place();
                    }
                    Err(map_pg_err(e, "transaction"))
                } else {
                    let changes = state.changes.lock().unwrap().drain();
                    for change in changes {
                        match change {
                            PgPendingChange::Row(change) => ctx.observers.emit(&change),
                            PgPendingChange::Blob(change) => ctx.observers.blobs.emit(change),
                        }
                    }
                    Ok(())
                }
            }
            Err(block_err) => {
                state.changes.lock().unwrap_or_else(|p| p.into_inner()).discard();
                // Best-effort ROLLBACK on the bracket connection. If ROLLBACK
                // fails the connection is in an unknown state; discard it
                // in place (free the pool slot, never return it to the pool)
                // while sub-stores may still hold Arc clones of it.
                let mut conn = shared.lock().unwrap_or_else(|p| p.into_inner());
                if conn.get_mut().batch_execute("ROLLBACK").is_err() {
                    conn.discard_in_place();
                }
                // Surface the block's error regardless of rollback success.
                Err(block_err)
            }
        };
        unwind.armed = false;
        outcome.map_err(|e| e.redacted(&self.pool.secret_forms))
    }

    fn dataset_store(&self) -> StorageResult<Arc<dyn crate::dataset_store::DatasetStore>> {
        Ok(Arc::new(RedactingDatasetStore {
            inner: Arc::new(PgDatasetStore {
                pool: self.pool.clone(),
                schemas: self.dataset_schemas.clone(),
                observers: self.observers.clone(),
                cache: self.cache.clone(),
            }),
            forms: self.pool.secret_forms.clone(),
        }))
    }
}
