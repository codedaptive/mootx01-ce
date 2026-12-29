import Foundation

/// Retrieves only the public signing descriptor for a stable credential UUID.
public protocol SecretSyncSigningPublicCredentialRetrieving: Sendable {
    func signingPublicCredential(
        for credentialID: DeviceCredentialID
    ) async throws -> SigningPublicKeyDescriptor
}
