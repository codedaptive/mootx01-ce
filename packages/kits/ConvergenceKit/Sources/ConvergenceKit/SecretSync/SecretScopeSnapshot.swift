import Foundation

/// Exact, product-supplied membership snapshot for one Secret scope.
///
/// ConvergenceKit stores and validates the supplied set; it never derives a
/// product tree or silently includes future records.
public struct SecretScopeSnapshot:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let scopeID: SecretScopeID
    public let rootRecordID: UUID
    public let memberRecordIDs: [UUID]
    public let snapshotDigest: SecretRecordDigest

    public init(
        scopeID: SecretScopeID,
        rootRecordID: UUID,
        memberRecordIDs: [UUID],
        snapshotDigest: SecretRecordDigest
    ) throws {
        self.scopeID = scopeID
        self.rootRecordID = rootRecordID
        self.memberRecordIDs = try SecretSyncContractBounds.sortedUniqueUUIDs(
            memberRecordIDs,
            field: "memberRecordIDs"
        )
        self.snapshotDigest = snapshotDigest
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .secretScopeSnapshot
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uuid(rootRecordID)
            ),
            SecretSyncCanonicalField(
                tag: 3,
                value: try SecretSyncCanonicalValue.sequence(
                    memberRecordIDs.map(SecretSyncCanonicalValue.uuid)
                )
            ),
        ]
    }

    private enum CodingKeys: String, CodingKey {
        case scopeID
        case rootRecordID
        case memberRecordIDs
        case snapshotDigest
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            scopeID: container.decode(SecretScopeID.self, forKey: .scopeID),
            rootRecordID: container.decode(UUID.self, forKey: .rootRecordID),
            memberRecordIDs: container.decode([UUID].self, forKey: .memberRecordIDs),
            snapshotDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .snapshotDigest
            )
        )
    }
}
