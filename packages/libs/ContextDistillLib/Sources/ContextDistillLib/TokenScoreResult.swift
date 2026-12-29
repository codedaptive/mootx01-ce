// A TokenScorer's scores for one block.

import Foundation

public struct TokenScoreResult: Sendable {
    public let packageID: String
    public let tokenizerID: String
    public let recipeID: String
    public let coveredSpans: [EvidenceSpan]
    public let scores: [TokenKeepScore]
    public let truncated: Bool
    public init(packageID: String, tokenizerID: String, recipeID: String,
                coveredSpans: [EvidenceSpan], scores: [TokenKeepScore], truncated: Bool) {
        self.packageID = packageID; self.tokenizerID = tokenizerID; self.recipeID = recipeID
        self.coveredSpans = coveredSpans; self.scores = scores; self.truncated = truncated
    }
}
