//! Setup for the update and delete checks: the mutation rows, store and id readers.

use super::*;

/// The table the update and delete tests run on, with the Swift fixture's
/// columns: text key `id`, nullable int `v`, nullable text `s`, nullable int `b`.
pub(super) const MUTATIONS: &str = "mutations";

/// A fixture row of the `MUTATIONS` table: `id` and `fields`.
pub(super) fn mutation_row(id: &str, fields: &[(&str, TypedValue)]) -> Row {
    let mut values: Row = fields
        .iter()
        .map(|(name, value)| (name.to_string(), value.clone()))
        .collect();
    values.insert("id".to_string(), text(id));
    values
}

/// The four fixture rows: `n1` (v 5), `n2` (v 7), `sn` (every nullable column
/// stored Null) and `ab` (no nullable column present).
pub(super) fn mutation_store() -> InMemoryStorage {
    let table = TableDeclaration::new(
        MUTATIONS,
        vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::int("v").nullable(),
            ColumnDeclaration::text("s").nullable(),
            ColumnDeclaration::int("b").nullable(),
        ],
        vec!["id".to_string()],
    );
    open_store(
        table,
        Vec::new(),
        vec![
            mutation_row("n1", &[("v", TypedValue::Int(5)), ("s", text("abc")), ("b", TypedValue::Int(3))]),
            mutation_row("n2", &[("v", TypedValue::Int(7)), ("s", text("xyz")), ("b", TypedValue::Int(4))]),
            mutation_row("sn", &[("v", TypedValue::Null), ("s", TypedValue::Null), ("b", TypedValue::Null)]),
            mutation_row("ab", &[]),
        ],
    )
}

/// The sorted `id` of each row.
pub(super) fn ids(rows: impl IntoIterator<Item = Row>) -> Vec<String> {
    let mut ids: Vec<String> = rows
        .into_iter()
        .filter_map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect();
    ids.sort();
    ids
}

/// The sorted `id` of the `MUTATIONS` rows `predicate` matches, every row when
/// `predicate` is `None`.
pub(super) fn mutation_ids(storage: &InMemoryStorage, predicate: Option<&StoragePredicate>) -> Vec<String> {
    let rows = storage
        .row_store()
        .query(MUTATIONS, predicate, &[], None, None)
        .expect("query");
    ids(rows.into_iter().map(|row| row.values))
}

/// `s` is the column the update tests write, and `s = "u"` the value written.
pub(super) fn set_u() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("s".to_string(), text("u"))])
}

/// The rows the update tests wrote: `s = "u"`.
pub(super) fn written() -> StoragePredicate {
    StoragePredicate::Eq(Column::new(MUTATIONS, "s"), text("u"))
}
