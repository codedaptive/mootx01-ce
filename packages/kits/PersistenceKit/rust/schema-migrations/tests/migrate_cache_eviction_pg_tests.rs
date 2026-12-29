// codechi:test zit

use crate::common;

use common::TestDatabase;
use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::types::{Column, StorageRow, TypedValue};
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage, RowStore,
    Storage, StoragePredicate,
};
use std::collections::BTreeMap;
use uuid::Uuid;

const KIT_ID: &str = "migrate-evict-pg";

fn cache_on() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 10_000_000, 2)
}

fn pg_config(url: &str, estate: Uuid, cache: EstateCacheConfig) -> EstateConfiguration {
    let backend = BackendConfiguration::Postgresql {
        connection_string: url.to_string(),
        pool_size: 2,
        connection_timeout_secs: 5.0,
        idle_timeout_secs: 30.0,
    };
    let mut config = EstateConfiguration::new(estate, backend);
    config.cache_config = cache;
    config
}

fn items_table(with_note: bool) -> TableDeclaration {
    let mut columns = vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")];
    if with_note {
        columns.push(ColumnDeclaration::text("note").nullable());
    }
    TableDeclaration::new("items", columns, vec!["id".to_string()])
}

fn items_v1() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 1, vec![items_table(true)])
}

fn drop_note_hop() -> Migration {
    Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropColumn {
            table: "items".to_string(),
            column_name: "note".to_string(),
        }],
    }
}

fn items_v2() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 2, vec![items_table(false)])
        .with_migrations(vec![drop_note_hop()])
}

fn items_v3_broken() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 3, vec![items_table(false)]).with_migrations(vec![
        drop_note_hop(),
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::AddColumn {
                table: "no_such_table".to_string(),
                column: ColumnDeclaration::text("x").nullable(),
            }],
        },
    ])
}

fn seed_row(id: Uuid) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text("kept".to_string())),
        ("note".to_string(), TypedValue::Text("stale-note".to_string())),
    ])
}

fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

fn read_row(rows: &dyn RowStore, id: Uuid) -> StorageRow {
    let mut found = rows
        .query("items", Some(&id_predicate(id)), &[], None, None)
        .expect("query by id");
    assert_eq!(found.len(), 1, "row {id} is present exactly once");
    found.remove(0)
}

fn read_note(rows: &dyn RowStore, id: Uuid) -> Option<String> {
    match read_row(rows, id).values.get("note") {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

fn seed_then_warm(db: &TestDatabase, estate: Uuid, id: Uuid) -> PostgresStorage {
    let seed = PostgresStorage::new(pg_config(db.url(), estate, cache_on()))
        .expect("construct seed storage");
    seed.open(&items_v1()).expect("open v1 on the seed instance");
    seed.row_store().insert("items", seed_row(id)).expect("seed row");
    seed.close().expect("close the seed instance: joins its invalidator");
    drop(seed);

    let warm = PostgresStorage::new(pg_config(db.url(), estate, cache_on()))
        .expect("construct warm storage");
    warm.open(&items_v1()).expect("open v1 on the warm instance");
    assert_eq!(
        read_note(&*warm.row_store(), id),
        Some("stale-note".to_string()),
        "precondition: the warm read sees the seeded note"
    );

    let foreign = PostgresStorage::new(pg_config(db.url(), estate, EstateCacheConfig::disabled()))
        .expect("construct foreign storage");
    foreign.open(&items_v1()).expect("open v1 on the foreign instance");
    let changed = foreign
        .row_store()
        .update(
            "items",
            BTreeMap::from([("note".to_string(), TypedValue::Text("foreign-note".to_string()))]),
            &id_predicate(id),
        )
        .expect("foreign write");
    assert_eq!(changed, 1, "the foreign write changes row {id}");

    assert_eq!(
        read_note(&*warm.row_store(), id),
        Some("stale-note".to_string()),
        "precondition: the warm entry still answers the seeded note after a foreign \
         write, so row {id} is in the hot tier before the schema change"
    );
    warm
}

#[path = "pg_eviction_cases.rs"]
mod pg_eviction_cases;
