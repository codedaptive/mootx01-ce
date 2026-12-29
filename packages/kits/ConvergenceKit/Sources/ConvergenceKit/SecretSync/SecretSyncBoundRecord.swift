import Foundation

func validateBoundOpaqueRecord(
    policyEpoch: UInt64,
    formatVersion: UInt16,
    bytes: Data,
    field: String
) throws {
    guard policyEpoch > 0 else {
        throw SecretSyncContractError.invalidPolicyEpoch
    }
    guard formatVersion == 1 else {
        throw SecretSyncContractError.unsupportedSchemaVersion(formatVersion)
    }
    try SecretSyncContractBounds.requireOpaqueBytes(bytes, field: field)
}

func boundRecordFields(
    scopeID: SecretScopeID,
    scopeSnapshotDigest: SecretRecordDigest,
    policyEpoch: UInt64,
    policyDigest: SecretRecordDigest,
    generationID: SecretGenerationID,
    formatVersion: UInt16
) -> [SecretSyncCanonicalField] {
    [
        SecretSyncCanonicalField(
            tag: 1,
            value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
        ),
        SecretSyncCanonicalField(tag: 2, value: scopeSnapshotDigest.bytes),
        SecretSyncCanonicalField(
            tag: 3,
            value: SecretSyncCanonicalValue.uint64(policyEpoch)
        ),
        SecretSyncCanonicalField(tag: 4, value: policyDigest.bytes),
        SecretSyncCanonicalField(
            tag: 5,
            value: SecretSyncCanonicalValue.uuid(generationID.rawValue)
        ),
        SecretSyncCanonicalField(
            tag: 6,
            value: SecretSyncCanonicalValue.uint16(formatVersion)
        ),
    ]
}
