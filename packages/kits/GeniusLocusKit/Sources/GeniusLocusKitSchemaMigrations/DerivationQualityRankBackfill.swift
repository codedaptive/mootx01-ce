import Foundation
import GeniusLocusKit
import PersistenceKit

/// Fills `derivation_results.quality_rank` (GeniusLocusKitDerivations v2)
/// for every result an acceptance pointer names, from that pointer's own
/// `quality_rank`. `commit` writes both values together once an estate is at
/// format 1.16, so after this pass every accepted result carries the rank its
/// acceptance gave it. A result this device only retained before 1.16 has
/// no recorded rank and stays NULL. The receiver still tries it as a
/// survivor, after the ranked ones (`DerivationStore.restoreCandidates`).
///
/// Pointers are paged in pointer-ID order. The pass writes only the rank
/// column. `quality_rank` is excluded from sync, so nothing reaches peers.
/// Idempotent: a second pass backfills nothing. An estate before
/// GeniusLocusKitDerivations v2 (the 1.15 → 1.16 capsule has not run) or
/// without derivations has nothing to do. Runs on every `mootx01 upgrade`,
/// after the 1.1.x line's steps and before canonical payload convergence.
public enum DerivationQualityRankBackfill {
    /// Pointers read per page, in pointer-ID order.
    static let pageSize = 256

    package static func run(storage: any Storage) async throws -> DerivationQualityRankBackfillReport {
        var report = DerivationQualityRankBackfillReport()
        guard try await storage.currentSchemaVersion(for: DerivationStore.schemaDeclaration.kitID)
                >= DerivationStore.schemaDeclaration.version else { return report }
        let rows = storage.rowStore
        var after: String?
        while true {
            let predicate: StoragePredicate? = after.map { .gt(Column(table: "derivation_acceptance", name: "id"), .text($0)) }
            let pointers = try await rows.query(table: "derivation_acceptance", where: predicate,
                orderBy: [OrderClause(column: Column(table: "derivation_acceptance", name: "id"), direction: .ascending)],
                limit: pageSize, offset: nil)
            for pointer in pointers {
                report.examined += 1
                guard case let .text(resultID)? = pointer["result_id"], case let .int(rank)? = pointer["quality_rank"] else {
                    report.missing += 1; continue
                }
                let idMatch: StoragePredicate = .eq(Column(table: "derivation_results", name: "id"), .text(resultID))
                guard let result = try await rows.query(table: "derivation_results", where: idMatch,
                        orderBy: [], limit: 1, offset: nil).first else { report.missing += 1; continue }
                if case .int(rank)? = result["quality_rank"] { report.current += 1; continue }
                _ = try await rows.update(table: "derivation_results", values: ["quality_rank": .int(rank)], where: idMatch)
                report.backfilled += 1
            }
            guard pointers.count == pageSize, case let .text(last)? = pointers.last?["id"] else { break }
            after = last
        }
        return report
    }
}
