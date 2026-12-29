import GeniusLocusKit
import LocusKit

public func corpusOnlyRecallRequest(query: String) -> GLKRecallRequest {
    GLKRecallRequest(
        frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: .byEventTimeDesc),
        mode: .corpusOnly,
        scoring: .raw,
        limit: 50,
        fallback: .failClosed,
        queryText: query,
        origin: .internal)
}
