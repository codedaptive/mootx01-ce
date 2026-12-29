import Foundation
import GeniusLocusKit
import PersistenceKit

/// What one spelling pass rewrote.
public struct DerivationOutcomeSpellingReport: Sendable, Equatable {
    /// `derivation_results` rows whose outcome was rewritten.
    public var results = 0
    /// `derivation_acceptance` rows whose outcome was rewritten.
    public var acceptances = 0
    public init() {}
}
