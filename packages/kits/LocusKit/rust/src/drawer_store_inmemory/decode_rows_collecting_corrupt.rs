use super::*;

pub(super) fn decode_rows_collecting_corrupt(rows: &[StorageRow]) -> Result<(Vec<Drawer>, Vec<String>), LocusKitError> {
    let mut drawers = Vec::with_capacity(rows.len());
    let mut corrupt_ids = Vec::new();
    for row in rows {
        match drawer_from_row(row) {
            Ok(drawer) => drawers.push(drawer),
            Err(LocusKitError::CorruptStoredValue { .. }) => corrupt_ids.extend(storage_id_text(row.get("id"))),
            Err(other) => return Err(other),
        }
    }
    Ok((drawers, corrupt_ids))
}
