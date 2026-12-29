//! Setup for the registration cases: catalog listings, the owner layout and the cross-kit assertions.

use std::collections::BTreeMap;
use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::types::TypedValue;
use persistence_kit::{Storage, ESTATE_SCHEMA_NAME};
use super::support::*;

/// Every table name `sqlite_master` lists at `path`, sorted. The catalog is
/// read over a read-only connection of the probe's own.
pub(super) fn sqlite_table_names(path: &str) -> Vec<String> {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed")
        .expect("open read-only probe connection");
    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .expect("sqlite_master listing");
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .expect("sqlite_master listing")
        .map(|name| name.expect("table name"))
        .collect()
}

/// Every table name in the estate schema, read from `pg_tables` over a
/// connection of the probe's own.
pub(super) fn pg_table_names(url: &str) -> Vec<String> {
    let mut client = postgres::Client::connect(url, postgres::NoTls).expect("probe connection");
    let rows = client
        .query(
            "SELECT tablename FROM pg_tables WHERE schemaname = $1 ORDER BY tablename",
            &[&ESTATE_SCHEMA_NAME],
        )
        .expect("pg_tables listing");
    rows.iter().map(|row| row.get::<_, String>(0)).collect()
}

/// The owner's layout of `legacy`: the legacy columns and one more. It differs
/// from the layout kit `legacy` declares, and the extra column is physically
/// present, so the frozen checks pass. Registration then follows the backend's
/// existing rule: SQLite keeps the owner; PostgreSQL replaces its layout.
fn owner_layout() -> SchemaDeclaration {
    SchemaDeclaration::new(
        OWNER_KIT,
        1,
        vec![TableDeclaration::new(
            "legacy",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("body"),
                ColumnDeclaration::text("extra").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
}

/// A different kit has registered `legacy` with a different layout, and kit
/// `legacy` then calls `open_existing` with its own layout.
///
/// The Rust port has no cross-kit layout refusal on any path. `open_existing`
/// applies each backend's existing registration rule unchanged, exactly as `open`
/// and `migrate` register on that backend, so it does not error and the registry
/// ends as that rule leaves it. The Swift SQLite port refuses this case with
/// `table <t> has conflicting declarations from <owner> and <kit>`, so the two
/// ports differ here.
///
/// The rules differ by backend. SQLite keeps the first registration
/// (`register_table_declarations`). The PostgreSQL registry replaces a same-named
/// declaration (`merge_declarations`). The probe is a whole-row read of a row
/// inserted through the registry: its values carry the owner's `extra` column
/// exactly when the owner's three-column layout is the registered one.
pub(super) fn assert_cross_kit_registration_follows_the_backend_rule(
    storage: &dyn Storage,
    owner_layout_stays_registered: bool,
) {
    storage.open(&owner_layout()).expect("the owner registers legacy with three columns");
    storage.open(&stamp_legacy(3)).expect("kit legacy is stamped at 3, with no table");
    assert_eq!(
        storage.open_existing(&legacy_at(3)),
        Ok(()),
        "no cross-kit layout refusal exists in the Rust port, so open_existing registers"
    );
    storage
        .row_store()
        .insert(
            "legacy",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Text("row-1".to_string())),
                ("body".to_string(), TypedValue::Text(BODY.to_string())),
            ]),
        )
        .expect("the registered layout accepts an id and a body");
    let rows = storage
        .row_store()
        .query("legacy", None, &[], None, None)
        .expect("the whole-row read answers");
    assert_eq!(rows.len(), 1, "the inserted row is read");
    assert_eq!(
        rows[0].values.contains_key("extra"),
        owner_layout_stays_registered,
        "the whole-row read decodes by the layout the backend's rule leaves registered"
    );
    assert_eq!(
        rows[0].values.get("body"),
        Some(&TypedValue::Text(BODY.to_string())),
        "body decodes as text under either layout"
    );
}

/// After `open_existing` the table is present. A later hop under kit `legacy` at
/// version 4 that drops it leaves it absent.
pub(super) fn assert_later_hop_drops_the_registered_table<S: Storage>(storage: &S, migrate: fn(&S, &SchemaDeclaration) -> persistence_kit::StorageResult<()>) {
    assert_eq!(storage.table_exists("legacy"), Ok(true), "the registered table is present");
    let drop_legacy = SchemaDeclaration::new(KIT, 4, vec![]).with_migrations(vec![Migration {
        from_version: 3,
        to_version: 4,
        operations: vec![SchemaOperation::DropTable { name: "legacy".to_string() }],
    }]);
    migrate(storage, &drop_legacy).expect("kit legacy drops its own table at 4");
    assert_eq!(storage.table_exists("legacy"), Ok(false), "a dropped table is absent");
}
