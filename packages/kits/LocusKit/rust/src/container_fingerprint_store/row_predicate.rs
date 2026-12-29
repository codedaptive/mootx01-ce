use super::*;

/// The predicate naming one container's row.
pub(super) fn row_predicate(wing: &str, room: &str) -> StoragePredicate {
    StoragePredicate::all(vec![
        StoragePredicate::Eq(Column::new(TABLE, "wing"), TypedValue::Text(wing.to_string())),
        StoragePredicate::Eq(Column::new(TABLE, "room"), TypedValue::Text(room.to_string())),
    ])
}
