//! No-key fixture setup: the no-key schema and rows, the fixture (a) row ids, and the change assertions.

use persistence_kit::{
    Column, ColumnDeclaration, SchemaDeclaration, StorageEvent, StorageResult, StoragePredicate,
    TableChange, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::Receiver;
use uuid::Uuid;

/// The declaration for the no-key case: `no_key_declared` with no primary key and
/// no `row_id` column.
pub(super) fn no_key_declared_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceNoKeyKit",
        1,
        vec![TableDeclaration::new(
            "no_key_declared",
            vec![ColumnDeclaration::text("name"), ColumnDeclaration::text("v")],
            vec![],
        )],
    )
}

pub(super) fn no_key_row(name: &str, v: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("v".to_string(), TypedValue::Text(v.to_string())),
    ])
}

pub(super) fn no_key_name_eq(table: &str, name: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "name"), TypedValue::Text(name.to_string()))
}

/// The `row_id` values of fixture (a), as lowercase hyphenated UUID text, the form
/// `Uuid::to_string` produces. Rows r1 and r2 are named `a`; row r3 is named `b`.
pub(super) const ROW_ID_R1: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const ROW_ID_R2: &str = "22222222-2222-4222-8222-222222222222";
pub(super) const ROW_ID_R3: &str = "33333333-3333-4333-8333-333333333333";

/// One fixture (a) row: `row_id` as UUID text, `name`, and `v` set to `x`.
pub(super) fn row_id_row(row_id: &str, name: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("row_id".to_string(), TypedValue::Text(row_id.to_string())),
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("v".to_string(), TypedValue::Text("x".to_string())),
    ])
}

/// The event set the no-key fixtures observe.
pub(super) fn update_and_delete_events() -> BTreeSet<StorageEvent> {
    BTreeSet::from([StorageEvent::Update, StorageEvent::Delete])
}

/// Every change pending on `rx`, in delivery order. Never blocks.
pub(super) fn drain_changes(rx: &Receiver<TableChange>) -> Vec<TableChange> {
    rx.try_iter().collect()
}

/// Asserts that no update or delete change is pending on `rx`. Called after the
/// writes under test returned, so any change they emit is already in the channel.
pub(super) fn assert_no_update_or_delete_change(backend: &str, table: &str, rx: &Receiver<TableChange>) {
    let pending: Vec<(StorageEvent, Option<Uuid>)> = drain_changes(rx)
        .iter()
        .map(|change| (change.event, change.row_key))
        .collect();
    assert!(
        pending.is_empty(),
        "{backend}: {table} has no key column, so its update and delete record no change, got {pending:?}"
    );
}

/// Records a failure unless the step returned `expected` rows or the count.
pub(super) fn expect_count(failures: &mut Vec<String>, step: &str, result: StorageResult<usize>, expected: usize) {
    match result {
        Ok(count) if count == expected => {}
        Ok(count) => failures.push(format!("{step}: returned {count}, expected {expected}")),
        Err(error) => failures.push(format!("{step}: failed: {error}")),
    }
}

/// Records a failure unless `changes` holds exactly one `event` change per key in
/// `keys`, each carrying that key. Both sides are sorted before the comparison, so
/// a missing change, an extra change and a wrong key each show in the message.
pub(super) fn expect_change_keys(
    failures: &mut Vec<String>,
    step: &str,
    changes: &[TableChange],
    event: StorageEvent,
    keys: &[Uuid],
) {
    let mut got: Vec<(StorageEvent, Option<Uuid>)> =
        changes.iter().map(|change| (change.event, change.row_key)).collect();
    let mut want: Vec<(StorageEvent, Option<Uuid>)> =
        keys.iter().map(|key| (event, Some(*key))).collect();
    got.sort();
    want.sort();
    if got != want {
        failures.push(format!("{step}: expected changes {want:?}, got {got:?}"));
    }
}
