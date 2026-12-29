import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    public func rebuildWingLexicon(_ handle: EstateHandle, wingID: String, now: Date,
                                   maxDocuments: Int = wingLexiconMaxDocuments) async throws -> WingLexiconBuildReport {
        // The registry check comes before `requireMounted`, which bumps the
        // recall generation: a stale handle leaves no entry behind.
        _ = try estate(for: handle)
        try requireMounted(handle, verb: "rebuildWingLexicon")
        guard corpusKits[handle] != nil else { throw WingLexiconError.unavailable }
        let eligible = try await wingLexiconEligible(handle, wingID: wingID, maxDocuments: maxDocuments)
        let cohort = try await wingLexiconDocuments(handle, eligible)
        return try await buildWingLexicon(handle, wingID: wingID, cohort: cohort,
                                          membership: wingLexiconMembership(eligible), now: now, maxDocuments: maxDocuments)
    }

    /// Build the wing's lexicon from a cohort already read: the cohort is
    /// loaded once per build, and the store's still-current checks re-read
    /// only the wing's admitted membership.
    func buildWingLexicon(_ handle: EstateHandle, wingID: String, cohort: [WingLexiconDocument],
                                  membership: [String], now: Date,
                                  maxDocuments: Int) async throws -> WingLexiconBuildReport {
        guard let corpus = corpusKits[handle] else { throw WingLexiconError.unavailable }
        let storage = await corpus.scopedLSAResources().storage
        let revision = wingLexiconRevision(cohort, wingID: wingID)
        return try await WingLexiconStore(storage: storage).rebuild(wingID: wingID, membershipRevision: revision,
                                       cohort: cohort, now: now, maxDocuments: maxDocuments,
                                       stillCurrent: { [self] in
            let current = try await wingLexiconEligible(handle, wingID: wingID, maxDocuments: maxDocuments)
            return wingLexiconMembership(current) == membership
        })
    }
}
