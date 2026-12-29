// SecretSyncHeadCASError.swift
//
// SecretSyncHeadCAS failures.

/// Payload-free failures for the single mutable SecretSync CloudKit record.
public enum SecretSyncHeadCASError: Error, Sendable, Equatable {
    case incompleteFetchResults
    case invalidHead
    case rollbackDetected
    case conditionalWriteFailed
    case transportFailure
    case recoveryCapabilityMismatch
    case recoveryAuthorizationNotYetValid
    case recoveryAuthorizationExpired
    case recoveryPublicationCancelled
    case recoveryCapabilityConsumed
}
