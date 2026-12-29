use super::*;

/// Refuse a peer's erase when any drawer `predicate` matches on `rows` was ever
/// accepted (LOCUSKIT_SPEC § S-3): its state is accepted now, operational bit 31
/// is set, or `audit` (this device's, which does not sync) holds an event whose
/// before or after state is accepted. A row already gone here (state tombstoned,
/// or `tombstonedAt` set) is skipped, as the local expunge skips a tombstoned
/// target: its content is gone. On the write path R-7 has already refused a drawer
/// gone here ([`refuse_write_to_erased`] reads the same spellings first), so the
/// skip decides a tombstone (`delete_sync`). Every match is read (no limit),
/// because the predicate names the key in more than one form. The audit trail is
/// read for any id `Uuid::parse_str` accepts, the parse the local store's
/// `require_uuid` uses, so the seam and the local expunge read the same trail.
pub(super) fn refuse_erase_of_ever_accepted(predicate: &StoragePredicate, rows: &dyn RowStore, audit: &dyn AuditLog)
    -> StorageResult<()> {
    for row in rows.query("drawers", Some(predicate), &[], None, None)? {
        if gone_here(&row.values) { continue; }
        let adjective = adjective(&row.values).unwrap_or(0);
        let operational = bits(row.values.get("operationalBitmap")).unwrap_or(0);
        let row_id = match row.values.get("id") {
            Some(TypedValue::Text(text)) => uuid::Uuid::parse_str(text).ok(),
            Some(TypedValue::Uuid(uuid)) => Some(*uuid),
            _ => None,
        };
        if crate::drawer_store_inmemory::was_ever_accepted_in(adjective, operational, row_id, audit)? {
            eprintln!("[locus_kit] inbound erase refused: the drawer was ever accepted (S-3)");
            return Err(StorageError::ConstraintViolation { detail: EVER_ACCEPTED_ERASE_REFUSAL.to_string() });
        }
    }
    Ok(())
}
