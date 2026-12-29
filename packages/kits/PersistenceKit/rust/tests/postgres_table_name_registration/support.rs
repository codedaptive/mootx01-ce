//! Shared setup for the PostgreSQL table-name suite: the gate, the store, tables and probes.

use crate::common;
use common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sql_quoting::quote_identifier;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{PostgresStorage, ESTATE_SCHEMA_NAME};
use uuid::Uuid;

pub(super) const KIT: &str = "PostgresTableNameRegistrationKit";

/// The table `open` creates to hold schema-version stamps. A refused open on a
/// fresh database runs no SQL, so this table must not exist afterwards.
pub(super) const META_TABLE: &str = "_storagekit_meta";

/// A database of this case's own on the scratch server, dropped when the case
/// ends, or `None` when PERSISTENCEKIT_PG_URL is unset. It derefs to its
/// connection URL.
pub(super) fn url() -> Option<TestDatabase> {
    TestDatabase::from_env("postgres_table_name_registration")
}

pub(super) fn storage_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres")
}

/// A table with a uuid key and a text column. The name is the only thing a
/// refusal case varies.
pub(super) fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("label")],
        vec!["id".to_string()],
    )
}

pub(super) fn schema(version: i32, tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, tables)
}

/// The exact error a refusal must carry for `name`.
pub(super) fn refused(name: &str) -> StorageError {
    StorageError::InvalidIdentifier { name: name.to_string() }
}

/// Whether the estate schema holds a relation named `name`. The lookup goes
/// through `to_regclass` on the quoted, schema-qualified name, which returns
/// NULL when the relation does not exist. It opens its own connection, so the
/// answer reflects what the storage committed.
pub(super) fn pg_has_table(url: &str, name: &str) -> bool {
    let mut client = postgres::Client::connect(url, postgres::NoTls).expect("probe connection");
    let qualified = format!("{}.{}", ESTATE_SCHEMA_NAME, quote_identifier(name));
    let row = client
        .query_one("SELECT to_regclass($1::text) IS NOT NULL", &[&qualified])
        .expect("to_regclass probe");
    row.get(0)
}

/// Asserts a refused open on a fresh database left nothing behind: the
/// version meta table does not exist (so no version was stamped) and none of
/// the declared `tables` exist.
pub(super) fn assert_nothing_left_behind(url: &str, tables: &[&str]) {
    assert!(!pg_has_table(url, META_TABLE), "a refused open must not create the version meta table");
    for name in tables {
        assert!(!pg_has_table(url, name), "no table named {name} may be left behind");
    }
}
