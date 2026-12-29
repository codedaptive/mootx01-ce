import Foundation

/// Immutable opaque ciphertext generation.
///
/// The contract binds ciphertext bytes to scope, snapshot, policy, and
/// generation identifiers. It does not expose plaintext or perform crypto.
public struct SealedPayload:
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
    public let formatVersion: UInt16
    public let ciphertextBytes: Data

    public init(
        recordDigest: SecretRecordDigest,
        scopeID: SecretScopeID,
        scopeSnapshotDigest: SecretRecordDigest,
        policyEpoch: UInt64,
        policyDigest: SecretRecordDigest,
        generationID: SecretGenerationID,
        formatVersion: UInt16,
        ciphertextBytes: Data
    ) throws {
        try validateBoundOpaqueRecord(
            policyEpoch: policyEpoch,
            formatVersion: formatVersion,
            bytes: ciphertextBytes,
            field: "ciphertextBytes"
        )
        self.recordDigest = recordDigest
        self.scopeID = scopeID
        self.scopeSnapshotDigest = scopeSnapshotDigest
        self.policyEpoch = policyEpoch
        self.policyDigest = policyDigest
        self.generationID = generationID
        self.formatVersion = formatVersion
        self.ciphertextBytes = ciphertextBytes
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .sealedPayload
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        boundRecordFields(
            scopeID: scopeID,
            scopeSnapshotDigest: scopeSnapshotDigest,
            policyEpoch: policyEpoch,
            policyDigest: policyDigest,
            generationID: generationID,
            formatVersion: formatVersion
        ) + [SecretSyncCanonicalField(tag: 7, value: ciphertextBytes)]
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest
        case scopeID
        case scopeSnapshotDigest
        case policyEpoch
        case policyDigest
        case generationID
        case formatVersion
        case ciphertextBytes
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
            formatVersion: container.decode(UInt16.self, forKey: .formatVersion),
            ciphertextBytes: container.decode(Data.self, forKey: .ciphertextBytes)
        )
    }
}
