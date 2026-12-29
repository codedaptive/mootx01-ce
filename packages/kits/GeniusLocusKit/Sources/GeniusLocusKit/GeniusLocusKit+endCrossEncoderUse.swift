// GeniusLocusKit+endCrossEncoderUse.swift — GeniusLocusKit
//
// Releases a rerank's hold on the cross encoder (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

extension GeniusLocusKit {

    /// Release the hold `pairScorer(..., holding: true)` took.
    func endCrossEncoderUse(for handle: EstateHandle) {
        guard case .resident(let scorer, let directory, let lastUsed, let inFlight)? = pairScorers[handle] else { return }
        pairScorers[handle] = .resident(scorer: scorer, directory: directory, lastUsed: lastUsed, inFlight: max(inFlight - 1, 0))
    }
}
