use super::*;

/// Tables whose values-less updates are read back before outbound delivery.
const CEILING_SCOPED_TABLES: &[&str] = &[
    "drawers", "tunnels", "kg_facts", "proposals", "associations", "learned_references",
];

pub(super) fn filter_change(change: TableChange, rows: &dyn RowStore, ceiling: &AtomicI64) -> Option<TableChange> {
    let above = match outbound_above_ceiling(&change, rows, ceiling) {
        Ok(above) => above,
        Err(error) => {
            eprintln!("[LocusKit] outbound ceiling read failed for {}; the change is withheld, not retracted: {}",
                change.table, read_error_kind(&error));
            return None;
        }
    };
    if !above {
        return Some(change);
    }
    match (change.event, change.row_key) {
        (StorageEvent::Update, Some(key)) => Some(tombstone(&change.table, key)),
        _ => None,
    }
}

fn outbound_above_ceiling(change: &TableChange, rows: &dyn RowStore, ceiling: &AtomicI64) -> StorageResult<bool> {
    if let Some(values) = &change.values {
        return Ok(exceeds_ceiling(values, AdjectiveSensitivity::from_raw(ceiling.load(Ordering::Acquire))));
    }
    let key = match (change.event, change.row_key) {
        (StorageEvent::Update, Some(key)) if CEILING_SCOPED_TABLES.contains(&change.table.as_str()) => key,
        _ => return Ok(false),
    };
    // Match both stored spellings through the shared id lookup:
    // either case twin may carry the stricter bitmap.
    let predicate = crate::id_binding::id_eq(Column::new(&change.table, "id"), &key);
    let held = rows.query(&change.table, Some(&predicate), &[], None, None)?;
    let ceiling = AdjectiveSensitivity::from_raw(ceiling.load(Ordering::Acquire));
    Ok(held.iter().any(|row| exceeds_ceiling(&row.values, ceiling)))
}
