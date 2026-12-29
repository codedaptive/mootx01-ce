use super::*;

/// Marks a covered fact's stored whole floor in the upgrade when no source can
/// be read. The slot write includes the full payload: admission must not clear
/// or interpret floor fields, even if their stored raws are undeclared.
pub(super) fn mark_whole_floor_without_source(fact: &StorageRow, source_id: &str, rows: &dyn RowStore,
    audit: &dyn AuditLog, estate_uuid: uuid::Uuid, stamp: &mut dyn FnMut() -> StorageResult<HLC>) -> StorageResult<bool> {
    let operational = bits(fact.get("operationalBitmap"));
    if operational & KGFact::ACCESS_FLOOR_RECORDED_FLAG == 0
        || operational & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG != 0 {
        return Ok(false);
    }
    let id = text(fact.get("id"));
    let adjective = bits(fact.get("adjectiveBitmap"));
    let provenance = bits(fact.get("provenanceBitmap"));
    let marked = operational | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG;
    let refused = |detail: String| StorageError::ConstraintViolation {
        detail: format!("{REFUSAL_PREFIX}{id}: {detail}"),
    };
    let vocabulary = demotion_vocabulary()
        .map_err(|error| refused(format!("the re-grade vocabulary does not freeze: {error:?}")))?;
    let slot = access_floor_slot();
    let writes = [FieldWrite {
        value: bit_field::extract_field(marked, slot.shift, slot.width),
        slot,
    }];
    let anchor = LatticeAnchor::udc_qid("", "");
    let row_key = row_key_derivation::deterministic_row_key(&id);
    let reason = format!("stored whole access floor marked per field without a source (sourceDrawerID: {source_id})");
    let event = audit_gate::admit(estate_uuid.as_u128(), substrate_lib::verbs::RowId(row_key.as_u128()),
        substrate_lib::verbs::NounType::KGFact, RowVerb::Mutate,
        Some(BitmapFields { adjective: adjective as u64, operational: operational as u64, provenance: provenance as u64 }),
        Some(anchor), &writes, anchor, &vocabulary, stamp()?, UPGRADE_ACTOR, Some(VERB), Some(reason))
        .map_err(|violation| match violation {
            audit_gate::GateViolation::BasisViolation(error) => refused(error.to_string()),
            other => refused(format!("the write gate refuses {}", refusal_kind(&other))),
        })?;
    // Require exact admission of the stored bitmaps plus the marker before the
    // row or audit is written; both writes share backfill_lax's transaction.
    if event.after_bitmaps != (adjective, marked, provenance) {
        return Err(refused("it changes bits the write gate does not declare".to_string()));
    }
    rows.update("kg_facts", BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(marked))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id)))?;
    audit.append(pk_audit_event_from(&event))?;
    Ok(true)
}
