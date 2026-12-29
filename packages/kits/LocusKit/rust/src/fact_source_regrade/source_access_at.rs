use super::*;

/// Whether `event` is one of GeniusLocusKit's observability events
/// ([`SYNTHETIC_AUDIT_ACTORS`] and [`SYNTHETIC_AUDIT_VERBS`]).
fn is_synthetic(event: &audit_log::AuditEvent) -> bool {
    SYNTHETIC_AUDIT_ACTORS.contains(&event.actor.as_str()) && SYNTHETIC_AUDIT_VERBS.contains(&event.verb.as_str())
}

/// The access fields (bits 6-23, every other bit clear) a drawer held at
/// `filed_ms`, read from `trail` (GeniusLocusKit's observability events,
/// [`SYNTHETIC_AUDIT_ACTORS`] with [`SYNTHETIC_AUDIT_VERBS`], skipped), its audit
/// events in HLC order (`AuditLog::events_for_row` of its row key), whose row
/// holds `today` now.
///
/// **The trail must replay to the row.** The walk replays the whole trail:
/// each event after the first must start from the access the walk holds (its
/// before-adjective's access fields equal it, or, with no before-bitmap, its
/// after-adjective's do), and the last event must leave the access `today`
/// holds. Any break returns `None`, and the caller reads the source today. A
/// single stray or planted event that does not chain with the real ones is
/// refused this way. A consistent forged chain is not: the trail carries no
/// proof of origin, so this reading trusts the estate's audit log as its
/// history. Audit events reach it only from this estate's own writers and from
/// replication or hydration of the same estate, which copies `kg_facts` rows as
/// stored too; no peer sync path (the inbound seam, ConvergenceKit) delivers
/// audit events.
///
/// **The access at filing**, on an unbroken chain:
/// - the access after the last event at or before that instant. An event
///   stamped in the same millisecond counts as before: a batch capture seeds
///   its stamp from the drawer's `filedAt`, which its facts share;
/// - with no event that early, the first event's after-adjective when it has
///   no before-bitmap (a capture stamped after the filing by a clock running
///   ahead); the chain checks that value against the next event and the row.
///   When the first event has a before-bitmap (a drawer whose capture wrote no
///   capture event), `None`: nothing checks where the trail starts, so its
///   before-value is never read.
///
/// `None` when the trail is empty. An event is at or before the instant when its
/// HLC physical time (milliseconds) is; the trail is in HLC order, physical time
/// first. A replicated event of the same estate stamped by a clock running behind
/// can read as before the filing; the error is bounded by the skew. The value is
/// read as the access-field repair maps the row
/// ([`crate::access_field_repair::declared`]): an undeclared value maps up to the
/// next stricter declared one, and secret with public reads private. The repair's
/// own `repairAccessField` events are in the trail, so the chain ends at the
/// repaired row.
pub fn source_access_at(trail: &[audit_log::AuditEvent], filed_ms: i64, today: i64) -> Option<i64> {
    let mut running: Option<i64> = None;
    let mut at_filing: Option<i64> = None;
    for event in trail.iter().filter(|event| !is_synthetic(event)) {
        let after = event.after_adjective & ACCESS_MASK;
        let start = event.before_adjective.map(|before| before & ACCESS_MASK);
        if let Some(held) = running {
            // A later event must start where the walk stands.
            if start.unwrap_or(after) != held { return None; }
        }
        if at_filing.is_none() && event.hlc.physical_time > filed_ms {
            // With no event at or before the filing, only a capture-shaped
            // first event (no before) is read: its after is checked by the
            // chain, a before-value would not be.
            match (running, start) {
                (Some(held), _) => at_filing = Some(held),
                (None, None) => at_filing = Some(after),
                (None, Some(_)) => return None,
            }
        }
        running = Some(after);
    }
    if running? != today & ACCESS_MASK { return None; }
    at_filing.or(running).map(|bits| crate::access_field_repair::declared(bits) & ACCESS_MASK)
}
