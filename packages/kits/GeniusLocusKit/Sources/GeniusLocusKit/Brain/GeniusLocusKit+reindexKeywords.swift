import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// Rebuild every indexed drawer's BM25 document (verbatim text plus the
    /// ssc_facts supplement) and nothing else: the keyword-only reindex the
    /// `mootx01 reindex --lane keyword` command runs (GENIUSLOCUSKIT_SPEC
    /// § Keyword-only reindex). No drawer is re-imported and no vector is
    /// re-encoded; idempotent.
    ///
    /// - Parameters:
    ///   - handle: The open estate whose keyword index to rebuild.
    /// - Returns: The engine's report, or nil when no corpus is registered for
    ///   the estate (a locus-only estate has no keyword index).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale;
    ///   a `CorpusKitError` if a source read or posting write fails.
    func reindexKeywords(
        handle: EstateHandle
    ) async throws -> CorpusContentEngine.KeywordReindexReport? {
        // A recall's cached fetch never outlives this write.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        guard let corpus = corpusKits[handle] else { return nil }
        return try await corpus.reindexKeywords()
    }
}
