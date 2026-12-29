import Foundation

public struct RuntimeClassification: Sendable, Equatable {
    public let requestID: UUID; public let scores: [RuntimeScore]
    public let coveredLabels: Int; public let truncated: Bool
    /// Stores the result as given; no value is checked here. `classify(request:session:)`
    /// checks a returned classification against its request: a matching `requestID`,
    /// `coveredLabels` within 0...`labels.count`, finite scores, and score label IDs equal
    /// to the leading request labels in order. `truncated` is passed through unchecked.
    public init(requestID: UUID, scores: [RuntimeScore], coveredLabels: Int, truncated: Bool) {
        self.requestID = requestID; self.scores = scores; self.coveredLabels = coveredLabels; self.truncated = truncated
    }
}
