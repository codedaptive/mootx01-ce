use persistence_kit::{Column, IsolationLevel, OrderClause, OrderDirection, Storage};

use super::{bits, demotion_reason, estate_identity, is_accepted, regraded, source_row, write, FactWrite, UPGRADE_ACTOR};

pub fn backfill_accepted(storage: &dyn Storage, now_ms: i64) -> Result<usize, crate::error::LocusKitError> {
    crate::schema::open_current(storage, false)?;
    let mut demoted_count = 0usize;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        demoted_count = 0;
        let rows = txn.row_store();
        let audit = txn.audit_log();
        let (estate_uuid, raw) = estate_identity(rows.as_ref())?;
        let facts = rows.query("kg_facts", None,
            &[OrderClause::new(Column::new("kg_facts", "id"), OrderDirection::Ascending)], None, None)?;
        for fact in facts.into_iter().filter(|row| is_accepted(bits(row.get("adjectiveBitmap")))) {
            let source_id = crate::id_binding::storage_id_text(fact.get("sourceDrawerID")).unwrap_or_default();
            if source_id.is_empty() { continue; }
            let Some(source) = source_row(&source_id, rows.as_ref())? else { continue };
            let reason = demotion_reason(&source_id, None, 0);
            if write(&fact, &source, &source_id, None, false, None, "", regraded, &reason, rows.as_ref(), audit.as_ref(),
                estate_uuid, UPGRADE_ACTOR, &mut || crate::estate_stamp::estate_stamp(&raw, now_ms))?.0 == FactWrite::Demoted {
                demoted_count += 1;
            }
        }
        Ok(())
    }).map_err(crate::error::LocusKitError::Storage)?;
    Ok(demoted_count)
}
