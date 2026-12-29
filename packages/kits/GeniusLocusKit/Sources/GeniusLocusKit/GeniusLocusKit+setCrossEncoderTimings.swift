// GeniusLocusKit+setCrossEncoderTimings.swift — GeniusLocusKit
//
// Replaces the cross encoder lifecycle's timing values (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

extension GeniusLocusKit {

    /// Replace the lifecycle's timing values (tests pass shorter ones; the
    /// product keeps the named constants).
    func setCrossEncoderTimings(_ timings: CrossEncoderTimings) {
        crossEncoderTimings = timings
    }
}
