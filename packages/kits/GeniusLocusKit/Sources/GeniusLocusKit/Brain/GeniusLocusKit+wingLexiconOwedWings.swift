import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    func wingLexiconOwedWings(_ handle: EstateHandle, now: Date) async throws -> [(wing: String, revision: String)]? {
        guard let corpus = corpusKits[handle] else { return [] }
        let storage = await corpus.scopedLSAResources().storage
        let store = WingLexiconStore(storage: storage)
        var owed: [(wing: String, revision: String, reason: String)] = []
        for wing in try await scopedLSAWings(handle) {
            if dutyCountGivesWay() { return nil }
            let cohort = try await wingLexiconCohort(handle, wingID: wing.id, maxDocuments: wingLexiconBudget)
            let revision = wingLexiconRevision(cohort, wingID: wing.id)
            if try await !store.isCurrent(wingID: wing.id, membershipRevision: revision) {
                let reason = cohort.count < 3 ? "insufficientCohort"
                    : cohort.count > wingLexiconBudget ? "budgetExceeded" : "changedCohort"
                owed.append((wing.id, revision, reason))
            }
        }
        for (wing, _, reason) in owed {
            try await store.markDirty(wingID: wing, reason: reason, now: now)
        }
        return owed.map { ($0.wing, $0.revision) }
    }
}
