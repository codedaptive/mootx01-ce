import LocusKit
import PersistenceKitSchemaMigrations
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

private let accessFieldRepairLog = Logger(subsystem: MootProductIdentity.Logging.subsystem,
                                          category: "LocusKit.AccessFieldRepair")

public func repairLocusKitAccessFields(
    storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
) async throws -> AccessFieldRepair.Counts {
    guard admission != nil else { throw SchemaUpgradeNotAdmitted() }
    try await LocusKitSchema.openCurrent(storage)
    return try await storage.transaction(isolation: .serializable) { txn in
        let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
        var counts = AccessFieldRepair.Counts()
        for table in AccessFieldRepair.tables {
            let rows = try await txn.rowStore.query(table: table.name, where: nil,
                orderBy: [OrderClause(column: Column(table: table.name, name: "id"), direction: .ascending)],
                limit: nil, offset: nil)
            var written = 0
            for row in rows {
                let prior = FactSourceRegrade.int64(row["adjectiveBitmap"])
                let after = AccessFieldRepair.declared(prior)
                guard after != prior else { continue }
                let id = FactSourceRegrade.string(row["id"])
                let operational = FactSourceRegrade.int64(row["operationalBitmap"])
                let provenance = FactSourceRegrade.int64(row[table.provenance])
                if !AccessFieldRepair.fileable(after, operational: operational, provenance: provenance) {
                    counts.forbiddenCombinations += 1
                }
                let anchor = SubstrateTypes.LatticeAnchor.udcQid(
                    FactSourceRegrade.string(row["udcCode"]), qid: FactSourceRegrade.string(row["wikidataQID"]))
                _ = try await txn.rowStore.update(table: table.name, values: ["adjectiveBitmap": .bitmap(after)],
                    where: .eq(Column(table: table.name, name: "id"), .text(id))) // id-binding: stored-row key; row read by repair
                try await txn.auditLog.append(AuditEvent(estateUuid: estate.uuid,
                    rowId: RowKeyDerivation.deterministicRowKey(from: id),
                    hlc: EstateClock.estateStamp(estateText: estate.raw, now: now), verb: AccessFieldRepair.verb,
                    beforeBitmaps: (prior, operational, provenance), afterBitmaps: (after, operational, provenance),
                    beforeLatticeAnchor: anchor, afterLatticeAnchor: anchor, actor: AccessFieldRepair.actor,
                    reason: AccessFieldRepair.reason(prior: prior, table: table.name)))
                written += 1
            }
            switch table.name {
            case "drawers": counts.drawers = written
            case "kg_facts": counts.kgFacts = written
            default: counts.tunnels = written
            }
        }
        if counts.forbiddenCombinations > 0 {
            accessFieldRepairLog.warning(
                "access-field repair: \(counts.forbiddenCombinations, privacy: .public) repaired row(s) now fail a forbidden combination or carry an undeclared state")
        }
        return counts
    }
}
