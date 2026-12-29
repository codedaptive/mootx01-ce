// One learned evidence compression request.

import Foundation

public struct CompressionRequest: Sendable {
    public let blocks: [AttributedEvidenceBlock]
    public let strategy: CompressionStrategy
    public let targetTokens: Int
    public let retentionRate: Double?
    public let tokenizerBudgetID: String
    public let workLimit: Int
    public let preservationPolicy: PreservationPolicy
    public init(blocks: [AttributedEvidenceBlock], strategy: CompressionStrategy,
                targetTokens: Int, tokenizerBudgetID: String, workLimit: Int,
                preservationPolicy: PreservationPolicy = .bounded, retentionRate: Double? = nil) {
        self.blocks = blocks; self.strategy = strategy; self.targetTokens = targetTokens
        self.tokenizerBudgetID = tokenizerBudgetID; self.workLimit = workLimit
        self.preservationPolicy = preservationPolicy; self.retentionRate = retentionRate
    }
}
