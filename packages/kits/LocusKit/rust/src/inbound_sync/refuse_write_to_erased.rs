use super::*;

/// Refuse a sync-tagged write to a drawer this device erased (ruling R-7):
/// any of `ids` (every spelling of the sent id, [`drawer_id_spellings`]) is in
/// `erasure_ledger`, which the local expunge writes with the stored row's id;
/// or any local drawers row matching `ids` is
/// [`gone_here`]. Every matching row is read (no limit), because the id is
/// named in more than one form. Read on `rows`, the store of the transaction
/// the write runs in, so nothing commits between the check and the write. The
/// refusal names neither the id nor any content.
///
/// `ledger_present` is the base's `table_exists` answer for `erasure_ledger`,
/// asked before that transaction opened (module doc). A base whose schema
/// declares no ledger (the seam wraps any base) has no ledger query issued and
/// no drawer reads as ledgered; the tombstone check still runs. With the table
/// present, any query error propagates, whatever its text (settled rule S-205),
/// so the write is refused rather than admitted unchecked. The same holds on
/// every backend.
pub(super) fn refuse_write_to_erased(ids: &[TypedValue], rows: &dyn RowStore, ledger_present: bool) -> StorageResult<()> {
    let ledger_column = Column::new(ERASURE_LEDGER, "drawer_id");
    let texts: Option<Vec<&str>> = ids.iter()
        .map(|id| match id { TypedValue::Text(text) => Some(text.as_str()), _ => None })
        .collect();
    let ledger_key = match texts {
        Some(texts) => crate::id_binding::text_id_in(ledger_column, &texts),
        // A drawer id of another type is not id text: it is matched as sent, as the Swift port does.
        None => StoragePredicate::In(ledger_column, ids.to_vec()),
    };
    let ledgered = ledger_present && !rows.query(ERASURE_LEDGER, Some(&ledger_key), &[], Some(1), None)?.is_empty();
    let column = Column::new("drawers", "id");
    // ids is the shared spelling list from drawer_id_spellings, not a stored-row key.
    let erased = ledgered || rows
        .query("drawers", Some(&StoragePredicate::In(column, ids.to_vec())), &[], None, None)?
        .iter()
        .any(|row| gone_here(&row.values));
    if erased {
        eprintln!("[locus_kit] inbound write refused: the drawer was erased on this device (R-7)");
        return Err(StorageError::ConstraintViolation { detail: ERASED_DRAWER_WRITE_REFUSAL.to_string() });
    }
    Ok(())
}
