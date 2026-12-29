import Foundation

// Over 150 lines: the type's doc comment through its closing brace is lines 6-161 (156 lines); its stored properties,
// designated init, private CodingKeys and init(from:) stay together because a private CodingKeys is visible only in this file.

/// Signed certificate referencing every exact record in one transition.
public struct SecretTransitionCommit:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let recordDigest: SecretRecordDigest
    public let scopeID: SecretScopeID
    public let policyEpoch: UInt64
    public let predecessorCommitDigest: SecretRecordDigest?
    public let policyDigest: SecretRecordDigest
    public let scopeSnapshotDigest: SecretRecordDigest
    public let generationID: SecretGenerationID
    public let sealedPayloadDigest: SecretRecordDigest
    public let recipientEnvelopeDigests: [SecretRecordDigest]
    public let recoveryEnvelopeDigest: SecretRecordDigest?
    public let purgeRequirementDigests: [SecretRecordDigest]
    public let purgeReceiptDigests: [SecretRecordDigest]
    public let recoveryAuthorizationDigest: SecretRecordDigest?
    public let signerCredentialID: DeviceCredentialID
    public let signature: Data

    public init(
        recordDigest: SecretRecordDigest,
        scopeID: SecretScopeID,
        policyEpoch: UInt64,
        predecessorCommitDigest: SecretRecordDigest?,
        policyDigest: SecretRecordDigest,
        scopeSnapshotDigest: SecretRecordDigest,
        generationID: SecretGenerationID,
        sealedPayloadDigest: SecretRecordDigest,
        recipientEnvelopeDigests: [SecretRecordDigest],
        recoveryEnvelopeDigest: SecretRecordDigest?,
        purgeRequirementDigests: [SecretRecordDigest],
        purgeReceiptDigests: [SecretRecordDigest],
        recoveryAuthorizationDigest: SecretRecordDigest?,
        signerCredentialID: DeviceCredentialID,
        signature: Data
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncContractError.invalidPolicyEpoch
        }
        if policyEpoch == 1, predecessorCommitDigest != nil {
            throw SecretSyncContractError.unexpectedPredecessor
        }
        if policyEpoch > 1, predecessorCommitDigest == nil {
            throw SecretSyncContractError.missingPredecessor
        }
        try SecretSyncContractBounds.requireOpaqueBytes(
            signature,
            field: "transitionCommitSignature"
        )
        self.recordDigest = recordDigest
        self.scopeID = scopeID
        self.policyEpoch = policyEpoch
        self.predecessorCommitDigest = predecessorCommitDigest
        self.policyDigest = policyDigest
        self.scopeSnapshotDigest = scopeSnapshotDigest
        self.generationID = generationID
        self.sealedPayloadDigest = sealedPayloadDigest
        self.recipientEnvelopeDigests = try sortedUniqueDigests(
            recipientEnvelopeDigests,
            field: "recipientEnvelopeDigests"
        )
        self.recoveryEnvelopeDigest = recoveryEnvelopeDigest
        self.purgeRequirementDigests = try sortedUniqueDigests(
            purgeRequirementDigests,
            field: "purgeRequirementDigests",
            allowEmpty: true
        )
        self.purgeReceiptDigests = try sortedUniqueDigests(
            purgeReceiptDigests,
            field: "purgeReceiptDigests",
            allowEmpty: true
        )
        self.recoveryAuthorizationDigest = recoveryAuthorizationDigest
        self.signerCredentialID = signerCredentialID
        self.signature = signature
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest
        case scopeID
        case policyEpoch
        case predecessorCommitDigest
        case policyDigest
        case scopeSnapshotDigest
        case generationID
        case sealedPayloadDigest
        case recipientEnvelopeDigests
        case recoveryEnvelopeDigest
        case purgeRequirementDigests
        case purgeReceiptDigests
        case recoveryAuthorizationDigest
        case signerCredentialID
        case signature
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            recordDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .recordDigest
            ),
            scopeID: container.decode(SecretScopeID.self, forKey: .scopeID),
            policyEpoch: container.decode(UInt64.self, forKey: .policyEpoch),
            predecessorCommitDigest: container.decodeIfPresent(
                SecretRecordDigest.self,
                forKey: .predecessorCommitDigest
            ),
            policyDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .policyDigest
            ),
            scopeSnapshotDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .scopeSnapshotDigest
            ),
            generationID: container.decode(
                SecretGenerationID.self,
                forKey: .generationID
            ),
            sealedPayloadDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .sealedPayloadDigest
            ),
            recipientEnvelopeDigests: container.decode(
                [SecretRecordDigest].self,
                forKey: .recipientEnvelopeDigests
            ),
            recoveryEnvelopeDigest: container.decodeIfPresent(
                SecretRecordDigest.self,
                forKey: .recoveryEnvelopeDigest
            ),
            purgeRequirementDigests: container.decode(
                [SecretRecordDigest].self,
                forKey: .purgeRequirementDigests
            ),
            purgeReceiptDigests: container.decode(
                [SecretRecordDigest].self,
                forKey: .purgeReceiptDigests
            ),
            recoveryAuthorizationDigest: container.decodeIfPresent(
                SecretRecordDigest.self,
                forKey: .recoveryAuthorizationDigest
            ),
            signerCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .signerCredentialID
            ),
            signature: container.decode(Data.self, forKey: .signature)
        )
    }
}
