//! Setup for the no-key-column case: the tables, rows, write sequence and counts.

use crate::common::TestDatabase;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{ESTATE_SCHEMA_NAME, RowStore, StoragePredicate, StorageResult, TableChange};
use std::collections::BTreeMap;
use super::support::*;

/// The table G11 declares with no primary key and no `row_id` column.
pub(super) const NO_KEY_DECLARED: &str = "no_key_declared";

/// The table G11 creates with raw DDL, outside the opened declaration.
pub(super) const NO_KEY_UNDECLARED: &str = "no_key_undeclared";

/// The declaration G11 opens. It names `no_key_declared` only; `no_key_undeclared`
/// is absent from it on purpose.
pub(super) fn no_key_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        KIT_ID,
        1,
        vec![TableDeclaration::new(
            NO_KEY_DECLARED,
            vec![ColumnDeclaration::text("name"), ColumnDeclaration::text("v")],
            vec![],
        )],
    )
}

fn no_key_row(name: &str, v: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("v".to_string(), TypedValue::Text(v.to_string())),
    ])
}

pub(super) fn name_eq(table: &str, name: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "name"), TypedValue::Text(name.to_string()))
}

/// What one G11 write sequence returned: the three affected-row counts and the
/// number of rows the query found after the deletes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct NoKeyCounts {
    pub(super) updated: usize,
    pub(super) deleted_b: usize,
    pub(super) deleted_a: usize,
    pub(super) remaining: usize,
}

/// The G11 write sequence through one row store, in this order: inserts of name
/// a, a, b; an update of v where name = a; a delete where name = b; a delete
/// where name = a; a query for all rows; an insert of the marker row. The
/// marker is the only row the sequence leaves behind.
pub(super) fn no_key_write_sequence(rows: &dyn RowStore, table: &str) -> StorageResult<NoKeyCounts> {
    for name in ["a", "a", "b"] {
        rows.insert(table, no_key_row(name, "x"))?;
    }
    let updated = rows.update(
        table,
        BTreeMap::from([("v".to_string(), TypedValue::Text("z".to_string()))]),
        &name_eq(table, "a"),
    )?;
    let deleted_b = rows.delete(table, &name_eq(table, "b"))?;
    let deleted_a = rows.delete(table, &name_eq(table, "a"))?;
    let remaining = rows.query(table, None, &[], None, None)?.len();
    rows.insert(table, no_key_row("marker", "m"))?;
    Ok(NoKeyCounts {
        updated,
        deleted_b,
        deleted_a,
        remaining,
    })
}

/// The `name` text an insert change carries. Every change G11 expects is an
/// insert, and an insert change carries the values it wrote.
pub(super) fn change_name(change: &TableChange) -> String {
    match change.values.as_ref().and_then(|values| values.get("name")) {
        Some(TypedValue::Text(name)) => name.clone(),
        other => panic!("an insert change carries its name text: {other:?}"),
    }
}

/// Create `no_key_undeclared` with raw DDL on the test database. The estate schema
/// is where every connection's search_path points, so the backend's unqualified
/// statements reach the table. The schema exists only after an open, so the
/// caller opens the storage first.
pub(super) fn create_undeclared_no_key_table(db: &TestDatabase) {
    let mut client =
        postgres::Client::connect(db.url(), postgres::NoTls).expect("connect for the raw DDL");
    client
        .batch_execute(&format!(
            "CREATE TABLE \"{ESTATE_SCHEMA_NAME}\".\"{NO_KEY_UNDECLARED}\" (\"name\" TEXT, \"v\" TEXT)"
        ))
        .expect("create the undeclared table with raw DDL");
}
