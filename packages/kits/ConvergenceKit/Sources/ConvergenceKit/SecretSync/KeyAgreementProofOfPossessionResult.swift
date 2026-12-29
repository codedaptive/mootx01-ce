import Foundation

/// Opaque output from a key-agreement proof-of-possession operation.
///
/// This record is evidence for a later verifier; its presence does not claim
/// that verification or enrollment succeeded.
public struct KeyAgreementProofOfPossessionResult: Sendable, Hashable {
    public let credentialID: DeviceCredentialID
    public let challengeID: UUID
    public let proofBytes: Data

    public init(
        credentialID: DeviceCredentialID,
        challengeID: UUID,
        proofBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            proofBytes,
            field: "keyAgreementPossessionProofBytes"
        )
        self.credentialID = credentialID
        self.challengeID = challengeID
        self.proofBytes = proofBytes
    }
}
