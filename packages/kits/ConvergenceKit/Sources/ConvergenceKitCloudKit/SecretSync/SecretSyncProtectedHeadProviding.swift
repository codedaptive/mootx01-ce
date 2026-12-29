// SecretSyncProtectedHeadProviding.swift
//
// The device-local protected head seam used by SecretSyncFreshnessTransport.

import ConvergenceKit

/// Device-local rollback-floor seam implemented by the AppleSecurity owner.
///
/// This protocol is deliberately not an external freshness anchor. It exposes
/// only the exact highest protected local commitment already held by a device.
public protocol SecretSyncProtectedHeadProviding: Sendable {
    func protectedHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretBootstrapFreshnessCommitment
}
