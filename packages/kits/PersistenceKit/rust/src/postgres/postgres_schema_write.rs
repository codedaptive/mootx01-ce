use super::*;

mod postgres_schema_write_run_ladder;

pub struct PostgresSchemaWrite<'a> {
    conn: &'a mut PooledClient,
    registry: &'a Mutex<SharedSchema>,
    forms: &'a PostgresSecretForms,
}

fn schema_write_lock(
    storage: &PostgresStorage,
    body: impl FnOnce(&mut PooledClient) -> StorageResult<()>,
) -> StorageResult<()> {
    let _eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    let mut conn = storage.checkout()?;
    with_estate_lock(&mut conn, body).map_err(|e| e.redacted(&storage.pool.secret_forms))
}

impl PostgresSchemaWrite<'_> {
    pub fn run(
        storage: &PostgresStorage,
        body: impl FnOnce(&mut PostgresSchemaWrite<'_>) -> StorageResult<()>,
    ) -> StorageResult<()> {
        schema_write_lock(storage, |conn| {
            refuse_non_persistence_kit_store(conn.get_mut())?;
            require_current_storage_layout(conn.get_mut())?;
            body(&mut PostgresSchemaWrite { conn, registry: &storage.schema, forms: &storage.pool.secret_forms })
        })
    }

    pub fn connection(&mut self) -> &mut Client {
        self.conn.get_mut()
    }

    pub fn level(&mut self, body: impl FnOnce(&mut Client) -> StorageResult<()>) -> StorageResult<()> {
        postgres_level(self.conn, body).map_err(|e| e.redacted(self.forms))
    }

    pub fn tables(&self) -> Vec<TableDeclaration> {
        self.registry.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
            .schema.as_ref().map(|s| s.tables.clone()).unwrap_or_default()
    }

    pub fn register(&self, committed: &SchemaDeclaration, target: &SchemaDeclaration) {
        let mut registry = self.registry.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if registry.schema.is_none() {
            let mut declaration = target.clone();
            declaration.tables = committed.tables.clone();
            registry.schema = Some(declaration);
        } else {
            merge_declarations(&mut registry.schema, committed);
        }
    }
}
