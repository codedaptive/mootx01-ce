import Foundation

/// Opaque challenge input for proving possession of one agreement credential.
public struct KeyAgreementProofOfPossessionRequest: Sendable, Hashable {
    public let credentialID: DeviceCredentialID
    public let privateKeyHandle: KeyAgreementPrivateKeyHandle
    public let challengeID: UUID
    public let challengeBytes: Data

    public init(
        credentialID: DeviceCredentialID,
        privateKeyHandle: KeyAgreementPrivateKeyHandle,
        challengeID: UUID,
        challengeBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            challengeBytes,
            field: "keyAgreementPossessionChallengeBytes"
        )
        self.credentialID = credentialID
        self.privateKeyHandle = privateKeyHandle
        self.challengeID = challengeID
        self.challengeBytes = challengeBytes
    }
}
