import Foundation

public enum CanonicalFactNormalizationResult: Sendable, Equatable {
    case accepted(CanonicalFactValue)
    case rejected(CanonicalFactRejection)
}
