use super::*;

pub fn backfill_lax(storage: &dyn Storage, now_ms: i64) -> Result<LaxRepair, crate::error::LocusKitError> {
    crate::schema::open_current(storage, false)?;
    let mut outcome = LaxRepair::default();
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        outcome = LaxRepair::default();
        let rows = txn.row_store();
        let audit = txn.audit_log();
        let (estate_uuid, raw) = estate_identity(rows.as_ref())?;
        let mut trails: BTreeMap<String, Vec<audit_log::AuditEvent>> = BTreeMap::new();
        let facts = rows.query("kg_facts", None,
            &[OrderClause::new(Column::new("kg_facts", "id"), OrderDirection::Ascending)], None, None)?;
        for fact in facts.into_iter().filter(|row| covers(bits(row.get("adjectiveBitmap")))) {
            let source_id = crate::id_binding::storage_id_text(fact.get("sourceDrawerID")).unwrap_or_default();
            let source = if source_id.is_empty() { None } else { source_row(&source_id, rows.as_ref())? };
            let Some(source) = source else {
                if mark_whole_floor_without_source(&fact, &source_id, rows.as_ref(), audit.as_ref(),
                    estate_uuid, &mut || crate::estate_stamp::estate_stamp(&raw, now_ms))? {
                    outcome.regraded += 1;
                }
                continue;
            };
            let source_key = crate::id_binding::id_key(&source_id);
            if !trails.contains_key(&source_key) {
                let trail = audit.events_for_row(row_key_derivation::deterministic_row_key(&source_id))?;
                trails.insert(source_key.clone(), trail);
            }
            let derived = re_derived_floor(&fact, &source, &trails[&source_key], audit.as_ref())?;
            let note = if derived.fell_back {
                FLOOR_READ_TODAY_NOTE.to_string()
            } else if !derived.cleared.is_empty() {
                trail_cleared_note(&derived.cleared)
            } else {
                String::new()
            };
            if write(&fact, &source, &source_id, None, false, derived.floor, &note, stricter, "", rows.as_ref(), audit.as_ref(),
                estate_uuid, UPGRADE_ACTOR, &mut || crate::estate_stamp::estate_stamp(&raw, now_ms))?.0 == FactWrite::Regraded {
                outcome.regraded += 1;
                if derived.fell_back { outcome.fell_back += 1; }
                if !derived.cleared.is_empty() {
                    outcome.trail_cleared += 1;
                    outcome.trail_cleared_fields += derived.cleared.len();
                }
            }
        }
        Ok(())
    }).map_err(crate::error::LocusKitError::Storage)?;
    Ok(outcome)
}
