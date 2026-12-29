import Foundation

/// Truthful result from cancelling one live recovery publication capability.
public enum SecretRecoveryAdvanceCancellationResult: Sendable, Hashable {
    case cancelled
    case tooLate
    case notRecovery
}
