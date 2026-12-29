import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The actors of GeniusLocusKit's observability events: sensitivity
    /// reads under a grant (written on the drawer's own row key) and grant
    /// entries (written on the grant's id). Their bitmaps carry a payload, not
    /// the row's state, so `sourceAccess(at:trail:today:)` skips an event
    /// whose actor is one of these **and** whose verb is one of
    /// `syntheticAuditVerbs`: an owner or agent may carry one of these names,
    /// but only these writers use these verbs. A skipped event can only make
    /// the walk fall back to the source today; it never makes readable a value
    /// the chain does not check against the row. The writers are GeniusLocusKit
    /// `appendSensitivityAuditEntry` and the grant entries.
    static let syntheticAuditActors: Set<String> = ["sensitivity-audit", "grant-audit"]

    /// The verbs of those observability events (GeniusLocusKit
    /// `UnifiedAuditVerb` raw values).
    static let syntheticAuditVerbs: Set<String> = ["grantIssued", "grantRevoked", "sensitivityGrantIssued",
                                                   "sensitivityGrantDenied", "sensitivityGrantRevoked",
                                                   "sensitivityReadUnderGrant"]

    /// The access fields (bits 6-23, every other bit clear) a drawer held at
    /// `filedMillis`, read from `trail` (GeniusLocusKit's observability events,
    /// `syntheticAuditActors` with `syntheticAuditVerbs`, skipped), its audit
    /// events in HLC order (`AuditLog.eventsForRow` of its row key), whose row
    /// holds `today` now.
    ///
    /// **The trail must replay to the row.** The walk replays the whole
    /// trail: each event after the first must start from the access the walk
    /// holds (its before-adjective's access fields equal it, or, with no
    /// before-bitmaps, its after-adjective's do), and the last event must leave
    /// the access `today` holds. Any break returns nil, and the caller reads
    /// the source today. A single stray or planted event that does not chain
    /// with the real ones is refused this way. A consistent forged chain is
    /// not: the trail carries no proof of origin, so this reading trusts the
    /// estate's audit log as its history. Audit events reach it only from this
    /// estate's own writers and from replication or hydration of the same
    /// estate, which copies `kg_facts` rows as stored too; no peer sync path
    /// (the inbound seam, ConvergenceKit) delivers audit events.
    ///
    /// **The access at filing**, on an unbroken chain:
    /// - the access after the last event at or before that instant. An event
    ///   stamped in the same millisecond counts as before: a batch capture
    ///   seeds its stamp from the drawer's `filedAt`, which its facts share;
    /// - with no event that early, the first event's after-adjective when it
    ///   has no before-bitmaps (a capture stamped after the filing by a clock
    ///   running ahead); the chain checks that value against the next event and
    ///   the row. When the first event has before-bitmaps (a drawer whose
    ///   capture wrote no event), nil: nothing checks where the
    ///   trail starts, so its before-value is never read.
    ///
    /// nil when the trail is empty. An event is at or before the instant when
    /// its HLC physical time (milliseconds) is; the trail is in HLC order,
    /// physical time first. A replicated event of the same estate stamped by a
    /// clock running behind can read as before the filing; the error is bounded
    /// by the skew. The value is read as the access-field repair maps the row
    /// (`AccessFieldRepair.declared`): an undeclared value maps up to the next
    /// stricter declared one, and secret with public reads private. The
    /// repair's own `repairAccessField` events are in the trail, so the chain
    /// ends at the repaired row.
    static func sourceAccess(at filedMillis: Int64, trail: [AuditEvent], today: Int64) -> Int64? {
        var running: Int64?
        var atFiling: Int64?
        for event in trail where !(syntheticAuditActors.contains(event.actor) && syntheticAuditVerbs.contains(event.verb)) {
            let after = event.afterBitmaps.adjective & accessMask
            let start = event.beforeBitmaps.map { $0.adjective & accessMask }
            // A later event must start where the walk stands.
            if let held = running, (start ?? after) != held { return nil }
            if atFiling == nil, event.hlc.physicalTime > filedMillis {
                // With no event at or before the filing, only a capture-shaped
                // first event (no before) is read: its after is checked by the
                // chain, a before-value would not be.
                switch (running, start) {
                case (let held?, _): atFiling = held
                case (nil, nil): atFiling = after
                case (nil, _?): return nil
                }
            }
            running = after
        }
        guard let last = running, last == today & accessMask else { return nil }
        return AccessFieldRepair.declared(atFiling ?? last) & accessMask
    }
}
