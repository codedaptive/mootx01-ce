// codechi:test rit
//! Drawer writes keep the stored spelling, and reads prefer the exact copy.

use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, each_backend, lookup, plant_content, plant, rows, DRAWER_WRITES};

/// The stable vector's caller-supplied mixed-case spelling.
const VECTOR_MIXED: &str = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

// MARK: - 2. Drawer writes

/// Each bitmap, derived-flag, subject and dataset write, requested in uppercase,
/// changes the lowercase row it finds and adds no second row. A state write is not covered here.
#[test]
fn drawer_writes_preserve_stored_spelling() {
    each_backend("drawer_writes_preserve_stored_spelling", |backend| {
        for op in DRAWER_WRITES {
            let h = lookup(backend);
            plant(&h, VECTOR_LOWER);
            let before = rows(&h, "drawers", "id", &[VECTOR_UPPER, VECTOR_LOWER]);
            let changed = op.run(&h, VECTOR_UPPER);
            let after = rows(&h, "drawers", "id", &[VECTOR_UPPER, VECTOR_LOWER]);
            assert_eq!(changed, 1, "{backend:?} {op:?}: the upper request finds the lower-stored row");
            assert_eq!(after.len(), 1, "{backend:?} {op:?}: the write adds no second physical row");
            assert_eq!(after.first().and_then(|row| row.get("id")), Some(&TypedValue::Text(VECTOR_LOWER.to_string())),
                       "{backend:?} {op:?}: the stored spelling is kept");
            assert_ne!(after, before, "{backend:?} {op:?}: the stored row is the one written");
        }
    });
}

/// With both physical spellings present, an ordinary write changes only the copy its id names.
#[test]
fn drawer_write_exact_copy_wins_with_two_spellings() {
    each_backend("drawer_write_exact_copy_wins_with_two_spellings", |backend| {
        let h = lookup(backend);
        plant_content(&h, VECTOR_UPPER, "upper body");
        plant_content(&h, VECTOR_LOWER, "lower body");
        let upper_before = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        let lower_before = rows(&h, "drawers", "id", &[VECTOR_LOWER]);
        assert_eq!(h.store.set_span_indexed_at(VECTOR_LOWER, NOW).unwrap_or(0), 1,
                   "{backend:?}: the lowercase request changes one row");
        let upper_after = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        let lower_after = rows(&h, "drawers", "id", &[VECTOR_LOWER]);
        assert_eq!(upper_after, upper_before, "{backend:?}: the uppercase copy is untouched by the lowercase write");
        assert_ne!(lower_after, lower_before, "{backend:?}: the lowercase copy is the one written");
        assert_eq!(h.store.set_ssc_facts(VECTOR_UPPER, Some("upper facts"), NOW).unwrap_or(0), 1,
                   "{backend:?}: the uppercase request changes one row");
        assert_eq!(rows(&h, "drawers", "id", &[VECTOR_LOWER]), lower_after,
                   "{backend:?}: the lowercase copy is untouched by the uppercase write");
    });
}

/// A single read with two physical copies returns the copy named exactly, then the uppercase copy, then the lowercase.
#[test]
fn drawer_read_priority_exact_then_upper_then_lower() {
    each_backend("drawer_read_priority_exact_then_upper_then_lower", |backend| {
        let h = lookup(backend);
        plant_content(&h, VECTOR_UPPER, "upper body");
        plant_content(&h, VECTOR_LOWER, "lower body");
        let content = |id: &str| h.store.get_drawer(id).ok().flatten().map(|d| d.content);
        assert_eq!(content(VECTOR_LOWER).as_deref(), Some("lower body"),
                   "{backend:?}: the exact lowercase text reads its own copy");
        assert_eq!(content(VECTOR_UPPER).as_deref(), Some("upper body"),
                   "{backend:?}: the exact uppercase text reads its own copy");
        assert_eq!(content(VECTOR_MIXED).as_deref(), Some("upper body"),
                   "{backend:?}: a mixed spelling reads the uppercase copy before the lowercase copy");
    });
}
