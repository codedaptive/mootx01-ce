import Foundation

public struct FactCoverage: Codable, Equatable, Sendable {
    public let eligibleSources: Int
    public let completedWithFacts: Int
    public let completedEmpty: Int
    public let filteredNegative: Int
    public let partial: Int
    public let rejected: Int
    public let failed: Int
    public let unsupported: Int
    public let deferred: Int
    public let legacyUnknown: Int
    public let complete: Bool

    public init(eligibleSources: Int = 0, completedWithFacts: Int = 0, completedEmpty: Int = 0,
                filteredNegative: Int = 0, partial: Int = 0, rejected: Int = 0, failed: Int = 0,
                unsupported: Int = 0, deferred: Int = 0, legacyUnknown: Int = 0,
                complete: Bool = false) {
        self.eligibleSources = eligibleSources
        self.completedWithFacts = completedWithFacts
        self.completedEmpty = completedEmpty
        self.filteredNegative = filteredNegative
        self.partial = partial
        self.rejected = rejected
        self.failed = failed
        self.unsupported = unsupported
        self.deferred = deferred
        self.legacyUnknown = legacyUnknown
        self.complete = complete
    }

    public static let unavailable = FactCoverage(legacyUnknown: 1, complete: false)
}
