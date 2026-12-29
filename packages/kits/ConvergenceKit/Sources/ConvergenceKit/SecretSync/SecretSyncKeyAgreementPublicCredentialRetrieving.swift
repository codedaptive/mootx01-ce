import Foundation

/// Retrieves only the public agreement descriptor for a stable credential UUID.
public protocol SecretSyncKeyAgreementPublicCredentialRetrieving: Sendable {
    func keyAgreementPublicCredential(
        for credentialID: DeviceCredentialID
    ) async throws -> KeyAgreementPublicKeyDescriptor
}
