//! `impl Storage for InMemoryStorage`, kept whole: one trait impl, which Rust requires in one block.

use super::InMemoryStorage;
use crate::audit_log::AuditLog;
use crate::blob_store::BlobStore;
use crate::error::{StorageError, StorageResult};
use crate::inmemory::apply_schema::apply_schema;
use crate::inmemory::in_memory_audit_log::InMemoryAuditLog;
use crate::inmemory::in_memory_blob_store::InMemoryBlobStore;
use crate::inmemory::in_memory_observer::InMemoryObserver;
use crate::inmemory::state::State;
use crate::inventory_snapshot::{
    InventorySnapshot, InventorySnapshotBuilder, InventorySnapshotLimits, InventorySnapshotResult,
    INVENTORY_SNAPSHOT_DRAWERS_TABLE, INVENTORY_SNAPSHOT_NODES_TABLE,
};
use crate::observer::StorageObserver;
use crate::row_store::RowStore;
use crate::schema::{validate_kit_id, SchemaDeclaration};
use crate::storage_layout::require_declared_kit_version;
use crate::storage::{
    EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage,
    StorageTransaction,
};
use crate::tx_coordinator::TxCoordinator;
use std::sync::{Arc, Mutex};

impl Storage for InMemoryStorage {
    /// The in-memory backend has no page model and no on-disk footprint:
    /// nothing is ever reclaimable (explicit per-backend contract).
    fn estimated_reclaimable_bytes(
        &self,
    ) -> Result<i64, crate::maintenance::MaintenanceError> {
        Ok(0)
    }

    /// Explicit no-op (per the maintenance backend table). The report says
    /// `performed: false` so callers can distinguish "ran and freed
    /// nothing" from "nothing to run".
    fn perform_maintenance(
        &self,
        _progress: Option<&(dyn Fn(crate::maintenance::MaintenanceProgress) + Send + Sync)>,
        _should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<crate::maintenance::MaintenanceReport, crate::maintenance::MaintenanceError>
    {
        Ok(crate::maintenance::MaintenanceReport::no_op(
            "inmemory",
            "in-memory backend holds no pages; nothing to reclaim",
        ))
    }

    fn configuration(&self) -> &EstateConfiguration {
        &self.configuration
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        match &self.cache {
            Some(cache) => cache.clone(),
            None => self.base_row_store(),
        }
    }

    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Arc::new(InMemoryBlobStore {
            state: self.state.clone(),
            blob_hub: self.blob_hub.clone(),
            tx_coord: self.tx_coord.clone(),
        })
    }

    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(InMemoryAuditLog {
            state: self.state.clone(),
            tx_coord: self.tx_coord.clone(),
        })
    }

    fn observer(&self) -> Arc<dyn StorageObserver> {
        Arc::new(InMemoryObserver {
            hub: self.hub.clone(),
            blob_hub: self.blob_hub.clone(),
        })
    }

    fn capture_inventory_snapshot(
        &self,
        limits: InventorySnapshotLimits,
    ) -> InventorySnapshotResult<InventorySnapshot> {
        // One lock covers both count checks and copies. Do not route through
        // RowStore::query: that API builds an unbounded Vec before this
        // primitive can apply its limits.
        let state = self.state.lock().unwrap();
        let drawers = state
            .tables
            .get(INVENTORY_SNAPSHOT_DRAWERS_TABLE)
            .ok_or_else(|| StorageError::InvalidQuery {
                detail: "inventory snapshot: drawers table not found".to_owned(),
            })?;
        let nodes = state
            .tables
            .get(INVENTORY_SNAPSHOT_NODES_TABLE)
            .ok_or_else(|| StorageError::InvalidQuery {
                detail: "inventory snapshot: nodes table not found".to_owned(),
            })?;
        let mut snapshot = InventorySnapshotBuilder::new(limits, drawers.rows.len(), nodes.rows.len())?;
        for row in drawers.rows.values() {
            // Account while still borrowing the stored row, before cloning any
            // body into the retained snapshot.
            snapshot.copy_drawer_values(row)?;
        }
        for row in nodes.rows.values() {
            snapshot.copy_node_values(row)?;
        }
        Ok(snapshot.finish())
    }

    /// Dataset store override: returns the storage's single shared
    /// `InMemoryDatasetStore` instance — every call sees the same dataset
    /// state.
    /// Note: InMemory dataset state is separate from `InMemoryStorage.state`
    /// (it does not participate in `transaction()` rollbacks). This is
    /// acceptable for a test double — individual operation correctness is
    /// what the dataset conformance tests verify.
    fn dataset_store(&self) -> StorageResult<Arc<dyn crate::dataset_store::DatasetStore>> {
        Ok(self.dataset_store.clone())
    }

    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        schema.validate_table_names()?;
        let _turn = self.tx_coord.write_turn();
        apply_schema(&mut self.state.lock().unwrap(), schema)
    }

    fn close(&self) -> StorageResult<()> {
        if let Some(runner) = &self.invalidator { runner.stop(); }
        Ok(())
    }

    fn current_schema_version(&self) -> StorageResult<i32> {
        Ok(self.state.lock().unwrap().schema_version)
    }

    /// The kit's ledger version, read through `schema_ledger_version_for`:
    /// an absent ledger is 0 and `Version(n)` is n. InMemory never fails.
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        match self.schema_ledger_version_for(kit_id)? {
            SchemaLedgerVersion::Absent => Ok(0),
            SchemaLedgerVersion::Version(v) => Ok(v),
        }
    }

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        let state = self.state.lock().unwrap();
        Ok(match &state.kit_schema_versions {
            None => SchemaLedgerVersion::Absent,
            Some(ledger) => SchemaLedgerVersion::Version(ledger.get(kit_id).copied().unwrap_or(0)),
        })
    }

    /// Whether the table map holds a table whose key is exactly `name`. There
    /// is no catalog and no case folding: the key is the table's name as
    /// created, so `T` does not find `t`. The reserved `_storagekit_` prefix
    /// is refused exactly, because InMemory holds no kit-internal table.
    /// Reads no registry and writes nothing. Independent of declarations: a
    /// declared table that another kit dropped answers `false`, and `open` at
    /// the declaring kit's current version does not recreate it.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        crate::storage::validate_table_exists_name(name, false)?;
        Ok(self.state.lock().unwrap().tables.contains_key(name))
    }

    /// True once a non-empty audit append has materialized the virtual audit
    /// table; `open` does not create it. Reads the state only: no write turn,
    /// no change.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        Ok(self.state.lock().unwrap().audit_table_exists)
    }

    /// Counts the ledger, ordinary and actual dataset catalogs, and sticky
    /// virtual blob/audit tables. Reading takes no write turn and materializes
    /// nothing; the virtual-table flags share State's transaction snapshots.
    fn has_no_tables(&self) -> StorageResult<bool> {
        let state = self.state.lock().map_err(|_| StorageError::BackendError {
            underlying: "has_no_tables: in-memory state lock poisoned".to_string(),
        })?;
        Ok(self.dataset_store.has_no_tables()?
            && state.kit_schema_versions.is_none()
            && state.tables.is_empty()
            && !state.blob_table_exists
            && !state.audit_table_exists)
    }

    fn schema_ladder_base(&self) -> Option<crate::storage::SchemaLadderBase<'_>> {
        Some(crate::storage::SchemaLadderBase {
            backend: crate::storage::schema_ladder_backend::SchemaLadderBackend::InMemory(self),
        })
    }

    fn database_has_user_tables(&self) -> StorageResult<bool> {
        self.has_no_tables().map(|none| !none)
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        schema.validate_table_names()?;
        let state = self.state.lock().unwrap();
        require_declared_kit_version(schema, state.kit_version(&schema.kit_id))?;
        for table in &schema.tables {
            let complete = state.tables.get(&table.name).is_some_and(|stored| {
                table.columns.iter().all(|column| {
                    stored
                        .declaration
                        .columns
                        .iter()
                        .any(|held| held.name == column.name && held.column_type == column.column_type)
                })
            });
            if !complete {
                return Err(StorageError::ConstraintViolation {
                    detail: format!("frozen schema is incomplete: {}", table.name),
                });
            }
        }
        Ok(())
    }

    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.open_existing(schema)
    }

    /// Move the per-kit version entry for `old_kit_id` to `new_kit_id` (SPEC
    /// I-7a). The global `schema_version` is a maximum across kits and does
    /// not change. Both kit IDs must be non-empty bytes 0x21..=0x7e; refusal
    /// precedes write admission and ledger access, including for equal IDs or
    /// an absent ledger.
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        validate_kit_id(old_kit_id)?;
        validate_kit_id(new_kit_id)?;
        let _turn = self.tx_coord.write_turn();
        let mut state = self.state.lock().unwrap();
        // An absent ledger holds no row for `old_kit_id`: `NoRow`, and the
        // ledger stays absent.
        let Some(ledger) = state.kit_schema_versions.as_mut() else {
            return Ok(SchemaKitRenameOutcome::NoRow);
        };
        let Some(old_version) = ledger.get(old_kit_id).copied() else {
            return Ok(SchemaKitRenameOutcome::NoRow);
        };
        if let Some(new_version) = ledger.get(new_kit_id).copied() {
            return Ok(SchemaKitRenameOutcome::Conflict {
                old_version,
                new_version,
            });
        }
        ledger.remove(old_kit_id);
        ledger.insert(new_kit_id.to_string(), old_version);
        Ok(SchemaKitRenameOutcome::Renamed {
            version: old_version,
        })
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.open(schema)
    }

    fn transaction(
        &self,
        _isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        // Notification isolation: take the snapshot
        // BEFORE marking in_transaction, so restoring it on rollback also
        // restores the notification buffer as it was when this level began.
        // For the outermost level that is `in_transaction = false` and empty
        // pending lists. A nested level (the owner opening a transaction
        // inside its own block) finds `in_transaction` already set: it keeps
        // the outer level's buffered events, commits by leaving them buffered
        // for the outer level to emit or discard, and on rollback restores
        // the outer buffer as it stood when the nested level began.
        //
        // Isolation: rollback restores the
        // whole pre-transaction snapshot, so nothing from another thread may
        // write while the block runs. `tx_coord` makes this thread the owner
        // before the snapshot is taken: another thread's transaction and plain
        // writes wait until the outermost level closes, then run in arrival
        // order. This thread re-enters for a nested transaction and writes
        // freely inside its own block.
        //
        // Both guards run on every exit, a panic in `block` included, in
        // reverse declaration order: the snapshot is restored first, then the
        // level is closed, so no other thread can see a panicked block's
        // partial writes or wait forever for its transaction.
        self.tx_coord.enter();
        struct Exit<'a>(&'a TxCoordinator);
        impl Drop for Exit<'_> {
            fn drop(&mut self) { self.0.exit(); }
        }
        let _exit = Exit(&self.tx_coord);
        let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(self.cache.as_deref());
        struct Restore<'a> {
            state: &'a Mutex<State>,
            rollback_count: &'a Mutex<i64>,
            snapshot: Option<State>,
        }
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                if let Some(snapshot) = self.snapshot.take() {
                    // A panic while the state lock was held poisons it; the
                    // snapshot replaces the whole state, so the poisoned
                    // contents are not read.
                    *self.state.lock().unwrap_or_else(|p| p.into_inner()) = snapshot;
                    // Record the rollback for introspection (error and panic
                    // paths alike). The counter lives outside `state` so it is
                    // not itself rolled back.
                    *self.rollback_count.lock().unwrap_or_else(|p| p.into_inner()) += 1;
                }
            }
        }
        let (snapshot, nested) = {
            let mut state = self.state.lock().unwrap();
            let snapshot = state.clone();
            let nested = state.in_transaction;
            if !nested {
                // Mark transaction open: writes will buffer notifications.
                state.in_transaction = true;
                state.pending_row_events.clear();
                state.pending_blob_events.clear();
            }
            (snapshot, nested)
        };
        let mut restore = Restore { state: &self.state, rollback_count: &self.rollback_count, snapshot: Some(snapshot) };
        match block(self) {
            Ok(()) => {
                restore.snapshot = None;
                if nested {
                    return Ok(());
                }
                // Commit: drain pending events and emit them now that the
                // writes are committed to the live state.
                let (row_events, blob_events) = {
                    let mut state = self.state.lock().unwrap();
                    state.in_transaction = false;
                    (
                        std::mem::take(&mut state.pending_row_events),
                        std::mem::take(&mut state.pending_blob_events),
                    )
                };
                for ev in row_events { self.hub.emit(ev); }
                for ev in blob_events { self.blob_hub.emit(ev); }
                Ok(())
            }
            Err(e) => {
                // Restore the snapshot (and with it this level's starting
                // notification buffer), discarding this level's writes and
                // events, and count the rollback.
                drop(restore);
                Err(e)
            }
        }
    }
}
