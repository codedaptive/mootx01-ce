// SecretSyncRecoveryTransportCandidate.swift
//
// A CloudKit-current commitment offered to recovery custody.

import ConvergenceKit

/// A CloudKit-current value offered to recovery custody.
///
/// The type makes no authorization or recovery claim. Recovery needs a separate
/// unforgeable capability.
public struct SecretSyncRecoveryTransportCandidate: Sendable, Hashable {
    public let commitment: SecretBootstrapFreshnessCommitment
    public var authorizesRecovery: Bool { false }

    public init(commitment: SecretBootstrapFreshnessCommitment) {
        self.commitment = commitment
    }
}
