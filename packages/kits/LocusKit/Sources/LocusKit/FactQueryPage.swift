import Foundation

public struct FactQueryPage: Codable, Equatable, Sendable {
    public let facts: [FactQueryRecord]
    public let nextCursor: String?
    /// Whether all eligible canonical fact rows in this snapshot were paged.
    /// This is separate from `coverage.complete`, which describes source work.
    public let enumerationComplete: Bool
    public let coverage: FactCoverage
    public let snapshotRevision: String

    public init(facts: [FactQueryRecord], nextCursor: String?, enumerationComplete: Bool,
                coverage: FactCoverage, snapshotRevision: String) {
        self.facts = facts
        self.nextCursor = nextCursor
        self.enumerationComplete = enumerationComplete
        self.coverage = coverage
        self.snapshotRevision = snapshotRevision
    }
}
