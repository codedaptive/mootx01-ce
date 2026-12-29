import Foundation

/// One versioned domain shape and the canonical predicates it may produce.
public struct FactShape: Codable, Equatable, Hashable, Sendable {
    public let id: String
    public let criterion: String
    public let predicates: [String]
    public let questionOperations: [String]
    public let benchmarkFamilies: [String]

    public init(id: String, criterion: String, predicates: [String],
                questionOperations: [String], benchmarkFamilies: [String]) {
        self.id = id
        self.criterion = criterion
        self.predicates = predicates
        self.questionOperations = questionOperations
        self.benchmarkFamilies = benchmarkFamilies
    }
}
