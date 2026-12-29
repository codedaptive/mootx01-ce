import Foundation

/// Immutable instruction requiring one credential holder to purge exact
/// artifact categories for a superseded plaintext generation.
public struct PurgeRequirement:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let recordDigest: SecretRecordDigest
    public let scopeID: SecretScopeID
    public let policyEpoch: UInt64
    public let policyDigest: SecretRecordDigest
    public let supersededGenerationID: SecretGenerationID
    public let replacementGenerationID: SecretGenerationID
    public let targetCredentialID: DeviceCredentialID
    public let requiredCategories: [PurgeArtifactCategory]

    public init(
        recordDigest: SecretRecordDigest,
        scopeID: SecretScopeID,
        policyEpoch: UInt64,
        policyDigest: SecretRecordDigest,
        supersededGenerationID: SecretGenerationID,
        replacementGenerationID: SecretGenerationID,
        targetCredentialID: DeviceCredentialID,
        requiredCategories: [PurgeArtifactCategory]
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncContractError.invalidPolicyEpoch
        }
        self.recordDigest = recordDigest
        self.scopeID = scopeID
        self.policyEpoch = policyEpoch
        self.policyDigest = policyDigest
        self.supersededGenerationID = supersededGenerationID
        self.replacementGenerationID = replacementGenerationID
        self.targetCredentialID = targetCredentialID
        self.requiredCategories = try sortedUniqueCategories(
            requiredCategories,
            field: "requiredCategories"
        )
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .purgeRequirement
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uint64(policyEpoch)
            ),
            SecretSyncCanonicalField(tag: 3, value: policyDigest.bytes),
            SecretSyncCanonicalField(
                tag: 4,
                value: SecretSyncCanonicalValue.uuid(
                    supersededGenerationID.rawValue
                )
            ),
            SecretSyncCanonicalField(
                tag: 5,
                value: SecretSyncCanonicalValue.uuid(
                    replacementGenerationID.rawValue
                )
            ),
            SecretSyncCanonicalField(
                tag: 6,
                value: SecretSyncCanonicalValue.uuid(targetCredentialID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 7,
                value: try SecretSyncCanonicalValue.sequence(
                    requiredCategories.map {
                        SecretSyncCanonicalValue.string($0.rawValue)
                    }
                )
            ),
        ]
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest
        case scopeID
        case policyEpoch
        case policyDigest
        case supersededGenerationID
        case replacementGenerationID
        case targetCredentialID
        case requiredCategories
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
            targetCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .targetCredentialID
            ),
            requiredCategories: container.decode(
                [PurgeArtifactCategory].self,
                forKey: .requiredCategories
            )
        )
    }
}
