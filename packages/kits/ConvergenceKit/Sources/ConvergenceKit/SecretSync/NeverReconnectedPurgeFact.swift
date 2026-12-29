import Foundation

/// Observable fact that a target never reconnected after a requirement.
///
/// This is not a receipt and cannot satisfy the purge store's receipt method.
public struct NeverReconnectedPurgeFact: Sendable, Hashable {
    public let requirementDigest: SecretRecordDigest
    public let targetCredentialID: DeviceCredentialID

    public init(
        requirementDigest: SecretRecordDigest,
        targetCredentialID: DeviceCredentialID
    ) {
        self.requirementDigest = requirementDigest
        self.targetCredentialID = targetCredentialID
    }
}
