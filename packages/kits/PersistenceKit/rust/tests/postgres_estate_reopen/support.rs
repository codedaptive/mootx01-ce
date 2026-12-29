//! Shared setup for the estate-reopen suite: the schema, the open and the catalog probes.

use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The estate schema the gate expects, written out rather than read from the
/// crate so the gate states the ruling's name independently of the code.
pub(super) const EXPECTED_SCHEMA: &str = "moot";

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "PostgresEstateReopen",
        1,
        vec![TableDeclaration::new(
            "reopen_items",
            vec![ColumnDeclaration::text("label"), ColumnDeclaration::text("note")],
            vec!["label".to_string()],
        )],
    )
}

/// A storage on `url` under `estate_id`, opened at the test schema.
pub(super) fn open(url: &str, estate_id: Uuid) -> PostgresStorage {
    let storage = PostgresStorage::new(EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage.open(&schema()).expect("open estate schema");
    storage
}

pub(super) fn item(label: &str, note: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("label".to_string(), TypedValue::Text(label.to_string())),
        ("note".to_string(), TypedValue::Text(note.to_string())),
    ])
}

/// The schemas (by name) that hold `table`, read straight from the server.
pub(super) fn schemas_holding(client: &mut postgres::Client, table: &str) -> Vec<String> {
    client
        .query(
            "SELECT table_schema FROM information_schema.tables WHERE table_name = $1 ORDER BY 1",
            &[&table],
        )
        .expect("information_schema.tables")
        .iter()
        .map(|r| r.get::<_, String>(0))
        .collect()
}

/// How many schemas named `pk_<anything>` the database holds.
pub(super) fn pk_schema_count(client: &mut postgres::Client) -> i64 {
    client
        .query_one("SELECT count(*) FROM pg_namespace WHERE nspname LIKE 'pk\\_%'", &[])
        .expect("pg_namespace")
        .get(0)
}
