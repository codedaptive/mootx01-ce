// AcceptedFactRegrade.swift
//
// The `mootx01 upgrade` backfill that re-grades accepted facts laxer than their source.

import Foundation
import PersistenceKit
import SubstrateTypes

/// The `mootx01 upgrade` step that applies the accepted-facts re-grade once
/// to an estate written before it (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). An
/// accepted fact can keep laxer access than its source when the source was
/// tightened and no write propagated it; no later write reaches such a fact
/// until the source tightens again. `backfill` demotes each such fact to
/// contested and gives it the stricter of its own access and the source's on
/// each field, with the same two events a live re-grade writes.
public enum AcceptedFactRegrade {
    /// The actor the backfill's events record.
    public static let actor = "mootx01-upgrade"

    public static func backfill(storage: any Storage, now: Date) async throws -> Int {
        try await LocusKitSchema.openCurrent(storage)
        return try await storage.transaction(isolation: .serializable) { txn in
            let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
            let facts = try await txn.rowStore.query(table: "kg_facts", where: nil,
                orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
                limit: nil, offset: nil)
                .filter { FactSourceRegrade.isAccepted(FactSourceRegrade.int64($0["adjectiveBitmap"])) }
            var demoted = 0
            for fact in facts {
                let sourceID = LocusID.storageText(fact["sourceDrawerID"]) ?? ""
                guard !sourceID.isEmpty, let source = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: txn.rowStore) else { continue }
                let outcome = try await FactSourceRegrade.writeAccepted(fact: fact, source: source,
                    sourceID: sourceID, rows: txn.rowStore, auditLog: txn.auditLog, estateUuid: estate.uuid,
                    actor: actor, stamp: { try EstateClock.estateStamp(estateText: estate.raw, now: now) })
                if outcome == .demoted { demoted += 1 }
            }
            return demoted
        }
    }
}
