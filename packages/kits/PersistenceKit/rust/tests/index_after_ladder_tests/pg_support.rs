//! Setup: the PostgreSQL open, reset and readers.

use super::*;

/// A PostgreSQL estate at `url` opened at `schema`, under a fresh estate ID as
/// every start does.
pub(super) fn open_pg(url: &str, schema: &SchemaDeclaration) -> PostgresStorage {
    let storage = PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage.open(schema).expect("open estate schema");
    storage
}

/// Drop this fixture's table and its schema-version row so a run against a
/// reused database starts from no estate. The meta table exists only once an
/// open has run, so the row delete is guarded.
pub(super) fn pg_reset(url: &str) {
    let mut client = postgres::Client::connect(url, postgres::NoTls).expect("raw client");
    client
        .batch_execute(
            r#"
            DO $$ BEGIN
              IF to_regclass('moot._storagekit_meta') IS NOT NULL THEN
                DELETE FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:pk_index_after_ladder_rust';
              END IF;
            END $$;
            DROP TABLE IF EXISTS "moot"."pk_ial_state_rust";
            "#,
        )
        .expect("reset the fixture");
}

/// The `indexdef` of `INDEX` in the estate schema, one entry per match.
pub(super) fn pg_index_defs(client: &mut postgres::Client) -> Vec<String> {
    client
        .query(
            "SELECT indexdef FROM pg_indexes WHERE schemaname = $1 AND indexname = $2",
            &[&EXPECTED_SCHEMA, &INDEX],
        )
        .expect("pg_indexes")
        .iter()
        .map(|r| r.get::<_, String>(0))
        .collect()
}

/// Whether the estate schema's `TABLE` has a column named `column`.
pub(super) fn pg_has_column(client: &mut postgres::Client, column: &str) -> bool {
    let count: i64 = client
        .query_one(
            "SELECT count(*) FROM information_schema.columns \
             WHERE table_schema = $1 AND table_name = $2 AND column_name = $3",
            &[&EXPECTED_SCHEMA, &TABLE, &column],
        )
        .expect("information_schema.columns")
        .get(0);
    count == 1
}
