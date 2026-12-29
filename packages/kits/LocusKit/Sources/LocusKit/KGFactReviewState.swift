import Foundation

/// A fact's review state (contract 2.0.0 C17), read from
/// `KGFact.isProvisional`: an extracted fact is provisional until the user
/// accepts it; every other stored fact is accepted.
public enum KGFactReviewState: String, Codable, Sendable, CaseIterable {
    case provisional
    case accepted

    /// Whether `fact` is in this state.
    public func contains(_ fact: KGFact) -> Bool {
        fact.isProvisional == (self == .provisional)
    }
}
