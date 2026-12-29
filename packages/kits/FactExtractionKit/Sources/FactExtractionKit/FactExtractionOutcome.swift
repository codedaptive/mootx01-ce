import Foundation

/// Shared wire vocabulary, not a claim that an unsuccessful extraction found no facts.
public enum FactExtractionOutcome: String, Codable, Sendable, CaseIterable {
    case pending, partial, completed, completedEmpty, notApplicable
    case needsSubdivision, rejected, retryScheduled, blockedProvider, filteredNegative

    public var isTerminal: Bool {
        switch self {
        case .completed, .completedEmpty, .notApplicable, .rejected, .filteredNegative: true
        default: false
        }
    }
}
