import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    private nonisolated func scopedLSARevision(_ cohort: [ScopedLSADocument], wingID: String) -> String {
        let identities = cohort.map { "\($0.id):\($0.revision):\($0.digest)" }.joined(separator: "\n")
        return CorpusContentDigest.digest(Data("\(wingID)\n\(identities)".utf8))
    }

    /// Retrain one wing from LocusKit's live cohort. Repeating the source scan
    /// just before publish prevents edit, move, deletion or privacy changes
    /// during SVD from making the new generation serve stale members.
    public func rebuildWingLSA(_ handle: EstateHandle, wingID: String, now: Date,
                               maxDocuments: Int = 10_000_000) async throws -> ScopedBuildReport {
        // The registry check comes before `requireMounted`, which bumps the
        // recall generation: a stale handle leaves no entry behind.
        _ = try estate(for: handle)
        try requireMounted(handle, verb: "rebuildWingLSA")
        let cohort = try await scopedLSACohort(handle, wingID: wingID, maxDocuments: maxDocuments)
        return try await rebuildWingLSA(handle, wingID: wingID, cohort: cohort, now: now, maxDocuments: maxDocuments)
    }

    /// Build from a cohort the caller has just read, so the import tail's one
    /// wing read serves the touched-wing check, the LSA build and the lexicon
    /// guard. `stillCurrent` re-reads the wing (indexed) before publishing.
    internal func rebuildWingLSA(_ handle: EstateHandle, wingID: String, cohort: [ScopedLSADocument],
                                now: Date, maxDocuments: Int) async throws -> ScopedBuildReport {
        guard let corpus = corpusKits[handle] else { throw ScopedLSAError.invalidWingID }
        let resources = await corpus.scopedLSAResources()
        let revision = scopedLSARevision(cohort, wingID: wingID)
        let index = ScopedLSAIndex(storage: resources.storage, vectorStore: resources.vectorStore)
        try await markContainerCentroidsDirty(handle, now: now)
        return try await index.buildWingLSA(
            .init(wingID: wingID, membershipRevision: revision,
                  maxDocuments: maxDocuments, now: now), cohort: cohort,
            stillCurrent: { [self] in
                let current = try await scopedLSACohort(handle, wingID: wingID,
                                                         maxDocuments: maxDocuments)
                return scopedLSARevision(current, wingID: wingID) == revision
            })
    }
}
