import Foundation
import LocusKit
import PersistenceKit

extension KGFactIdentityBackfill {
    static func run(
        rows: any RowStore, resolveForeignKey: any KGFactForeignKeyResolver
    ) async throws -> KGFactIdentityBackfillReport {
        var candidates: [Data: [StorageRow]] = [:]
        var lineageSet: Set<UUID> = []
        for row in try await rows.query(table: "drawers") {
            if let id = LocusID.storageText(row["id"]), !id.isEmpty {
                candidates[Data(LocusID.key(id).utf8), default: []].append(row)
            }
            if let text = LocusID.storageText(row["lineageID"]), let id = UUID(uuidString: text) {
                lineageSet.insert(id)
            }
        }
        let facts = try await rows.query(table: "kg_facts")
        let temporalSubjects = Set(facts.lazy.filter {
            FactSourceRegrade.string($0["predicate"]).hasPrefix("temporal:")
        }.map { LocusID.storageText($0["subject"]) ?? "" })
        var report = KGFactIdentityBackfillReport()
        for fact in facts {
            guard let value = LocusID.storageText(fact["sourceDrawerID"]), !value.isEmpty else { continue }
            report.scanned += 1
            let local = LocusID.preferredRow(candidates[Data(LocusID.key(value).utf8)] ?? [], id: value)
            let host = knownHostIdentities.contains(value)
            let foreign = lineageSet.contains(resolveForeignKey.lineageID(forStableSourceKey: value))
            let triple = temporalSubjects.contains(value)
            guard [local != nil, host, foreign, triple].filter({ $0 }).count == 1 else {
                report.unclassified += 1
                continue
            }
            let values: [String: TypedValue]
            if let local {
                report.localDrawerIDs += 1
                guard let inherited = inheritance(from: local, for: fact) else { continue }
                values = inherited
                report.inheritanceApplied += 1
            } else {
                let target = host ? "addedBy" : foreign ? "foreignSourceKey" : "foreignRecordID"
                guard FactSourceRegrade.string(fact[target]).isEmpty else {
                    report.unclassified += 1
                    continue
                }
                if host { report.hostIdentities += 1 }
                else if foreign { report.foreignPalaceKeys += 1 }
                else { report.tripleIDs += 1 }
                values = [target: .text(value), "sourceDrawerID": .text("")]
            }
            let id = LocusID.storageText(fact["id"]) ?? ""
            _ = try await rows.update(table: "kg_facts", values: values,
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        }
        return report
    }

    private static func inheritance(from drawer: StorageRow, for fact: StorageRow) -> [String: TypedValue]? {
        let adjective = FactSourceRegrade.int64(drawer["adjectiveBitmap"])
        let provenance = FactSourceRegrade.int64(drawer["provenance"])
        guard FactSourceRegrade.int64(fact["adjectiveBitmap"]) == 0,
              FactSourceRegrade.int64(fact["provenanceBitmap"]) == 0,
              adjective != 0 || provenance != 0 else { return nil }
        return ["adjectiveBitmap": .bitmap(adjective), "provenanceBitmap": .bitmap(provenance)]
    }
}
