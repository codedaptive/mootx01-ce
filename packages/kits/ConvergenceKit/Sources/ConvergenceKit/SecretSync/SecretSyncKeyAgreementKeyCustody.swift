import Foundation

/// Custody seam for opaque agreement handles and possession evidence.
public protocol SecretSyncKeyAgreementKeyCustody: Sendable {
    func keyAgreementPrivateKeyHandle(
        for credentialID: DeviceCredentialID
    ) async throws -> KeyAgreementPrivateKeyHandle

    func proveKeyAgreementKeyPossession(
        _ request: KeyAgreementProofOfPossessionRequest
    ) async throws -> KeyAgreementProofOfPossessionResult
}
