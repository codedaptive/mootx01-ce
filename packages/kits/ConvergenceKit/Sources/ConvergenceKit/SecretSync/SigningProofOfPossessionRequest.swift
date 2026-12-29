import Foundation

/// Opaque challenge input for proving possession of one signing credential.
public struct SigningProofOfPossessionRequest: Sendable, Hashable {
    public let credentialID: DeviceCredentialID
    public let privateKeyHandle: SigningPrivateKeyHandle
    public let challengeID: UUID
    public let challengeBytes: Data

    public init(
        credentialID: DeviceCredentialID,
        privateKeyHandle: SigningPrivateKeyHandle,
        challengeID: UUID,
        challengeBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            challengeBytes,
            field: "signingPossessionChallengeBytes"
        )
        self.credentialID = credentialID
        self.privateKeyHandle = privateKeyHandle
        self.challengeID = challengeID
        self.challengeBytes = challengeBytes
    }
}
