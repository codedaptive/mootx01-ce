import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    // MARK: - Corpus growth probe (auto-reindex support)

    /// Return the maintained vocabulary anchor for the Corpus registered against
    /// `handle` — the maximum maintained vocabulary size across its trainable
    /// providers.
    ///
    /// Called by the dreaming daemon's `CorpusGrowthProbe` adapter to measure
    /// VOCABULARY growth since the last basis retrain: the
    /// distributional bases freeze their vocabulary at training time, so the
    /// retrain trigger fires on vocabulary drift, not raw chunk count. Returns 0
    /// when no Corpus is registered (e.g. a `.locusOnly` estate) or no trainable
    /// provider is present, so the growth gate never fires on un-wired estates —
    /// a safe and correct default.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func corpusVocabAnchor(handle: EstateHandle) async throws -> Int {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        guard let corpus = corpusKits[handle] else {
            // No Corpus registered for this estate (LocusOnly kind) — growth
            // gate should never fire; return 0 so the growth delta stays zero.
            return 0
        }
        return await corpus.maintainedVocabAnchor()
    }
}
