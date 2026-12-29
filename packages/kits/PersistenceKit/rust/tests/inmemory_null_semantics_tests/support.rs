//! Setup for the NULL semantics tests: the constants and the four-row fixture on both stores.

use super::*;

/// Kit name of every schema these tests open.
pub(super) const KIT: &str = "null-semantics-test";
/// The fixture table (row store) whose rows the matrix runs over.
pub(super) const NULLS: &str = "nulls";
/// The table with a declared index on nullable `t` (`declared_index_store`).
pub(super) const INDEXED: &str = "indexed";
/// The table keyed by nullable text `id` (`key_index_store`).
pub(super) const KEYED: &str = "keyed";

/// One stored row: column name to value.
pub(super) type Row = BTreeMap<String, TypedValue>;

/// Every fixture row.
pub(super) const ALL: &[&str] = &["absent", "null", "val", "other"];
/// The two rows on which a comparison, `LikePattern` or bitmask leaf over
/// `t`, `n` or `b`, or an `In` over a non-empty list, is UNKNOWN.
pub(super) const UNKNOWN_ROWS: &[&str] = &["absent", "null"];

// ─────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────

/// A `TypedValue::Text` holding `value`.
pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

/// Column `name` of the `nulls` fixture table.
pub(super) fn col(name: &str) -> Column {
    Column::new(NULLS, name)
}

/// `Not(p)`.
pub(super) fn not(p: StoragePredicate) -> StoragePredicate {
    StoragePredicate::Not(Box::new(p))
}

/// `LikePattern(t, pattern)` with no escape character.
pub(super) fn like(pattern: &str) -> StoragePredicate {
    StoragePredicate::LikePattern(col("t"), pattern.to_string(), None)
}

/// The fixture row named `tag` (see the module comment).
pub(super) fn fixture_row(tag: &str) -> Row {
    let mut row = BTreeMap::from([("tag".to_string(), text(tag))]);
    let (t, n, b) = match tag {
        "absent" => return row,
        "null" => (TypedValue::Null, TypedValue::Null, TypedValue::Null),
        "val" => (text("x"), TypedValue::Int(5), TypedValue::Bitmap(0b110)),
        "other" => (text("y"), TypedValue::Int(9), TypedValue::Bitmap(0b001)),
        unknown => panic!("no fixture row {unknown}"),
    };
    row.insert("t".to_string(), t);
    row.insert("n".to_string(), n);
    row.insert("b".to_string(), b);
    row
}

/// The fixture columns: text `tag`, and nullable text `t`, int `n` and
/// bitmap `b`.
pub(super) fn fixture_columns() -> Vec<ColumnDeclaration> {
    vec![
        ColumnDeclaration::text("tag"),
        ColumnDeclaration::text("t").nullable(),
        ColumnDeclaration::int("n").nullable(),
        ColumnDeclaration::bitmap("b").nullable(),
    ]
}

/// The `tag` of each row, sorted.
pub(super) fn tags(rows: impl IntoIterator<Item = Row>) -> Vec<String> {
    let mut tags: Vec<String> = rows
        .into_iter()
        .map(|row| match row.get("tag") {
            Some(TypedValue::Text(tag)) => tag.clone(),
            other => format!("{other:?}"),
        })
        .collect();
    tags.sort();
    tags
}

/// `expected` as owned strings, sorted, for comparison with `tags`.
pub(super) fn sorted(expected: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    out.sort();
    out
}

/// An InMemory store holding `table` (and `indices`), with one row per `rows`.
pub(super) fn open_store(table: TableDeclaration, indices: Vec<IndexDeclaration>, rows: Vec<Row>) -> InMemoryStorage {
    let name = table.name.clone();
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage
        .open(&SchemaDeclaration::new(KIT, 1, vec![table]).with_indices(indices))
        .expect("open schema");
    let store = storage.row_store();
    for row in rows {
        store.insert(&name, row).expect("insert fixture row");
    }
    storage
}

/// The `nulls` row-store table holding the fixture rows named in `rows`.
pub(super) fn nulls_store(rows: &[&str]) -> InMemoryStorage {
    open_store(
        TableDeclaration::new(NULLS, fixture_columns(), vec!["tag".to_string()]),
        Vec::new(),
        rows.iter().map(|tag| fixture_row(tag)).collect(),
    )
}
