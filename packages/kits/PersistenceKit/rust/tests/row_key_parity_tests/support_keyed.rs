//! The keyed and composite-key tables the K-557 to K-591 vectors use.

use persistence_kit::{
    Column, ColumnDeclaration, IndexDeclaration, SchemaDeclaration, Storage, StoragePredicate,
    TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;

/// The table whose single declared primary key `id` is a UUID column. Its columns
/// are `id` and `v`.
pub(super) const KEYED: &str = "keyed_uuid";

/// The table whose composite primary key is `id` then `part`. Its columns are `id`,
/// `part` and `v`.
pub(super) const COMPOSITE: &str = "keyed_composite";

/// The unique index on `name` that the upsert vectors conflict on. The table has no
/// key column, so this index is the only way an upsert finds the stored row. Every
/// upsert table makes `row_id` nullable, so a vector can upsert without writing it.
/// The index and its table are named as `names` names them.
pub(super) fn name_unique_index(names: &Names) -> IndexDeclaration {
    IndexDeclaration::new(names.of("ux_keyless_name"), names.of(DECLARED), vec!["name".to_string()]).unique()
}

/// The conflict columns of the upsert vectors: `name`, which `name_unique_index` covers.
pub(super) fn name_conflict() -> Vec<String> {
    vec!["name".to_string()]
}

/// The table shapes a vector runs on. The declared table runs on every backend. The
/// undeclared table runs on the SQL backends only, because InMemory refuses it.
pub(super) fn shapes_for(target: &Target) -> Vec<Shape> {
    if target.kind == Kind::InMemory {
        vec![Shape::Declared]
    } else {
        vec![Shape::Undeclared, Shape::Declared]
    }
}

/// A row of KEYED: `id` as a UUID value, and `v`.
pub(super) fn keyed_row(id: Uuid, v: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("v".to_string(), TypedValue::Text(v.to_string())),
    ])
}

/// A row of COMPOSITE: `id` as `id_value`, `part` as "p", and `v`.
pub(super) fn composite_row(id_value: TypedValue, v: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), id_value),
        ("part".to_string(), TypedValue::Text("p".to_string())),
        ("v".to_string(), TypedValue::Text(v.to_string())),
    ])
}

/// The predicate `column = text`.
pub(super) fn text_is(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(value.to_string()))
}

/// Opens `storage` with one declared table `table` of `columns` and the primary key
/// `primary_key`. Records a failure and returns false when the open fails.
pub(super) fn open_keyed(
    storage: &dyn Storage,
    table: &str,
    columns: Vec<ColumnDeclaration>,
    primary_key: &[&str],
    label: &str,
    failures: &mut Vec<String>,
) -> bool {
    let primary_key: Vec<String> = primary_key.iter().map(|column| column.to_string()).collect();
    let schema = SchemaDeclaration::new(table, 1, vec![TableDeclaration::new(table, columns, primary_key)]);
    ok(failures, &format!("{label}: open"), storage.open(&schema)).is_some()
}
