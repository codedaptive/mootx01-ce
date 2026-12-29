import Foundation

/// Custody seam for opaque signing handles and possession evidence.
public protocol SecretSyncSigningKeyCustody: Sendable {
    func signingPrivateKeyHandle(
        for credentialID: DeviceCredentialID
    ) async throws -> SigningPrivateKeyHandle

    func proveSigningKeyPossession(
        _ request: SigningProofOfPossessionRequest
    ) async throws -> SigningProofOfPossessionResult
}
