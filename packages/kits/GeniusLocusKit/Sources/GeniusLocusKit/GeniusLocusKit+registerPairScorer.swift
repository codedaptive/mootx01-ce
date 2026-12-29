// GeniusLocusKit+registerPairScorer.swift — GeniusLocusKit
//
// The cross-encoder scorer registry (the stage's surface: GeniusLocusKit+CrossEncoderLimits.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

public extension GeniusLocusKit {

    // MARK: - Registry

    /// Register a `PairScorer` for `handle` so the stage uses it instead of
    /// loading the packaged model. Re-registering replaces the entry;
    /// `close(_:)` drops it. Hosts and tests use this; a registered scorer
    /// has no directory to reload from and is never released when idle. The
    /// product path loads at the first rerank through
    /// `pairScorer(profile:for:now:holding:lane:)`.
    func registerPairScorer(_ scorer: any PairScorer, for handle: EstateHandle) {
        pairScorers[handle] = .resident(scorer: scorer, directory: nil, lastUsed: .distantFuture, inFlight: 0)
    }

    /// Whether a scorer is resident for `handle` (registered or loaded).
    /// False for a stale handle and after `close`.
    func isPairScorerRegistered(for handle: EstateHandle) -> Bool {
        if case .resident = pairScorers[handle] { return true }
        return false
    }
}
