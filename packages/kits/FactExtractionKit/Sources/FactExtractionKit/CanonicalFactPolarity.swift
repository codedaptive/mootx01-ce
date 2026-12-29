import Foundation

/// Polarity and modality are separate from KGAssertionKind: a contradicted
/// fact is not the same as a source that explicitly negates a claim.
public enum CanonicalFactPolarity: String, Codable, Sendable {
    case positive
    case negative
    case unknown
}
