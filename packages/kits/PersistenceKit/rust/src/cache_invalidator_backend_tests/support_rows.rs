//! Row fixtures for the B-14 wiring tests: the schemas, rows, reads and bounded waits.

use super::support_backends::{BOUND, POLL};
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use std::time::Instant;
use uuid::Uuid;

/// The table the foreign-write tests read and write.
pub(super) fn items_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "r14-items",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

/// A second kit's table, opened first so that `items` is migrated after `new`.
pub(super) fn anchor_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "r14-anchor",
        1,
        vec![TableDeclaration::new(
            "anchor",
            vec![ColumnDeclaration::uuid("id")],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn row(id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text(val.to_string())),
    ])
}

pub(super) fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

/// The `val` of row `id` as read through `rows`, or `None` when the row is absent.
pub(super) fn val(rows: &dyn RowStore, id: Uuid) -> Option<String> {
    let found = rows
        .query("items", Some(&id_predicate(id)), &[], None, None)
        .expect("query by id");
    match found.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Polls `condition` until it holds, parking `POLL` between checks. Panics with
/// `what` when `BOUND` elapses first.
pub(super) fn await_condition(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + BOUND;
    while !condition() {
        assert!(Instant::now() < deadline, "not within {BOUND:?}: {what}");
        std::thread::park_timeout(POLL);
    }
}

/// Reads row `id` through `rows` until it returns `expected`. A stale hot-tier
/// entry answers the old value until the invalidator evicts it, so this waits on
/// the read, not on elapsed time.
pub(super) fn await_read(rows: &dyn RowStore, id: Uuid, expected: &str, what: &str) {
    let deadline = Instant::now() + BOUND;
    loop {
        let seen = val(rows, id);
        if seen.as_deref() == Some(expected) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{what}: row {id} still reads {seen:?} {BOUND:?} after the foreign write; \
             expected {expected:?}. The warm hot-tier entry was not invalidated."
        );
        std::thread::park_timeout(POLL);
    }
}
