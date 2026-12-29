//! Setup for the mutation and projection checks: the columns, rows, store and matched tags.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Mutations and projection
// ─────────────────────────────────────────────────────────────────

/// The columns of the mutation fixture.
pub(super) fn mutation_columns() -> Vec<ColumnDeclaration> {
    vec![
        ColumnDeclaration::text("tag"),
        ColumnDeclaration::int("i").nullable(),
        ColumnDeclaration::float("f").nullable(),
        ColumnDeclaration::text("t").nullable(),
    ]
}

/// The mutation fixture rows. `big` holds 2^53 + 1, which an Int64 keeps and
/// a float of the same magnitude does not.
pub(super) fn mutation_rows() -> Vec<Row> {
    vec![
        row("i5", &[("i", int(5))]),
        row("f5", &[("f", float(5.0))]),
        row("nan", &[("f", nan())]),
        row("inull", &[("i", TypedValue::Null), ("f", TypedValue::Null)]),
        row("big", &[("i", int(9_007_199_254_740_993))]),
    ]
}

/// A store over the mutation fixture.
pub(super) fn mutation_store() -> InMemoryStorage {
    open_table(numbers_table(mutation_columns()), Vec::new(), mutation_rows())
}

/// The sorted tags `query` returns for `predicate`.
pub(super) fn matched_tags(storage: &InMemoryStorage, predicate: &StoragePredicate) -> Vec<String> {
    tags(
        storage
            .row_store()
            .query(NUMBERS, Some(predicate), &[], None, None)
            .expect("query"),
    )
}

/// The `t` assignment `update` applies in the mutation tests.
pub(super) fn set_t(value: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("t".to_string(), text(value))])
}
