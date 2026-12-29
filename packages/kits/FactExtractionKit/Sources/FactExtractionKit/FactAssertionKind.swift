import Foundation

/// How directly a candidate is asserted by its evidence.
public enum FactAssertionKind: String, Sendable, Codable, CaseIterable {
    case asserted
    case inferred
    case hypothesized
}
