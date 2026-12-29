import Foundation

public struct FactWorkBudget: Codable, Equatable, Sendable {
    public let maximumInputTokens: Int
    public let maximumChunks: Int
    public let maximumFacts: Int
    public let deadlineUnixMilliseconds: Int64?

    public init(maximumInputTokens: Int, maximumChunks: Int, maximumFacts: Int,
                deadlineUnixMilliseconds: Int64? = nil) {
        self.maximumInputTokens = maximumInputTokens
        self.maximumChunks = maximumChunks
        self.maximumFacts = maximumFacts
        self.deadlineUnixMilliseconds = deadlineUnixMilliseconds
    }
}
