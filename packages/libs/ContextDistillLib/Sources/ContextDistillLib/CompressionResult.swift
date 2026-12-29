// The result of one learned evidence compression.

import Foundation

public struct CompressionResult: Sendable {
    public let blocks: [AttributedEvidenceBlock]
    public let retainedOriginalSpans: [String: [EvidenceSpan]]
    public let requestedTokens: Int
    public let actualTokens: Int
    public let tokenizerBudgetID: String
    public let strategyApplied: CompressionStrategy
    public let providerIdentity: String?
    public let status: CompressionStatus
    public let reason: String?
}
