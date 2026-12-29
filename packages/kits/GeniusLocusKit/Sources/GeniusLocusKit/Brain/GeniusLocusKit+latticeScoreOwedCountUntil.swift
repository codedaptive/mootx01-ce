import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    func latticeScoreOwedCount(_ handle: EstateHandle, until shouldContinue: () -> Bool) async throws -> Int? {
        guard let activation = latticeScorers[handle] else { return 0 }
        let storage = try openStorage(handle)
        let estate = try estate(for: handle)
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        var cursor: String?; var scanned = 0; var owed = 0
        while scanned < 4_096 {
            let page = try await estate.activeDrawersAfter(id: cursor, limit: min(256, 4_096 - scanned))
            guard !page.isEmpty else { return owed }
            cursor = page.last?.id
            for source in page {
                guard shouldContinue() else { return nil }
                scanned += 1
                guard LatticeSuggestionAdapter.eligible(adjectiveBitmap: source.adjectiveBitmap,
                    tombstoned: source.tombstonedAt != nil), !source.content.isEmpty else { continue }
                let work = LatticeSuggestionAdapter.workKey(sourceRevision:
                    LatticeSuggestionAdapter.sourceRevision(estateID: estateID, source: source),
                    policy: activation.policy)
                if try await Self.acceptedStanding(work: work, source: source, derivations: derivations,
                    catalog: activation.catalog, policy: activation.policy) == .readable { continue }
                let prior = try await storage.rowStore.query(table: "derivation_results",
                    where: .eq(Column(table: "derivation_results", name: "work_key_digest"),
                        .text(try work.digest())), orderBy: [], limit: nil, offset: nil)
                let settled = prior.contains { row in
                    guard case let .text(outcome)? = row["outcome"] else { return false }
                    return outcome == DerivationOutcome.filteredNegative.rawValue ||
                        outcome == DerivationOutcome.unsupported.rawValue
                }
                if !settled { owed += 1 }
            }
        }
        return max(owed, 1)
    }
}
