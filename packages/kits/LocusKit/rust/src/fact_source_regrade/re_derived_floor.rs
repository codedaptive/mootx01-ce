use super::*;

/// A fact row's `filedAt` in epoch milliseconds: the typed timestamp the SQLite
/// reader returns, an integer millisecond value, or stored ISO-8601 text; `None`
/// when it holds none of them.
fn filed_ms(fact: &StorageRow) -> Option<i64> {
    match fact.get("filedAt") {
        Some(TypedValue::Timestamp(ms)) | Some(TypedValue::Int(ms)) => Some(*ms),
        Some(TypedValue::Text(text)) => persistence_kit::timestamp::parse_iso8601(text),
        _ => None,
    }
}

/// The floor the repair writes for `fact` ([`backfill_lax`]), `trail` its
/// source's audit events:
/// - a floor carrying bit 36 ([`KGFact::ACCESS_FLOOR_PER_FIELD_FLAG`]) returns `None`
///   and is never re-derived. This includes a stored whole floor conservatively
///   marked while its source was empty or absent, even if a source is now held.
///   A later upgrade therefore cannot clear a retained field, including one
///   its source has since tightened to meet;
/// - a contested fact whose audit history holds a [`DEMOTION_VERB`] event: its
///   floor is the access it held while accepted (LOCUSKIT_SPEC §
///   FACT_SOURCE_REGRADE, Upgrade), so a whole
///   recorded floor is kept and marked, and an unrecorded one (a demoted fact
///   with no floor recorded) is its whole access, the stricter of its accepted
///   access and its source's;
/// - any other floor: the fields the fact's filed access holds stricter than its
///   source at filing time ([`source_access_at`], or the source today when the
///   trail does not give the source's access at filing; LOCUSKIT_SPEC §
///   FACT_SOURCE_REGRADE, Upgrade). The filed
///   access is the recorded whole floor, or, unrecorded, the fact's own access.
///   A whole floor is always replaced; an unrecorded floor is written only when
///   it differs from the fields the fact holds stricter than its source today,
///   which is how the write reads it otherwise, so a fact equal to its source is
///   not written. On a floor read at filing, the fields it clears from the floor
///   read against the source today are returned ([`trail_cleared_fields`];
///   LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
///
/// Only a contested fact's audit history is read for a demotion: a demotion
/// always files contested, and no writer moves a fact out of contested.
pub(super) fn re_derived_floor(fact: &StorageRow, source: &StorageRow, trail: &[audit_log::AuditEvent], audit: &dyn AuditLog)
    -> StorageResult<DerivedFloor> {
    let operational = bits(fact.get("operationalBitmap"));
    if operational & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG != 0 {
        return Ok(DerivedFloor { floor: None, fell_back: false, cleared: Vec::new() });
    }
    let adjective = bits(fact.get("adjectiveBitmap"));
    let recorded = KGFact::access_floor_of(operational);
    let demoted = adjective & STATE_FIELD == RowState::Contested as i64 && {
        let row_key = row_key_derivation::deterministic_row_key(&text(fact.get("id")));
        audit.events_for_row(row_key)?.iter().any(|event| event.verb == DEMOTION_VERB)
    };
    if demoted {
        let whole = recorded.unwrap_or(adjective & ACCESS_MASK);
        return Ok(DerivedFloor { floor: Some(without_i22(whole)), fell_back: false, cleared: Vec::new() });
    }
    let today = bits(source.get("adjectiveBitmap"));
    let at_filing = filed_ms(fact).and_then(|ms| source_access_at(trail, ms, today));
    let fell_back = at_filing.is_none();
    let filed = recorded.map(without_i22).unwrap_or(adjective);
    let floor = without_i22(stricter_fields(filed, at_filing.unwrap_or(today)));
    // The fields the trail cleared: floored when read against the source today,
    // not when read at filing. A floor read today clears nothing.
    let cleared = if fell_back { Vec::new() } else { trail_cleared_fields(without_i22(stricter_fields(filed, today)), floor) };
    let floor = match recorded {
        Some(_) => Some(floor),
        None if floor != without_i22(stricter_fields(adjective, today)) => Some(floor),
        None => None,
    };
    Ok(DerivedFloor { floor, fell_back, cleared })
}
