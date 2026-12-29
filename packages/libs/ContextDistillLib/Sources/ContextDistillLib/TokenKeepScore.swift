// The keep score of one scored token.

import Foundation

public struct TokenKeepScore: Sendable, Equatable {
    public let tokenIndex: Int
    public let span: EvidenceSpan
    public let keepScore: Double
    public init(tokenIndex: Int, span: EvidenceSpan, keepScore: Double) {
        self.tokenIndex = tokenIndex; self.span = span; self.keepScore = keepScore
    }
}
