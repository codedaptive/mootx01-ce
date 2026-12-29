// GeniusLocusKit+releaseIdleCrossEncoders.swift — GeniusLocusKit
//
// RELEASE: idle cross encoders are released (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

extension GeniusLocusKit {

    /// Release every loaded cross encoder that has had no rerank for the idle
    /// time at `now` and is not held by a rerank in progress; its lane
    /// returns to idle and the next rerank loads it again. Runs at the start
    /// of every recall and may be called by a host tick. A scorer a host
    /// registered is never released.
    func releaseIdleCrossEncoders(now: Date) {
        let idle = crossEncoderTimings.idleUnloadSeconds
        for (handle, lane) in pairScorers {
            guard case .resident(_, let directory?, let lastUsed, let inFlight) = lane,
                  inFlight == 0, now.timeIntervalSince(lastUsed) >= idle else { continue }
            pairScorers[handle] = .idle(directory: directory)
            GLKLog.kit.notice(
                "mootx01 cross encoder: estate \(handle.estateUUID.uuidString.lowercased(), privacy: .public) released after \(Int(idle), privacy: .public) s idle; the next rerank loads it again"
            )
        }
    }
}
