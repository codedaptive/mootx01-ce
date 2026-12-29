// codechi:test rit
//! Writes on a native UUID store use the storage comparison spelling.

use super::support::{VECTOR_LOWER, VECTOR_UPPER, Backend, lookup, plant, rows, set_column, DRAWER_WRITES, Checks, native};

/// On InMemory, each drawer write reaches a drawer whose id is stored as a native UUID, alone and beside a
/// lowercase TEXT copy. The write lands on the native row, keeps its native id, and leaves the lowercase
/// copy alone. The native id matches the uppercase text in storage, so the write addresses the stored
/// value and does not re-spell it.
#[test]
fn native_uuid_writes_use_storage_comparison_spelling() {
    let mut checks = Checks::default();
    for op in DRAWER_WRITES {
        let h = lookup(Backend::InMemory);
        plant(&h, VECTOR_UPPER);
        set_column(&h, "drawers", "id", VECTOR_UPPER, "id", native(VECTOR_UPPER));
        let before = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        let changed = op.run(&h, VECTOR_UPPER);
        let after = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        checks.check(changed == 1, format!("alone {op:?}: the write changes the native row"));
        checks.check(after != before, format!("alone {op:?}: the native row is the one written"));
        checks.check(after.first().and_then(|row| row.get("id")) == Some(&native(VECTOR_UPPER)),
                     format!("alone {op:?}: the id keeps its native type"));

        let h = lookup(Backend::InMemory);
        plant(&h, VECTOR_UPPER);
        set_column(&h, "drawers", "id", VECTOR_UPPER, "id", native(VECTOR_UPPER));
        plant(&h, VECTOR_LOWER);
        let native_before = rows(&h, "drawers", "id", &[VECTOR_UPPER]);
        let lower_before = rows(&h, "drawers", "id", &[VECTOR_LOWER]);
        let changed = op.run(&h, VECTOR_UPPER);
        checks.check(changed == 1, format!("beside {op:?}: the write changes the native row"));
        checks.check(rows(&h, "drawers", "id", &[VECTOR_UPPER]) != native_before,
                     format!("beside {op:?}: the native row is the one written"));
        checks.check(rows(&h, "drawers", "id", &[VECTOR_LOWER]) == lower_before,
                     format!("beside {op:?}: the lowercase TEXT copy is untouched"));
    }
    checks.finish("native_uuid_writes_use_storage_comparison_spelling");
}
