//! A `PostgresStorage` over one URL, and the catalog query both ports compare.

use super::*;

pub(crate) fn storage(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("PostgresStorage::new")
}

/// The `generation` columns, the vectors indices, the registry table, the
/// vectors UNIQUE constraint and the stored kit version, read from the catalog
/// of the estate schema, sorted. Same query as the Swift suite.
pub(crate) fn catalog(url: &str) -> Vec<String> {
    let schema = ESTATE_SCHEMA_NAME;
    let kit_key = format!("schema_version:{}", VectorStore::schema_declaration().kit_id);
    let sql = format!(
        "SELECT 'column ' || table_name || '.' || column_name || ' ' || data_type || ' ' \
                || is_nullable || ' ' || coalesce(column_default, '') \
           FROM information_schema.columns \
          WHERE table_schema = '{schema}' AND column_name = 'generation' \
         UNION ALL \
         SELECT 'index ' || indexname FROM pg_indexes \
          WHERE schemaname = '{schema}' AND tablename = 'vectors' AND indexname LIKE 'idx_%' \
         UNION ALL \
         SELECT 'table ' || table_name FROM information_schema.tables \
          WHERE table_schema = '{schema}' AND table_name = 'vector_generations' \
         UNION ALL \
         SELECT 'unique ' || conname || ' ' || pg_get_constraintdef(oid) FROM pg_constraint \
          WHERE conrelid = '{schema}.vectors'::regclass AND contype = 'u' \
         UNION ALL \
         SELECT 'version ' || value FROM {schema}.\"_storagekit_meta\" WHERE key = '{kit_key}' \
         ORDER BY 1"
    );
    psql(url, &sql).lines().map(str::to_string).collect()
}
