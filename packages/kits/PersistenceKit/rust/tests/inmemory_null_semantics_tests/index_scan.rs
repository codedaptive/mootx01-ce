// codechi:test zit
//! An indexed column gives the scan's answer for Eq Null and In with a Null member.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Index vs scan: an indexed column gives the scan's answer
// ─────────────────────────────────────────────────────────────────

/// `Eq(t, Null)` on a declared-index column matches no row, as the scan.
#[test]
fn declared_index_eq_null_matches_scan() {
    let p = StoragePredicate::Eq(Column::new(INDEXED, "t"), TypedValue::Null);
    assert_index_matches_scan(declared_index_store, INDEXED, p, &[]);
}

/// `In(t, [Null, x])` on a declared-index column matches only the row whose
/// `t` is `x`, as the scan.
#[test]
fn declared_index_in_with_null_matches_scan() {
    let p = StoragePredicate::In(
        Column::new(INDEXED, "t"),
        vec![TypedValue::Null, text("x")],
    );
    assert_index_matches_scan(declared_index_store, INDEXED, p, &["a"]);
}

/// `Eq(id, Null)` on the primary key matches no row, the Null-keyed one
/// included, as the scan.
#[test]
fn key_index_eq_null_matches_scan() {
    let p = StoragePredicate::Eq(Column::new(KEYED, "id"), TypedValue::Null);
    assert_index_matches_scan(key_index_store, KEYED, p, &[]);
}

/// `In(id, [Null, k1])` on the primary key matches only `k1`, as the scan.
#[test]
fn key_index_in_with_null_matches_scan() {
    let p = StoragePredicate::In(
        Column::new(KEYED, "id"),
        vec![TypedValue::Null, text("k1")],
    );
    assert_index_matches_scan(key_index_store, KEYED, p, &["k1"]);
}
