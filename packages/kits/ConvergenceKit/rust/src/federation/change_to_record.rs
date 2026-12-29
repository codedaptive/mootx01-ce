use super::*;

/// Map an observed `TableChange` to a `SyncRecord` for the outbox.
///
/// Returns `None` for a change with no `row_key`: a sync record is keyed by
/// its primary-key UUID, so a keyless change cannot be replicated and is
/// dropped.
///
/// HLC selection: if the observation already carries the HLC that ordered the
/// write, reuse it; otherwise mint a monotonic one through the shared generator.
/// `send` advances the logical counter so two HLC-less changes in the same
/// instant do not collide on an identical timestamp.
///
/// Also returns `None` when the generator refuses the mint (its counter is
/// exhausted): the change is withheld, not retracted, and one line naming the
/// table, never row values, is logged; no stamp is invented (R-295).
pub(super) fn change_to_record(
    change: TableChange,
    schema_version: i32,
    kit_id: &str,
    hlc_generator: &Arc<Mutex<HLCGenerator>>,
    conflict_policy: ConflictPolicy,
) -> Option<SyncRecord> {
    let row_key = change.row_key?;
    let hlc = match change.hlc {
        Some(h) => h,
        None => match hlc_generator.lock().unwrap().send(now_millis()) {
            Ok(h) => h,
            Err(e) => {
                let line = format!(
                    "[federation] observer: HLC refused for {}; the change is withheld, not retracted: {e}",
                    change.table
                );
                #[cfg(test)]
                OBSERVER_LOG_LINES.lock().unwrap().push(line.clone());
                eprintln!("{line}");
                return None;
            }
        },
    };
    let event = SyncEventKind::from(change.event);
    // Tombstone flag: set sync_deleted = Some(true) for delete events so the
    // receiver applies the tombstone path (LWW gate + _fed_sync_meta persistence).
    let sync_deleted = if event == SyncEventKind::Delete { Some(true) } else { None };

    // Keep the supplied body, if any; stamp only present changed columns when
    // known, otherwise every present column. A known empty change set keeps an empty map.
    let column_hlcs: Option<ColumnHLCMap> =
        if conflict_policy == ConflictPolicy::FieldLevelLWW && event != SyncEventKind::Delete {
            let raw = change.values.as_ref();
            if let Some(raw_values) = raw {
                let mut entries = std::collections::BTreeMap::new();
                for key in raw_values.keys().filter(|key| {
                    change.changed_columns.as_ref().map_or(true, |changed| changed.contains(*key))
                }) {
                    entries.insert(key.clone(), PackedHLC::from(hlc));
                }
                Some(ColumnHLCMap { entries })
            } else {
                None
            }
        } else {
            None
        };

    let values = change.values.map(SyncValueMap::from_typed);
    let mut record = SyncRecord::new(
        change.table,
        event,
        row_key,
        values,
        hlc,
        schema_version,
        kit_id,
    );
    record.sync_deleted = sync_deleted;
    record.column_hlcs = column_hlcs;
    Some(record)
}
