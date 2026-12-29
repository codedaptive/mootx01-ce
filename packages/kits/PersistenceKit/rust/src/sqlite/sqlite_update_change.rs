//! The table change one updated row reports.

use super::*;

/// RETURNING has no ordering guarantee. Pair by agreement on unwritten,
/// non-generated columns; absent, undecodable or disagreeing classes carry None
/// rather than attaching another row's values. Each pre-read row supplies its
/// column diff and, unless SET rewrites the key, its key independently of pairing.
pub(super) fn sqlite_update_change(
    table: &str,
    old_key: Option<RowKey>,
    old_row: &BTreeMap<String, TypedValue>,
    set_values: &BTreeMap<String, TypedValue>,
    returned: &[SqliteReturnedUpdateRow],
    excluded: &std::collections::HashSet<String>,
    rewrites_key: bool,
) -> Option<TableChange> {
    let projection = old_row.iter()
        .filter(|(name, _)| !excluded.contains(&name.to_ascii_lowercase()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let mut class = returned.iter().filter(|row| row.projection.as_ref() == Some(&projection));
    let paired = class.next();
    let key = if rewrites_key {
        paired.or_else(|| returned.first()).and_then(|row| row.key)
    } else {
        old_key
    }?;
    let values = paired.and_then(|row| row.values.as_ref())
        .filter(|values| class.all(|row| row.values.as_ref() == Some(*values)))
        .cloned();
    Some(TableChange {
        table: table.to_string(),
        event: StorageEvent::Update,
        row_key: Some(key),
        values,
        hlc: None,
        origin: ChangeOrigin::Local,
        changed_columns: Some(set_values.keys()
            .filter(|column| old_row.get(*column) != set_values.get(*column))
            .cloned()
            .collect()),
    })
}
