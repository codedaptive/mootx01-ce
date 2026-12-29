use super::*;

/// Re-derives the access fields of the source's facts from the source row as
/// `rows` holds it now, appending each event to `audit`. Run inside the
/// transaction that wrote the source, so the source write and the cascade
/// commit together. `stamp` supplies one HLC per event.
///
/// `prior_source` is the source's adjective bitmap before the write. When the
/// write tightens its access ([`tightens`]), or `prior_source` is `None` (the
/// prior is unknown: a drawer that lands after its facts, or a held row whose
/// stored bitmap cannot be read), the source's accepted facts are in scope:
/// each one whose source is stricter on some field is demoted ([`DEMOTION_VERB`]
/// event) and then takes the stricter of its own access and the source's on
/// each field ([`stricter`]), never a wholesale copy. An accepted fact its
/// source is nowhere stricter than is left as it is.
///
/// `merge` files each fact from its stored bitmap and the source's, and each
/// field is then raised to the fact's filed-access floor ([`floor`], an
/// unrecorded one read against `prior_source`, or the source now when that is
/// `None`). `landing` is set when the drawer lands after facts filed elsewhere:
/// an unrecorded floor is then read from the fact as the arrival rule would
/// file it ([`arrived`], which takes the held trust), so a fact sent no floor
/// records the same floor, trust included, whether it arrived before its drawer
/// or after it (with a recorded sender floor and a receiver holding an older
/// drawer, the drawer-first order also joins the fields stricter than that
/// drawer):
/// [`regraded`], which takes the source's access fields, for a re-grade of a
/// drawer this device holds (the local re-grade, and a peer's re-grade of a
/// held drawer, as the origin applied it); [`arrived`] when a drawer lands
/// after facts filed elsewhere (the tighten-only merge); [`stricter`] for the
/// upgrade repair ([`backfill_lax`]).
#[allow(clippy::too_many_arguments)]
pub fn apply(
    source_id: &str,
    prior_source: Option<i64>,
    rows: &dyn RowStore,
    audit: &dyn AuditLog,
    estate_uuid: uuid::Uuid,
    actor: &str,
    merge: fn(i64, i64) -> i64,
    landing: bool,
    stamp: &mut dyn FnMut() -> StorageResult<HLC>,
) -> StorageResult<Outcome> {
    let Some(source) = source_row(source_id, rows)? else { return Ok(Outcome::default()) };
    let source_adjective = bits(source.get("adjectiveBitmap"));
    let including_accepted = prior_source.map_or(true, |prior| tightens(prior, source_adjective));
    let reason = demotion_reason(source_id, prior_source, source_adjective);
    let mut outcome = Outcome::default();
    for row in covered_facts(source_id, rows, including_accepted)? {
        let (written, held_up) = write(&row, &source, source_id, prior_source, landing, None, "", merge, &reason, rows,
            audit, estate_uuid, actor, stamp)?;
        if held_up { outcome.held_up += 1; }
        match written {
            FactWrite::Unchanged => {}
            FactWrite::Regraded => outcome.regraded += 1,
            FactWrite::Demoted => {
                outcome.regraded += 1;
                outcome.demoted += 1;
            }
        }
    }
    Ok(outcome)
}
