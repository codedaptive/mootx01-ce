import Foundation

/// Immutable authorization policy for one monotonically increasing epoch.
public struct SecretPolicyEpoch:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let schemaVersion: UInt16
    public let epoch: UInt64
    public let predecessorPolicyDigest: SecretRecordDigest?
    public let scopeSnapshot: SecretScopeSnapshot
    public let generationID: SecretGenerationID
    public let authorizedRecipientCredentialIDs: [DeviceCredentialID]
    public let trustedDeviceRecordDigests: [SecretRecordDigest]
    public let recoveryRecipient: RecoveryRecipientDescriptor?
    public let signerCredentialID: DeviceCredentialID

    public init(
        schemaVersion: UInt16 = SecretSyncCanonicalEncoding.schemaVersion,
        epoch: UInt64,
        predecessorPolicyDigest: SecretRecordDigest?,
        scopeSnapshot: SecretScopeSnapshot,
        generationID: SecretGenerationID,
        authorizedRecipientCredentialIDs: [DeviceCredentialID],
        trustedDeviceRecordDigests: [SecretRecordDigest],
        recoveryRecipient: RecoveryRecipientDescriptor?,
        signerCredentialID: DeviceCredentialID
    ) throws {
        guard schemaVersion == SecretSyncCanonicalEncoding.schemaVersion else {
            throw SecretSyncContractError.unsupportedSchemaVersion(schemaVersion)
        }
        guard epoch > 0 else {
            throw SecretSyncContractError.invalidPolicyEpoch
        }
        if epoch == 1, predecessorPolicyDigest != nil {
            throw SecretSyncContractError.unexpectedPredecessor
        }
        if epoch > 1, predecessorPolicyDigest == nil {
            throw SecretSyncContractError.missingPredecessor
        }

        let sortedRecipientUUIDs = try SecretSyncContractBounds.sortedUniqueUUIDs(
            authorizedRecipientCredentialIDs.map(\.rawValue),
            field: "authorizedRecipientCredentialIDs"
        )
        if let recoveryRecipient,
           sortedRecipientUUIDs.contains(recoveryRecipient.recoveryRecipientID)
        {
            throw SecretSyncContractError.recoveryRecipientIsRoutineRecipient
        }

        self.schemaVersion = schemaVersion
        self.epoch = epoch
        self.predecessorPolicyDigest = predecessorPolicyDigest
        self.scopeSnapshot = scopeSnapshot
        self.generationID = generationID
        self.authorizedRecipientCredentialIDs = sortedRecipientUUIDs.map {
            DeviceCredentialID($0)
        }
        self.trustedDeviceRecordDigests = try sortedUniquePolicyDigests(
            trustedDeviceRecordDigests
        )
        self.recoveryRecipient = recoveryRecipient
        self.signerCredentialID = signerCredentialID
    }

    private enum CodingKeys: String, CodingKey {
        case schemaVersion
        case epoch
        case predecessorPolicyDigest
        case scopeSnapshot
        case generationID
        case authorizedRecipientCredentialIDs
        case trustedDeviceRecordDigests
        case recoveryRecipient
        case signerCredentialID
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            schemaVersion: container.decode(UInt16.self, forKey: .schemaVersion),
            epoch: container.decode(UInt64.self, forKey: .epoch),
            predecessorPolicyDigest: container.decodeIfPresent(
                SecretRecordDigest.self,
                forKey: .predecessorPolicyDigest
            ),
            scopeSnapshot: container.decode(
                SecretScopeSnapshot.self,
                forKey: .scopeSnapshot
            ),
            generationID: container.decode(
                SecretGenerationID.self,
                forKey: .generationID
            ),
            authorizedRecipientCredentialIDs: container.decode(
                [DeviceCredentialID].self,
                forKey: .authorizedRecipientCredentialIDs
            ),
            trustedDeviceRecordDigests: container.decode(
                [SecretRecordDigest].self,
                forKey: .trustedDeviceRecordDigests
            ),
            recoveryRecipient: container.decodeIfPresent(
                RecoveryRecipientDescriptor.self,
                forKey: .recoveryRecipient
            ),
            signerCredentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .signerCredentialID
            )
        )
    }
}

private func sortedUniquePolicyDigests(
    _ values: [SecretRecordDigest]
) throws -> [SecretRecordDigest] {
    guard !values.isEmpty else {
        throw SecretSyncContractError.emptySet(
            field: "trustedDeviceRecordDigests"
        )
    }
    let sorted = values.sorted {
        $0.bytes.lexicographicallyPrecedes($1.bytes)
    }
    for index in sorted.indices.dropFirst() where sorted[index] == sorted[index - 1] {
        throw SecretSyncContractError.duplicateIdentifier(
            field: "trustedDeviceRecordDigests"
        )
    }
    return sorted
}
