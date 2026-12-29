import Foundation

/// Stable idempotency key for one requirement/category receipt.
public struct PurgeArtifactReceiptKey: Sendable, Hashable {
    public let requirementDigest: SecretRecordDigest
    public let category: PurgeArtifactCategory
    public let respondingCredentialID: DeviceCredentialID

    public init(
        requirementDigest: SecretRecordDigest,
        category: PurgeArtifactCategory,
        respondingCredentialID: DeviceCredentialID
    ) {
        self.requirementDigest = requirementDigest
        self.category = category
        self.respondingCredentialID = respondingCredentialID
    }
}
