import Foundation
import LocusKit

/// Source evidence stays verbatim; the selected lane supplies only its score.
public struct SignalContainerEvidence: Codable, Sendable, Equatable {
    public let distinctSourceCount: Int
    public let spanCount: Int
    public let representativeSources: [SignalReadItem]

    public init(distinctSourceCount: Int, spanCount: Int, representativeSources: [SignalReadItem]) {
        self.distinctSourceCount = distinctSourceCount
        self.spanCount = spanCount
        self.representativeSources = representativeSources
    }
}
