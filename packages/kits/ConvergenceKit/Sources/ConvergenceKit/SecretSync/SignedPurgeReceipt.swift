import Foundation

/// Signed, content-addressed evidence for one purge requirement.
public struct SignedPurgeReceipt:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let recordDigest: SecretRecordDigest
    public let requirementDigest: SecretRecordDigest
    public let scopeID: SecretScopeID
    public let policyEpoch: UInt64
    public let policyDigest: SecretRecordDigest
    public let supersededGenerationID: SecretGenerationID
    public let replacementGenerationID: SecretGenerationID
    public let respondingCredentialID: DeviceCredentialID
    public let coveredCategories: [PurgeArtifactCategory]
    public let status: PurgeReceiptStatus
    public let signerCredentialID: DeviceCredentialID
    public let signature: Data

    public init(
        recordDigest: SecretRecordDigest,
        requirementDigest: SecretRecordDigest,
        scopeID: SecretScopeID,
        policyEpoch: UInt64,
        policyDigest: SecretRecordDigest,
        supersededGenerationID: SecretGenerationID,
        replacementGenerationID: SecretGenerationID,
        respondingCredentialID: DeviceCredentialID,
        coveredCategories: [PurgeArtifactCategory],
        status: PurgeReceiptStatus,
        signerCredentialID: DeviceCredentialID,
        signature: Data
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncContractError.invalidPolicyEpoch
        }
        try SecretSyncContractBounds.requireOpaqueBytes(
            signature,
            field: "purgeReceiptSignature"
        )
        self.recordDigest = recordDigest
        self.requirementDigest = requirementDigest
        self.scopeID = scopeID
        self.policyEpoch = policyEpoch
        self.policyDigest = policyDigest
        self.supersededGenerationID = supersededGenerationID
        self.replacementGenerationID = replacementGenerationID
        self.respondingCredentialID = respondingCredentialID
        self.coveredCategories = try sortedUniqueCategories(
            coveredCategories,
            field: "coveredCategories"
        )
        self.status = status
        self.signerCredentialID = signerCredentialID
        self.signature = signature
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest
        case requirementDigest
        case scopeID
        case policyEpoch
        case policyDigest
        case supersededGenerationID
        case replacementGenerationID
        case respondingCredentialID
        case coveredCategories
        case status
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
            requirementDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .requirementDigest
            ),
            scopeID: container.decode(SecretScopeID.self, forKey: .scopeID),
            policyEpoch: container.decode(UInt64.self, forKey: .policyEpoch),
            policyDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .policyDigest
            ),
            supersededGenerationID: container.decode(
                SecretGenerationID.self,
                forKey: .supersededGenerationID
            ),
            replacementGenerationID: container.decode(
                SecretGenerationID.self,
                forKey: .replacementGenerationID
            ),
            respondingCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .respondingCredentialID
            ),
            coveredCategories: container.decode(
                [PurgeArtifactCategory].self,
                forKey: .coveredCategories
            ),
            status: container.decode(PurgeReceiptStatus.self, forKey: .status),
            signerCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .signerCredentialID
            ),
            signature: container.decode(Data.self, forKey: .signature)
        )
    }
}
