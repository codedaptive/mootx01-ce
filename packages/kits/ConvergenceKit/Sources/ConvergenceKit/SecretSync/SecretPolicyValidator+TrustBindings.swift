import Foundation

extension SecretPolicyValidator {
    static func validateTrustBindings(
        _ records: [DeviceTrustRecord],
        expectedDigests: [SecretRecordDigest],
        at policyEpoch: UInt64,
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        digester: any SecretSyncDigesting
    ) throws -> [DeviceCredentialID: DeviceTrustRecord] {
        let suppliedDigests = records.map(\.recordDigest).sorted {
            $0.bytes.lexicographicallyPrecedes($1.bytes)
        }
        guard suppliedDigests == expectedDigests else {
            throw SecretPolicyValidationError.trustRecordSetMismatch
        }

        var recordsByID: [DeviceCredentialID: DeviceTrustRecord] = [:]
        for record in records {
            guard record.effectivePolicyEpoch <= policyEpoch else {
                throw SecretPolicyValidationError.trustRecordNotEffective
            }
            guard recordsByID[record.credentialID] == nil else {
                throw SecretPolicyValidationError.duplicateTrustRecord
            }
            try requireDigest(
                record,
                expected: record.recordDigest,
                domain: .deviceTrustRecord,
                digester: digester
            )
            if let credential = credentialsByID[record.credentialID] {
                guard credential.deviceID == record.deviceID else {
                    throw SecretPolicyValidationError.trustedDeviceMismatch
                }
                if credential.status == .active {
                    guard
                        try digester.digest(
                            canonicalBytes: credential.canonicalBytes()
                        ) == record.credentialDigest
                    else {
                        throw SecretPolicyValidationError.trustedDeviceMismatch
                    }
                }
            }
            recordsByID[record.credentialID] = record
        }
        return recordsByID
    }

    static func validateTrustMonotonicity(
        current: [DeviceCredentialID: DeviceTrustRecord],
        candidate: [DeviceCredentialID: DeviceTrustRecord]
    ) throws {
        guard Set(current.keys).isSubset(of: Set(candidate.keys)) else {
            throw SecretPolicyValidationError.staleTrustRecord
        }
        for (credentialID, candidateRecord) in candidate {
            guard let currentRecord = current[credentialID] else {
                continue
            }
            guard
                candidateRecord.deviceID == currentRecord.deviceID,
                candidateRecord.credentialDigest == currentRecord.credentialDigest
            else {
                throw SecretPolicyValidationError.trustedDeviceMismatch
            }
            guard
                candidateRecord.effectivePolicyEpoch
                    >= currentRecord.effectivePolicyEpoch
            else {
                throw SecretPolicyValidationError.staleTrustRecord
            }
            if candidateRecord.effectivePolicyEpoch
                == currentRecord.effectivePolicyEpoch
            {
                guard candidateRecord.recordDigest == currentRecord.recordDigest else {
                    throw SecretPolicyValidationError.staleTrustRecord
                }
            }
            if currentRecord.trustState == .revoked,
               candidateRecord.trustState != .revoked {
                throw SecretPolicyValidationError.revokedCredentialReplay
            }
        }
    }
}
