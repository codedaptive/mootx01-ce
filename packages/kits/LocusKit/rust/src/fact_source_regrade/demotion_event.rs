use super::*;

/// The demotion event of fact `fact_id`, admitted by the write gate
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts): `audit_gate::admit` on `Contest` from `before`, event name
/// [`DEMOTION_VERB`] and `reason` as given, so the floor repair
/// ([`re_derived_floor`]) still finds it by name. The writes are the slots of
/// [`demotion_vocabulary`] whose value differs between `before` and `after`:
/// the state always, the floor on a held fact, the access fields on an
/// arrival. The gate checks the `(Accepted, Contest)` edge, I-22 and each
/// written value (a sensitivity, exportability or trust raw off its scale is
/// refused), and the event it returns must carry exactly `after`, or the
/// demotion is refused: a change outside the declared slots is not written.
/// The event id is the gate's content id. A refusal names neither the fact nor
/// any bitmap value: on an arrival both come from the peer, and the seam's
/// refusals name no sent value; the held writer adds its own fact's id.
/// Public, as [`demoted`] is, so the crate's integration tests (a separate
/// crate) can pin its refusals; appending still needs the caller's `AuditLog`,
/// so it grants no write.
#[allow(clippy::too_many_arguments)]
pub fn demotion_event(estate_uuid: uuid::Uuid, fact_id: &str, hlc: HLC, before: (i64, i64, i64),
    after: (i64, i64, i64), anchor: LatticeAnchor, actor: &str, reason: String)
    -> StorageResult<audit_log::AuditEvent> {
    let refused = |detail: String| StorageError::ConstraintViolation { detail };
    let vocabulary = demotion_vocabulary()
        .map_err(|error| refused(format!("the demotion vocabulary does not freeze: {error:?}")))?;
    let column = |bits: (i64, i64, i64), slot: &FieldSlot| match slot.column {
        GateColumn::Adjective => bits.0,
        GateColumn::Operational => bits.1,
        GateColumn::Provenance => bits.2,
    };
    let writes: Vec<FieldWrite> = audit_gate::basis().into_iter().chain([access_floor_slot()])
        .filter_map(|slot| {
            let value = bit_field::extract_field(column(after, &slot), slot.shift, slot.width);
            (value != bit_field::extract_field(column(before, &slot), slot.shift, slot.width))
                .then_some(FieldWrite { slot, value })
        })
        .collect();
    let row_key = row_key_derivation::deterministic_row_key(fact_id);
    let event = audit_gate::admit(estate_uuid.as_u128(), substrate_lib::verbs::RowId(row_key.as_u128()),
        substrate_lib::verbs::NounType::KGFact, RowVerb::Contest,
        Some(BitmapFields { adjective: before.0 as u64, operational: before.1 as u64, provenance: before.2 as u64 }),
        Some(anchor), &writes, anchor, &vocabulary, hlc, actor, Some(DEMOTION_VERB), Some(reason))
        .map_err(|violation| refused(format!(
            "an accepted kg_facts row cannot be demoted: the write gate refuses {}", refusal_kind(&violation))))?;
    if event.after_bitmaps != after {
        return Err(refused(
            "an accepted kg_facts row cannot be demoted: it changes bits the write gate does not declare".to_string()));
    }
    Ok(pk_audit_event_from(&event))
}
