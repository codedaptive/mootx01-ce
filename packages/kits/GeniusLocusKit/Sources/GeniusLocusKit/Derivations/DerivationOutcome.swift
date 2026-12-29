import Foundation

public enum DerivationOutcome: String, Codable, Sendable {
    case completeWithResults = "complete_with_results"
    case completeEmpty = "complete_empty"
    case filteredNegative = "filtered_negative"
    case partial, rejected, failed, unsupported
}
