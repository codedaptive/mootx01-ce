import Foundation

/// Opaque per-device wrapped access to one sealed generation.
public struct RecipientKeyEnvelope:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let recordDigest: SecretRecordDigest
    public let scopeID: SecretScopeID
    public let scopeSnapshotDigest: SecretRecordDigest
    public let policyEpoch: UInt64
    public let policyDigest: SecretRecordDigest
    public let generationID: SecretGenerationID
    public let recipientCredentialID: DeviceCredentialID
    public let formatVersion: UInt16
    public let wrappedKeyBytes: Data

    public init(
        recordDigest: SecretRecordDigest,
        scopeID: SecretScopeID,
        scopeSnapshotDigest: SecretRecordDigest,
        policyEpoch: UInt64,
        policyDigest: SecretRecordDigest,
        generationID: SecretGenerationID,
        recipientCredentialID: DeviceCredentialID,
        formatVersion: UInt16,
        wrappedKeyBytes: Data
    ) throws {
        try validateBoundOpaqueRecord(
            policyEpoch: policyEpoch,
            formatVersion: formatVersion,
            bytes: wrappedKeyBytes,
            field: "wrappedKeyBytes"
        )
        self.recordDigest = recordDigest
        self.scopeID = scopeID
        self.scopeSnapshotDigest = scopeSnapshotDigest
        self.policyEpoch = policyEpoch
        self.policyDigest = policyDigest
        self.generationID = generationID
        self.recipientCredentialID = recipientCredentialID
        self.formatVersion = formatVersion
        self.wrappedKeyBytes = wrappedKeyBytes
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .recipientKeyEnvelope
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        boundRecordFields(
            scopeID: scopeID,
            scopeSnapshotDigest: scopeSnapshotDigest,
            policyEpoch: policyEpoch,
            policyDigest: policyDigest,
            generationID: generationID,
            formatVersion: formatVersion
        ) + [
            SecretSyncCanonicalField(
                tag: 7,
                value: SecretSyncCanonicalValue.uuid(
                    recipientCredentialID.rawValue
                )
            ),
            SecretSyncCanonicalField(tag: 8, value: wrappedKeyBytes),
        ]
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest
        case scopeID
        case scopeSnapshotDigest
        case policyEpoch
        case policyDigest
        case generationID
        case recipientCredentialID
        case formatVersion
        case wrappedKeyBytes
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            recordDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .recordDigest
            ),
            scopeID: container.decode(SecretScopeID.self, forKey: .scopeID),
            scopeSnapshotDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .scopeSnapshotDigest
            ),
            policyEpoch: container.decode(UInt64.self, forKey: .policyEpoch),
            policyDigest: container.decode(
                SecretRecordDigest.self,
                forKey: .policyDigest
            ),
            generationID: container.decode(
                SecretGenerationID.self,
                forKey: .generationID
            ),
            recipientCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .recipientCredentialID
            ),
            formatVersion: container.decode(UInt16.self, forKey: .formatVersion),
            wrappedKeyBytes: container.decode(Data.self, forKey: .wrappedKeyBytes)
        )
    }
}
