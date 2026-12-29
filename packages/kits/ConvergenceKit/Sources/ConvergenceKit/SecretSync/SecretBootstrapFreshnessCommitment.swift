import Foundation

/// Commitment supplied by a source independent of the local hydrated store.
public struct SecretBootstrapFreshnessCommitment:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let scopeID: SecretScopeID
    public let latestPolicyEpoch: UInt64
    public let headCommitDigest: SecretRecordDigest
    public let policyDigest: SecretRecordDigest

    public init(
        scopeID: SecretScopeID,
        latestPolicyEpoch: UInt64,
        headCommitDigest: SecretRecordDigest,
        policyDigest: SecretRecordDigest
    ) throws {
        guard latestPolicyEpoch > 0 else {
            throw SecretSyncContractError.invalidPolicyEpoch
        }
        self.scopeID = scopeID
        self.latestPolicyEpoch = latestPolicyEpoch
        self.headCommitDigest = headCommitDigest
        self.policyDigest = policyDigest
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .bootstrapFreshnessCommitment
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uint64(latestPolicyEpoch)
            ),
            SecretSyncCanonicalField(tag: 3, value: headCommitDigest.bytes),
            SecretSyncCanonicalField(tag: 4, value: policyDigest.bytes),
        ]
    }

    private enum CodingKeys: String, CodingKey {
        case scopeID
        case latestPolicyEpoch
        case headCommitDigest
        case policyDigest
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            scopeID: container.decode(SecretScopeID.self, forKey: .scopeID),
            latestPolicyEpoch: container.decode(
                UInt64.self,
                forKey: .latestPolicyEpoch
            ),
            headCommitDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .headCommitDigest
            ),
            policyDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .policyDigest
            )
        )
    }
}
