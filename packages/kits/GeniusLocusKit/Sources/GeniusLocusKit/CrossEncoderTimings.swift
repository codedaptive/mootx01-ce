// CrossEncoderTimings.swift — GeniusLocusKit
//
// The timing values the cross encoder lifecycle runs under (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

/// The values the lifecycle runs under. The defaults are the three constants.
struct CrossEncoderTimings: Equatable, Sendable {
    /// Idle time after which a loaded scorer is released, seconds.
    var idleUnloadSeconds = CrossEncoderLifecycle.idleUnloadSeconds
    /// Wait after the first failed load, seconds.
    var retryStartSeconds = CrossEncoderLifecycle.retryStartSeconds
    /// Ceiling of the doubling retry wait, seconds.
    var retryCapSeconds = CrossEncoderLifecycle.retryCapSeconds

    /// The wait after the `failures`-th failed load in a row (1-based): the
    /// start value doubled per earlier failure, capped.
    func retryWaitSeconds(afterFailures failures: Int) -> TimeInterval {
        var wait = retryStartSeconds
        var doublings = max(failures, 1) - 1
        while doublings > 0 {
            wait *= 2
            if wait >= retryCapSeconds { return retryCapSeconds }
            doublings -= 1
        }
        return min(wait, retryCapSeconds)
    }
}
