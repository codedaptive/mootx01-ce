import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Rebuild the wing lexicon of every scoped-LSA wing (`scopedLSAWings`),
    /// reports keyed by wing id. Stops between wings when
    /// the task is cancelled and returns the wings already built. A handle not
    /// in the registry (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen` before any wing is read or written.
    public func rebuildScopedWingLexicons(_ handle: EstateHandle, now: Date,
                                          maxDocuments: Int = wingLexiconMaxDocuments) async throws -> [String: WingLexiconBuildReport] {
        _ = try estate(for: handle)
        var reports: [String: WingLexiconBuildReport] = [:]
        for wing in try await scopedLSAWings(handle) {
            if Task.isCancelled { break }
            reports[wing.id] = try await rebuildWingLexicon(handle, wingID: wing.id,
                                                             now: now, maxDocuments: maxDocuments)
        }
        return reports
    }
}
