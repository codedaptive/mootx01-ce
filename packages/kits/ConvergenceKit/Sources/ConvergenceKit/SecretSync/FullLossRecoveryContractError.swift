import Foundation

/// Fixed, payload-free failures for full-loss recovery contracts.
public enum FullLossRecoveryContractError: Error, Sendable, Equatable {
    case invalidNonce
    case invalidTimeWindow
    case duplicateDigest
    case emptyDigestSet
    case invalidWarningAcknowledgement
    case invalidSuite
    case invalidNamespace
    case invalidEpoch
    case invalidPossessionTranscript
    case invalidAuthorization
    case invalidCanonicalShape
}
