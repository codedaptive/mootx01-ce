// codechi:test zit
//! Update and delete skip UNKNOWN rows.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Update and delete skip UNKNOWN rows
// ─────────────────────────────────────────────────────────────────

/// `update` by `Neq(v, 5)` changes only `n2`: the `sn` and `ab` rows are
/// UNKNOWN and stay as they were.
#[test]
fn update_by_neq_skips_null_rows() {
    let storage = mutation_store();
    let updated = storage
        .row_store()
        .update(
            MUTATIONS,
            set_u(),
            &StoragePredicate::Neq(Column::new(MUTATIONS, "v"), TypedValue::Int(5)),
        )
        .expect("update");
    assert_eq!(updated, 1, "Neq(v, 5) is TRUE on n2 only");
    assert_eq!(mutation_ids(&storage, Some(&written())), sorted(&["n2"]));
}

/// `update` by `Eq(v, Null)` changes no row, the NULL ones included.
#[test]
fn update_by_eq_null_touches_nothing() {
    let storage = mutation_store();
    let updated = storage
        .row_store()
        .update(
            MUTATIONS,
            set_u(),
            &StoragePredicate::Eq(Column::new(MUTATIONS, "v"), TypedValue::Null),
        )
        .expect("update");
    assert_eq!(updated, 0, "Eq(v, Null) is UNKNOWN on every row");
    assert_eq!(mutation_ids(&storage, Some(&written())), Vec::<String>::new());
}

/// `delete` by `Neq(v, 5)` removes only `n2`: the `sn` and `ab` rows are
/// UNKNOWN and stay.
#[test]
fn delete_by_neq_skips_null_rows() {
    let storage = mutation_store();
    let removed = storage
        .row_store()
        .delete(
            MUTATIONS,
            &StoragePredicate::Neq(Column::new(MUTATIONS, "v"), TypedValue::Int(5)),
        )
        .expect("delete");
    assert_eq!(removed, 1, "Neq(v, 5) is TRUE on n2 only");
    assert_eq!(mutation_ids(&storage, None), sorted(&["ab", "n1", "sn"]));
}

/// `delete` by `Eq(v, Null)` removes no row, the NULL ones included.
#[test]
fn delete_by_eq_null_removes_nothing() {
    let storage = mutation_store();
    let removed = storage
        .row_store()
        .delete(
            MUTATIONS,
            &StoragePredicate::Eq(Column::new(MUTATIONS, "v"), TypedValue::Null),
        )
        .expect("delete");
    assert_eq!(removed, 0, "Eq(v, Null) is UNKNOWN on every row");
    assert_eq!(mutation_ids(&storage, None), sorted(&["ab", "n1", "n2", "sn"]));
}
