// One function of 159 lines with its doc comment; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

/// Re-grades one stored fact against its source row: an active, pending or
/// contested fact takes the stricter of `merge` and its filed-access floor
/// ([`floor`], an unrecorded one read against `prior_source`, or the source now
/// when that is `None`) on each field; an accepted one takes [`stricter`],
/// contested. No write when that leaves it equal and its floor needs no write
/// (below); otherwise one row update, with a demotion event first for an
/// accepted fact and then the re-grade event, each with its own stamp. The
/// write records the floor in operational bits 17-36 ([`recording_floor`]) when
/// it was not recorded yet: the fields the fact held stricter than its source
/// before this write, which no earlier write moved, so they are the fields it
/// was filed stricter than its source. A demoted fact's floor becomes the
/// stricter of that floor and the access it held while accepted, on every field
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted), recorded by the
/// demotion event. A non-accepted write without `floor_override` records a
/// stored floor as [`floor`] reads it through [`without_i22`]; a demotion
/// records the stricter of that floor and the accepted access. Both set bit
/// 36 (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor; S-289).
///
/// A fact whose access is left equal is still written when its floor alone
/// needs recording: an unrecorded floor holding a field (it would otherwise be
/// read against a later source), or `floor_override`, the upgrade repair's
/// floor derived against the source at filing time ([`backfill_lax`]), which
/// replaces the stored floor, or records one where none was, when it differs
/// from the stored operational bits. That event's reason is
/// [`floor_recorded_reason`]; the re-grade event's reason ends with `note`
/// (empty, the repair's [`FLOOR_READ_TODAY_NOTE`], or its
/// [`trail_cleared_note`]). The returned flag says whether the floor stopped a
/// relaxation of this fact ([`floor_held`]), written or not.
#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    row: &StorageRow,
    source: &StorageRow,
    source_id: &str,
    prior_source: Option<i64>,
    landing: bool,
    floor_override: Option<i64>,
    note: &str,
    merge: fn(i64, i64) -> i64,
    reason: &str,
    rows: &dyn RowStore,
    audit: &dyn AuditLog,
    estate_uuid: uuid::Uuid,
    actor: &str,
    stamp: &mut dyn FnMut() -> StorageResult<HLC>,
) -> StorageResult<(FactWrite, bool)> {
    let id = text(row.get("id"));
    let prior = bits(row.get("adjectiveBitmap"));
    let operational = bits(row.get("operationalBitmap"));
    let accepted = is_accepted(prior);
    let source_adjective = bits(source.get("adjectiveBitmap"));
    let read_from = if landing { arrived(prior, source_adjective) } else { prior };
    let filed_floor = floor_override
        .unwrap_or_else(|| floor(operational, read_from, Some(prior_source.unwrap_or(source_adjective))));
    // An accepted fact takes the stricter of its own access and the source's on
    // each field, never `merge`'s copy: it moves only when the source is
    // stricter somewhere, and nothing about it widens. Any other fact takes
    // `merge`, raised to its floor on each field, so a relaxed source lowers it
    // to the source's access except on its floored fields (LOCUSKIT_SPEC §
    // FACT_SOURCE_REGRADE, Floor), and a tightened one still reaches it.
    let merged_by_source = merge(prior, source_adjective);
    let merged = if accepted {
        stricter(prior, source_adjective)
    } else {
        stricter(merged_by_source, filed_floor)
    };
    let held_up = !accepted && floor_held(prior, merged_by_source, merged);
    let floored = recording_floor(operational, if accepted { stricter(filed_floor, prior) } else { filed_floor });
    // A floor alone is written in two cases. The repair's floor
    // (`floor_override`, derived against the source at filing time) is written
    // when it differs from the stored one or none is stored. An
    // unrecorded floor holding a field is recorded now, whatever the access
    // does: it is read against the source before this write, and a later write
    // would read it against this write's source instead, so a fact filed secret
    // under a normal source, left equal by a tightening to secret, would lose its
    // floor on the relaxation that follows.
    let records_floor = !accepted && floored != operational
        && (floor_override.is_some()
            || (KGFact::access_floor_of(operational).is_none() && filed_floor != LAXEST_ACCESS));
    if merged == prior && !records_floor {
        return Ok((FactWrite::Unchanged, held_up));
    }
    let provenance = bits(row.get("provenanceBitmap"));
    let refused = |detail: String| StorageError::ConstraintViolation {
        detail: format!("{REFUSAL_PREFIX}{id}: {detail}"),
    };
    let rejected = |error: RowStateError| refused(error.to_string());
    // The written row of a demotion passes the table check here; the demotion
    // event's bitmaps (state moved, access as it was) pass it in the gate
    // ([`demotion_event`]).
    let after = if accepted { demoted(merged, floored, provenance).map_err(rejected)? } else { merged };
    // No route reaches an undeclared state today: `covers` admits only states
    // 0-3, and `regraded` keeps the fact's state bits. The refusal is still
    // here so that an undeclared state is refused, never read as active.
    declared_state(after)
        .ok_or(RowStateError::ViolatesInvariant("undeclared state raw"))
        .map_err(rejected)?;
    let anchor = LatticeAnchor::udc_qid(&text(source.get("udcCode")), &text(source.get("wikidataQID")));
    let mut before = (prior, operational);
    if accepted {
        // The demotion moves the state field and records the floor.
        let contested = (prior & !STATE_FIELD) | RowState::Contested as i64;
        // Drawn outside the wrap below, so a clock refusal reaches the caller as is.
        let demotion_stamp = stamp()?;
        let demotion = demotion_event(estate_uuid, &id, demotion_stamp, (prior, operational, provenance),
            (contested, floored, provenance), anchor, actor, reason.to_string())
            .map_err(|error| match error {
                StorageError::ConstraintViolation { detail } =>
                    StorageError::ConstraintViolation { detail: format!("{REFUSAL_PREFIX}{id}: {detail}") },
                other => other,
            })?;
        audit.append(demotion)?;
        before = (contested, floored);
    }
    let event_reason = if after == prior { floor_recorded_reason(source_id) } else { format!("access re-derived from source {source_id}") };
    let event_reason = format!("{event_reason}{note}");
    let before = (before.0, before.1, provenance);
    let after_bitmaps = (after, floored, provenance);
    let vocabulary = demotion_vocabulary()
        .map_err(|error| refused(format!("the re-grade vocabulary does not freeze: {error:?}")))?;
    let column = |bits: (i64, i64, i64), slot: &FieldSlot| match slot.column {
        GateColumn::Adjective => bits.0,
        GateColumn::Operational => bits.1,
        GateColumn::Provenance => bits.2,
    };
    // The gate preserves unaddressed bits. Require its result to equal the row
    // being stored so a change outside the vocabulary cannot bypass admission.
    let writes: Vec<FieldWrite> = audit_gate::basis().into_iter().chain([access_floor_slot()])
        .filter_map(|slot| {
            let value = bit_field::extract_field(column(after_bitmaps, &slot), slot.shift, slot.width);
            (value != bit_field::extract_field(column(before, &slot), slot.shift, slot.width))
                .then_some(FieldWrite { slot, value })
        })
        .collect();
    let row_key = row_key_derivation::deterministic_row_key(&id);
    let event_stamp = stamp()?;
    let event = audit_gate::admit(estate_uuid.as_u128(), substrate_lib::verbs::RowId(row_key.as_u128()),
        substrate_lib::verbs::NounType::KGFact, RowVerb::Mutate,
        Some(BitmapFields { adjective: before.0 as u64, operational: before.1 as u64, provenance: before.2 as u64 }),
        Some(anchor), &writes, anchor, &vocabulary, event_stamp, actor, Some(VERB), Some(event_reason))
        .map_err(|violation| match violation {
            audit_gate::GateViolation::BasisViolation(error) => rejected(error),
            other => refused(format!("the write gate refuses {}", refusal_kind(&other))),
        })?;
    if event.after_bitmaps != after_bitmaps {
        return Err(refused("it changes bits the write gate does not declare".to_string()));
    }
    let event = pk_audit_event_from(&event);
    let mut values = BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(after))]);
    if floored != operational {
        values.insert("operationalBitmap".to_string(), TypedValue::Bitmap(floored));
    }
    rows.update(
        "kg_facts",
        values,
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.clone())),
    )?;
    audit.append(event)?;
    Ok((if accepted { FactWrite::Demoted } else { FactWrite::Regraded }, held_up))
}
