use super::*;

/// Outbound column projection.
///
/// Strips `excluded_columns` from `change.values` before the change enters the
/// outbox. Returns `None` (storm kill) when the change is an update and every
/// changed column was excluded, so there is nothing sync-meaningful to ship:
/// when the backend reports `changed_columns`, every one of them is excluded
/// (the precision path: an update's values carry the whole merged row, so the
/// strip alone would still ship the unchanged columns); otherwise, after
/// stripping, only the primary key remains. Deletes are not affected: the
/// tombstone always propagates.
pub(super) fn outbound_strip_change(
    mut change: TableChange,
    excluded: &HashSet<String>,
    pk_column: &str,
) -> Option<TableChange> {
    if excluded.is_empty() {
        return Some(change);
    }
    if change.event == StorageEvent::Update
        && change.changed_columns.as_ref().is_some_and(|changed| changed.iter().all(|column| excluded.contains(column))) {
        return None; // storm kill: only excluded columns changed
    }
    let Some(raw_values) = change.values.take() else {
        // Delete: no values to strip; tombstone must propagate.
        return Some(change);
    };
    let stripped: BTreeMap<String, TypedValue> = raw_values
        .into_iter()
        .filter(|(k, _)| !excluded.contains(k))
        .collect();

    // Storm kill: after stripping, if only the PK remains (or nothing at all),
    // every changed column was excluded. Nothing meaningful to sync for an update.
    // Deletes are handled above (values is None → returned early).
    if change.event == StorageEvent::Update {
        let has_non_pk = stripped.keys().any(|k| k != pk_column);
        if !has_non_pk {
            return None; // storm kill
        }
    }
    change.values = Some(stripped);
    Some(change)
}
