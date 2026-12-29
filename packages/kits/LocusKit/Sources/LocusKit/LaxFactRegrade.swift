import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

/// The `mootx01 upgrade` step that re-grades lax facts once, raising and never
/// loosening their access, on an estate written before the filed-access floor
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
public enum LaxFactRegrade {
    /// The actor the repair's events record.
    public static let actor = "mootx01-upgrade"

    public static func backfill(storage: any Storage, now: Date) async throws -> Counts {
        try await LocusKitSchema.openCurrent(storage)
        return try await storage.transaction(isolation: .serializable) { txn in
            let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
            let facts = try await txn.rowStore.query(table: "kg_facts", where: nil,
                orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
                limit: nil, offset: nil)
                .filter { FactSourceRegrade.covers(FactSourceRegrade.int64($0["adjectiveBitmap"])) }
            var counts = Counts()
            var trails: [Data: [AuditEvent]] = [:]
            for fact in facts {
                let sourceID = LocusID.storageText(fact["sourceDrawerID"]) ?? ""
                guard !sourceID.isEmpty, let source = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: txn.rowStore) else {
                    if try await markStoredFloorWithoutSource(fact: fact, sourceID: sourceID,
                        rows: txn.rowStore, auditLog: txn.auditLog, estateUuid: estate.uuid,
                        stamp: { try EstateClock.estateStamp(estateText: estate.raw, now: now) }) {
                        counts.regraded += 1
                    }
                    continue
                }
                if trails[Data(LocusID.key(sourceID).utf8)] == nil {
                    trails[Data(LocusID.key(sourceID).utf8)] = try await txn.auditLog.eventsForRow(
                        RowKeyDerivation.deterministicRowKey(from: sourceID))
                }
                let derived = try await reDerivedFloor(fact: fact, source: source, trail: trails[Data(LocusID.key(sourceID).utf8)] ?? [],
                                                       auditLog: txn.auditLog)
                let note = derived.fellBack ? FactSourceRegrade.floorReadTodayNote
                    : derived.cleared.isEmpty ? "" : FactSourceRegrade.trailClearedNote(derived.cleared)
                let outcome = try await FactSourceRegrade.writeLax(fact: fact, source: source, sourceID: sourceID,
                    floorOverride: derived.floor, note: note, rows: txn.rowStore, auditLog: txn.auditLog, estateUuid: estate.uuid,
                    actor: actor, stamp: { try EstateClock.estateStamp(estateText: estate.raw, now: now) })
                if outcome == .regraded {
                    counts.regraded += 1
                    if derived.fellBack { counts.fellBack += 1 }
                    if !derived.cleared.isEmpty {
                        counts.trailCleared += 1
                        counts.trailClearedFields += derived.cleared.count
                    }
                }
            }
            return counts
        }
    }

}
