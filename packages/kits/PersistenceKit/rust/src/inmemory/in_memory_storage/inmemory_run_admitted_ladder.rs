use super::InMemoryStorage;
use crate::error::StorageError;
use crate::inmemory::apply_migrations_inner::apply_migrations_inner;
use crate::inmemory::apply_schema::apply_schema;
use crate::inmemory::checked_version::checked_version;
use crate::inmemory::register_declared_indexes::register_declared_indexes;
use crate::schema::SchemaDeclaration;

pub fn inmemory_run_admitted_ladder(storage: &InMemoryStorage, schema: &SchemaDeclaration) -> Result<(), StorageError> {
    let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    schema.validate_table_names()?;
    let _turn = storage.tx_coord.write_turn();
    let mut state = storage.state.lock().unwrap();
    if checked_version(&state, schema)?.is_none() {
        return apply_schema(&mut state, schema);
    }
    if apply_migrations_inner(&mut state, schema)? > 0 {
        register_declared_indexes(&mut state, &schema.indices);
    }
    Ok(())
}
