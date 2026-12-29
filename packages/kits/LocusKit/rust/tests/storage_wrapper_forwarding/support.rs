//! Shared fixtures for the wrapper forwarding tests: the `Recording` double,
//! the schema, and the two wrappers over a base.

use std::sync::{Arc, Mutex};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::*;
use uuid::Uuid;

pub(super) const COPY_ITEMS: &str = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id";

/// `Recording`'s checkpoint answer; every field differs from `WalCheckpointResult::NO_WAL`.
pub(super) const CHECKPOINT_ANSWER: WalCheckpointResult = WalCheckpointResult { busy: true, log: 7, checkpointed: 5 };

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("storage-wrapper-forwarding", 1, vec![TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
        vec!["id".to_string()],
    )])
}

/// The two wrappers under test, each over `base`.
pub(super) fn wrappers(base: &Arc<dyn Storage>) -> Vec<(&'static str, Arc<dyn Storage>)> {
    vec![
        ("InboundSyncStorage", Arc::new(InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock()))),
        ("SensitivityFilteredStorage", Arc::new(SensitivityFilteredStorage::new(base.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock()))),
    ]
}

pub(super) struct Recording { inner: Arc<dyn Storage>, calls: Mutex<Vec<String>>, pending: bool, tables: Option<StorageResult<bool>>, pub(super) audit: Option<StorageResult<bool>>, pub(super) upgrade_attach: Option<StorageResult<()>>, pub(super) user_tables: Option<StorageResult<bool>> }

impl Recording {
    pub(super) fn calls(&self) -> Vec<String> { self.calls.lock().unwrap().clone() }
    fn note(&self, call: String) { self.calls.lock().unwrap().push(call); }
}

impl Storage for Recording {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.note(format!("merge_shard {shard_path}"));
        self.inner.merge_shard(shard_path, copy_sql)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.note(format!("table_exists {name}"));
        self.inner.table_exists(name)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note("open_existing".into());
        self.inner.open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note(format!("open_existing_for_upgrade {}", schema.kit_id));
        match &self.upgrade_attach {
            Some(scripted) => scripted.clone(),
            None => self.inner.open_existing_for_upgrade(schema),
        }
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note("with_bulk_writes".into());
        self.inner.with_bulk_writes(block)
    }
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_bulk_writes_options relaxes_durability={}", options.relaxes_durability));
        self.inner.with_bulk_writes_options(options, block)
    }
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_deferred_checkpoints {wal_pages}"));
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_indices_dropped {}", names.join(",")));
        self.inner.with_indices_dropped(names, block)
    }
    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.note("audit_table_exists".into());
        match &self.audit {
            Some(scripted) => scripted.clone(),
            None => self.inner.audit_table_exists(),
        }
    }
    fn database_has_user_tables(&self) -> StorageResult<bool> {
        self.note("database_has_user_tables".into());
        match &self.user_tables {
            Some(scripted) => scripted.clone(),
            None => self.inner.database_has_user_tables(),
        }
    }
    fn encryption_pending(&self) -> bool { self.pending }
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.note("has_no_tables".into());
        match &self.tables {
            Some(scripted) => scripted.clone(),
            None => self.inner.has_no_tables(),
        }
    }
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.note(format!("checkpoint_wal {mode:?}"));
        Ok(CHECKPOINT_ANSWER)
    }
}

pub(super) fn recording(pending: bool, tables: Option<StorageResult<bool>>) -> Arc<Recording> {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    inner.open(&schema()).unwrap();
    Arc::new(Recording { inner, calls: Mutex::new(Vec::new()), pending, tables, audit: None, upgrade_attach: None, user_tables: None })
}

pub(super) struct NoopMutationObserver;

impl locus_kit::source_mutation::SourceMutationObserver for NoopMutationObserver {
    fn session(&self) -> Arc<dyn locus_kit::source_mutation::SourceMutationSession> { Arc::new(NoopMutationObserver) }
}

impl locus_kit::source_mutation::SourceMutationSession for NoopMutationObserver {
    fn observe(&self, _: Option<&StorageRow>, _: Option<&StorageRow>, _: &Arc<dyn RowStore>, _: i64) -> StorageResult<()> { Ok(()) }
    fn finish(&self, _: &Arc<dyn RowStore>, _: i64) -> StorageResult<()> { Ok(()) }
}
