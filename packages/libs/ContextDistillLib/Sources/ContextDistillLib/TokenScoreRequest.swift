// One token-scoring request to a TokenScorer.

import Foundation

public struct TokenScoreRequest: Sendable {
    public let blockID: String
    public let text: String
    public let protectedSpans: [EvidenceSpan]
    public let deadline: Date
    public init(blockID: String, text: String, protectedSpans: [EvidenceSpan], deadline: Date) {
        self.blockID = blockID; self.text = text; self.protectedSpans = protectedSpans; self.deadline = deadline
    }
}
