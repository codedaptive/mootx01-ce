use super::*;

mod sqlite_schema_write_run_ladder;

pub struct SqliteSchemaWrite<'a>(&'a mut Inner);

fn schema_write_turn(
    storage: &SqliteStorage,
    body: impl FnOnce(&mut Inner) -> StorageResult<()>,
) -> StorageResult<()> {
    let _eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    let _turn = storage.tx_coord.write_turn();
    let mut inner = storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: "migrate: the connection lock is poisoned".into(),
    })?;
    inner.require_activated("migrate")?;
    body(&mut inner)
}

impl SqliteSchemaWrite<'_> {
    pub fn run(
        storage: &SqliteStorage,
        body: impl FnOnce(&mut SqliteSchemaWrite<'_>) -> StorageResult<()>,
    ) -> StorageResult<()> {
        schema_write_turn(storage, |inner| {
            refuse_non_persistence_kit_store(&inner.conn, &storage.config)?;
            require_current_storage_layout(&inner.conn)?;
            inner.run_write(|inner| body(&mut SqliteSchemaWrite(inner)))
        })
    }

    pub fn connection(&self) -> &Connection {
        &self.0.conn
    }

    pub fn level(&mut self, body: impl FnOnce(&Connection) -> StorageResult<()>) -> StorageResult<()> {
        in_one_level(self.0, body)
    }

    pub fn tables(&self) -> Vec<TableDeclaration> {
        self.0.schema.as_ref().map(|s| s.tables.clone()).unwrap_or_default()
    }

    pub fn register(&mut self, schema: &SchemaDeclaration) {
        register_table_declarations(self.0, schema, true);
    }
}
