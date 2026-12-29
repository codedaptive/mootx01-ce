import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    /// ALPHA and THETA share durable per-wing baselines. Failed/cancelled
    /// publications retain their old baseline and therefore remain owed.
    public func maintainScopedLSA(_ handle: EstateHandle, now: Date) async throws -> Bool {
        guard let corpus = corpusKits[handle] else { return true }
        let resources = await corpus.scopedLSAResources()
        let index = ScopedLSAIndex(storage: resources.storage, vectorStore: resources.vectorStore)
        var completed = true
        for wing in try await scopedLSAWings(handle) {
            try Task.checkCancellation()
            let cohort = try await scopedLSACohort(handle, wingID: wing.id, maxDocuments: 10_000_000)
            if try await index.needsRebuild(wingID: wing.id, cohort: cohort) {
                let report = try await rebuildWingLSA(handle, wingID: wing.id, now: now)
                completed = report.completed && completed
            }
        }
        if completed { try await index.reclaimEstateLSA() }
        return completed
    }
}
