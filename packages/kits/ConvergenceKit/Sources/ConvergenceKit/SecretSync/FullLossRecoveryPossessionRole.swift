import Foundation

/// Role label for independently verified fresh-device possession proofs.
public enum FullLossRecoveryPossessionRole: String, Sendable, Codable, Hashable {
    case signing
    case agreement
}
