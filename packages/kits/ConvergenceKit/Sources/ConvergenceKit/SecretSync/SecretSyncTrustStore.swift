import Foundation

/// Read seam for one atomic trust snapshot.
public protocol SecretSyncTrustStore: Sendable {
    func trustSnapshot() async throws -> SecretSyncTrustSnapshot
}
