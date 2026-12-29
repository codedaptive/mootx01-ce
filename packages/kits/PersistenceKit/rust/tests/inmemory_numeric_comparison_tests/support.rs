//! Setup for the numeric comparison tests: the constants, values, rows and tables.

use super::*;

/// Kit name of every schema these tests open.
pub(super) const KIT: &str = "numeric-comparison-test";
/// The fixture table, row store and dataset alike, with text key `tag`.
pub(super) const NUMBERS: &str = "numbers";
/// The table with a declared index on text `t`.
pub(super) const INDEXED: &str = "indexed";
/// The table whose primary key is the integer `id`, which no index answers.
pub(super) const KEYED: &str = "keyed";
/// The table for the mixed-numeric upsert control.
pub(super) const UPSERTS: &str = "upserts";
/// The table for the nested-array control.
pub(super) const ARRAYS: &str = "arrays";
/// The table for the NaN-leaves control.
pub(super) const LEAVES: &str = "leaves";
/// 2^53, the first integer an f64 cannot tell from its successor.
pub(super) const TWO_POW_53: f64 = 9_007_199_254_740_992.0;

/// One stored row: column name to value.
pub(super) type Row = BTreeMap<String, TypedValue>;

// ─────────────────────────────────────────────────────────────────
// Values, rows and tables
// ─────────────────────────────────────────────────────────────────

pub(super) fn int(value: i64) -> TypedValue {
    TypedValue::Int(value)
}

pub(super) fn float(value: f64) -> TypedValue {
    TypedValue::Float(value)
}

pub(super) fn text(value: &str) -> TypedValue {
    TypedValue::Text(value.to_string())
}

/// A quiet NaN with the sign bit clear.
pub(super) fn nan() -> TypedValue {
    float(f64::from_bits(0x7FF8_0000_0000_0000))
}

/// A quiet NaN with the sign bit set.
pub(super) fn neg_nan() -> TypedValue {
    float(f64::from_bits(0xFFF8_0000_0000_0000))
}

/// A float value as its bit pattern, so a NaN case names its payload.
pub(super) fn float_bits(value: &TypedValue) -> String {
    match value {
        TypedValue::Float(f) => format!("{:#018X}", f.to_bits()),
        other => format!("{other:?}"),
    }
}

pub(super) fn col(table: &str, name: &str) -> Column {
    Column::new(table, name)
}

pub(super) fn not(predicate: StoragePredicate) -> StoragePredicate {
    StoragePredicate::Not(Box::new(predicate))
}

/// The row holding `fields`, with no tag.
pub(super) fn row_of(fields: &[(&str, TypedValue)]) -> Row {
    fields
        .iter()
        .map(|(name, value)| (name.to_string(), value.clone()))
        .collect()
}

/// The row holding `fields` and `tag`.
pub(super) fn row(tag: &str, fields: &[(&str, TypedValue)]) -> Row {
    let mut values = row_of(fields);
    values.insert("tag".to_string(), text(tag));
    values
}

/// The sorted `tag` of each row.
pub(super) fn tags(rows: Vec<StorageRow>) -> Vec<String> {
    let mut tags: Vec<String> = rows
        .iter()
        .map(|row| match row.get("tag") {
            Some(TypedValue::Text(tag)) => tag.clone(),
            other => format!("{other:?}"),
        })
        .collect();
    tags.sort();
    tags
}

/// `expected` as owned strings, sorted.
pub(super) fn sorted(expected: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
    out.sort();
    out
}

/// The `NUMBERS` table with `columns`, keyed by `tag`.
pub(super) fn numbers_table(columns: Vec<ColumnDeclaration>) -> TableDeclaration {
    TableDeclaration::new(NUMBERS, columns, vec!["tag".to_string()])
}

/// The declared `x` column for a value of `value`'s type. The InMemory stores
/// do not check declared types, so this only names the column.
pub(super) fn x_column(value: &TypedValue) -> ColumnDeclaration {
    let column = match value {
        TypedValue::Float(_) => ColumnDeclaration::float("x"),
        _ => ColumnDeclaration::int("x"),
    };
    column.nullable()
}

/// An InMemory storage holding `table`, its `indices`, and `rows`.
pub(super) fn open_table(table: TableDeclaration, indices: Vec<IndexDeclaration>, rows: Vec<Row>) -> InMemoryStorage {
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
