import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension LaxFactRegrade {
    /// The floor the repair writes for a source-held `fact` (see `backfill`), `trail` its
    /// source's audit events in HLC order, nil when it writes none and the
    /// fact's own floor stands, whether it was read against the source today
    /// (`Counts.fellBack`), and the fields the floor read at filing clears
    /// from the floor read against the source today
    /// (`FactSourceRegrade.trailClearedFields(today:filing:)`; LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Upgrade; empty when it fell back, carries bit 36 or is a demoted fact's):
    /// - a floor carrying bit 36 (`KGFact.accessFloorPerFieldMask`) returns nil
    ///   and is never re-derived. This includes a stored whole floor conservatively
    ///   marked while its source was empty or absent, even if a source is now held.
    ///   A later upgrade therefore cannot clear a retained field, including one
    ///   its source has since tightened to meet;
    /// - a contested fact whose audit history holds a demotion event
    ///   (`FactSourceRegrade.demotionVerb`): its floor is the access it held
    ///   while accepted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade), so a
    ///   whole recorded floor is kept and
    ///   marked, and an unrecorded one (a demotion that recorded no floor) is
    ///   its whole access, the stricter of its accepted access and
    ///   its source's;
    /// - any other floor: the fields the fact's filed access holds stricter
    ///   than its source at filing time
    ///   (`FactSourceRegrade.sourceAccess(at:trail:today:)`, or the
    ///   source today when the trail does not give the source's access at
    ///   filing; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). The filed access is the recorded whole floor, or, unrecorded,
    ///   the fact's own access. A whole floor is always replaced; an unrecorded
    ///   floor is written only when it differs from the fields the fact holds
    ///   stricter than its source today, which is how the write reads it
    ///   otherwise, so a fact equal to its source is not written.
    ///
    /// Only a contested fact's audit history is read for a demotion: a
    /// demotion always files contested, and no writer moves a fact out of
    /// contested.
    static func reDerivedFloor(fact: StorageRow, source: StorageRow, trail: [AuditEvent],
                               auditLog: any AuditLog) async throws -> (floor: Int64?, fellBack: Bool, cleared: [String]) {
        let operational = FactSourceRegrade.int64(fact["operationalBitmap"])
        guard operational & KGFact.accessFloorPerFieldMask == 0 else { return (nil, false, []) }
        let adjective = FactSourceRegrade.int64(fact["adjectiveBitmap"])
        let recorded = KGFact.accessFloor(operational: operational)
        var demoted = false
        if adjective & FactSourceRegrade.stateField == Int64(RowState.contested.rawValue) {
            let rowKey = RowKeyDerivation.deterministicRowKey(from: FactSourceRegrade.string(fact["id"]))
            demoted = try await auditLog.eventsForRow(rowKey).contains { $0.verb == FactSourceRegrade.demotionVerb }
        }
        if demoted {
            return (FactSourceRegrade.withoutI22(recorded ?? (adjective & FactSourceRegrade.accessMask)), false, [])
        }
        let today = FactSourceRegrade.int64(source["adjectiveBitmap"])
        let atFiling = filedMillis(fact).flatMap { FactSourceRegrade.sourceAccess(at: $0, trail: trail, today: today) }
        let filed = recorded.map(FactSourceRegrade.withoutI22) ?? adjective
        let floor = FactSourceRegrade.withoutI22(FactSourceRegrade.stricterFields(filed, than: atFiling ?? today))
        // The fields the trail cleared: floored when read against the source
        // today, not when read at filing. A floor read today clears nothing.
        let cleared = atFiling == nil ? [] : FactSourceRegrade.trailClearedFields(
            today: FactSourceRegrade.withoutI22(FactSourceRegrade.stricterFields(filed, than: today)), filing: floor)
        if recorded == nil,
           floor == FactSourceRegrade.withoutI22(FactSourceRegrade.stricterFields(adjective, than: today)) {
            return (nil, atFiling == nil, cleared)
        }
        return (floor, atFiling == nil, cleared)
    }

    /// A fact row's `filedAt` in epoch milliseconds, rounded as every stored
    /// instant is (`EpochMillis.from`, as the HLC stamps are): the typed
    /// timestamp the SQLite reader returns, an integer millisecond value, or
    /// stored ISO-8601 text; nil when it holds none of them.
    static func filedMillis(_ fact: StorageRow) -> Int64? {
        switch fact["filedAt"] {
        case .timestamp(let date)?: return EpochMillis.from(date)
        case .int(let millis)?: return millis
        case .text(let text)?: return ISO8601.date(from: text).map(EpochMillis.from)
        default: return nil
        }
    }
}
