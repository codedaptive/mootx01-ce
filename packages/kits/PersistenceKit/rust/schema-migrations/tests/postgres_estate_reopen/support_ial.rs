use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage, StoragePredicate};
use std::collections::BTreeMap;
use uuid::Uuid;
use super::support::*;

pub(super) const IAL_TABLE: &str = "pk_ial_state_rust";
const IAL_INDEX: &str = "idx_pk_ial_rust_shared_rows_retained";
const IAL_KIT: &str = "pk_index_after_ladder_rust";
const IAL_MASK: i64 = 65537;

fn ial_table(with_bitmap: bool) -> TableDeclaration {
    let mut columns = vec![ColumnDeclaration::text("content_id"), ColumnDeclaration::text("payload")];
    if with_bitmap {
        columns.push(ColumnDeclaration::bitmap("operational_bitmap"));
    }
    TableDeclaration::new(IAL_TABLE, columns, vec!["content_id".to_string()])
}

pub(super) fn ial_row(content_id: &str, payload: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("content_id".to_string(), TypedValue::Text(content_id.to_string())),
        ("payload".to_string(), TypedValue::Text(payload.to_string())),
    ])
}

pub(super) fn ial_v1() -> SchemaDeclaration {
    SchemaDeclaration::new(IAL_KIT, 1, vec![ial_table(false)])
}

pub(super) fn ial_v2() -> SchemaDeclaration {
    let index = IndexDeclaration::new(IAL_INDEX, IAL_TABLE, vec!["content_id".to_string()]).with_predicate(
        StoragePredicate::BitmaskAll { column: Column::new(IAL_TABLE, "operational_bitmap"), mask: IAL_MASK },
    );
    SchemaDeclaration::new(IAL_KIT, 2, vec![ial_table(true)])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddColumn {
                table: IAL_TABLE.to_string(),
                column: ColumnDeclaration::bitmap("operational_bitmap"),
            }],
        }])
        .with_indices(vec![index])
}

pub(super) fn open_at(url: &str, schema: &SchemaDeclaration) -> PostgresStorage {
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

pub(super) fn ial_reset(url: &str) {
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

pub(super) fn ial_column_count(client: &mut postgres::Client) -> i64 {
    client
        .query_one(
            "SELECT count(*) FROM information_schema.columns \
             WHERE table_schema = $1 AND table_name = $2 AND column_name = 'operational_bitmap'",
            &[&EXPECTED_SCHEMA, &IAL_TABLE],
        )
        .expect("information_schema.columns")
        .get(0)
}

pub(super) fn ial_index_defs(client: &mut postgres::Client) -> Vec<String> {
    client
        .query(
            "SELECT indexdef FROM pg_indexes WHERE schemaname = $1 AND indexname = $2",
            &[&EXPECTED_SCHEMA, &IAL_INDEX],
        )
        .expect("pg_indexes")
        .iter()
        .map(|r| r.get::<_, String>(0))
        .collect()
}
