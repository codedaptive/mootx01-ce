// One LLMLingua word score.

import Foundation

/// A Microsoft word after mean subword aggregation and force/digit probability overrides.
/// budgetTokenCount MUST be the cl100k_base count of text, including its model prefix.
public struct LLMLinguaWordScore: Sendable {
    public let span: EvidenceSpan
    public let text: String
    public let keepScore: Double
    public let chunkIndex: Int
    public let budgetTokenCount: Int
    public init(span: EvidenceSpan, text: String, keepScore: Double, chunkIndex: Int, budgetTokenCount: Int) {
        self.span = span; self.text = text; self.keepScore = keepScore
        self.chunkIndex = chunkIndex; self.budgetTokenCount = budgetTokenCount
    }
}
