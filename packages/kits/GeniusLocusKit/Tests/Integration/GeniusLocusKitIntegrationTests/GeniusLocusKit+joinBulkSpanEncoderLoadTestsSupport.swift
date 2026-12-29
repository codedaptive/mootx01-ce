import Foundation
import Synchronization
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

func scripted(_ encoder: (any SpanEncoder)?) -> ScriptedSpanEncoder? {
    if let watch = encoder as? SpanEncoderLaneWatch { return scripted(watch.base) }
    return encoder as? ScriptedSpanEncoder
}

actor BulkMakerOutcome {
    enum Outcome: Equatable, Sendable {
        case returned
        case threw
    }

    private(set) var outcome: Outcome?

    func record(_ outcome: Outcome) {
        self.outcome = outcome
    }
}

final class JoinerReturns: Sendable {
    private let returned = Mutex(0)

    func mark() {
        returned.withLock { $0 += 1 }
    }

    var count: Int {
        returned.withLock { $0 }
    }
}
