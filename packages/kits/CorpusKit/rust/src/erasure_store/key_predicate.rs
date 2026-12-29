use persistence_kit::{Column, StoragePredicate, TypedValue};
use uuid::Uuid;

pub(crate) fn key_predicate(table: &str, key: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Uuid(key))
}
