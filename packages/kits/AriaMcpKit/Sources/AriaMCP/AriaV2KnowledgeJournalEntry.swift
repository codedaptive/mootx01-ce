import Foundation

public struct AriaV2KnowledgeJournalEntry: Sendable, Equatable {
    public let agentName: String
    public let entry: String
    public let writtenAt: Date
}
