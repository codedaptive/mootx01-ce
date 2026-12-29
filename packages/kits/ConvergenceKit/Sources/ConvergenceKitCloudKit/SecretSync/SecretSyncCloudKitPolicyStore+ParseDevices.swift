// Canonical parsers for device trust records and device credentials.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    func parseTrustRecord(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> DeviceTrustRecord {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .deviceTrustRecord,
            required: Array(1...5).map(UInt16.init)
        )
        guard let state = DeviceTrustState(rawValue: try fields.string(4)) else {
            throw U5CanonicalError.invalid
        }
        let parsed = try DeviceTrustRecord(
            recordDigest: value.digest,
            credentialDigest: fields.digest(1),
            deviceID: TrustedDeviceID(fields.uuid(2)),
            credentialID: DeviceCredentialID(fields.uuid(3)),
            trustState: state,
            effectivePolicyEpoch: fields.uint64(5)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parseCredential(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> TrustedDeviceCredential {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .trustedDeviceCredential,
            required: Array(1...11).map(UInt16.init),
            optional: [12]
        )
        let proofBytes = try fields.data(11)
        let proofDocument = try SecretSyncCanonicalEncoding.decode(
            proofBytes,
            expectedDomain: .deviceEnrollmentProof
        )
        let proofTags = Set(proofDocument.fields.map(\.tag))
        let proofFields: U5CanonicalFields
        let provenance: DeviceCredentialEnrollmentProvenance
        if proofTags == Set([1, 2, 3, 4, 5]) {
            proofFields = try U5CanonicalFields(
                proofBytes,
                domain: .deviceEnrollmentProof,
                required: [1, 2, 3, 4, 5]
            )
            provenance = .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(proofFields.uuid(5)),
                    signature: fields.data(12)
                )
            )
        } else if proofTags == Set([1, 2, 3, 4, 6, 7]) {
            guard fields.optionalData(12) == nil else {
                throw U5CanonicalError.invalid
            }
            proofFields = try U5CanonicalFields(
                proofBytes,
                domain: .deviceEnrollmentProof,
                required: [1, 2, 3, 4, 6, 7]
            )
            provenance = .globalRecovery(
                GlobalRecoveryEnrollmentAuthority(
                    requestID: try proofFields.uuid(6),
                    recoveryRecipientID: try proofFields.uuid(7)
                )
            )
        } else {
            throw U5CanonicalError.invalid
        }
        guard let status = TrustedDeviceCredentialStatus(
            rawValue: try fields.string(4)
        ) else {
            throw U5CanonicalError.invalid
        }
        let parsed = try TrustedDeviceCredential(
            deviceID: TrustedDeviceID(fields.uuid(1)),
            credentialID: DeviceCredentialID(fields.uuid(2)),
            credentialVersion: fields.uint16(3),
            status: status,
            signingPublicKey: SigningPublicKeyDescriptor(
                algorithmIdentifier: fields.string(5),
                keyIdentifier: fields.data(6),
                publicKeyBytes: fields.data(7)
            ),
            keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
                algorithmIdentifier: fields.string(8),
                keyIdentifier: fields.data(9),
                publicKeyBytes: fields.data(10)
            ),
            enrollmentProof: DeviceCredentialEnrollmentProof(
                challengeID: proofFields.uuid(1),
                challengeBytes: proofFields.data(2),
                signingProofBytes: proofFields.data(3),
                keyAgreementProofBytes: proofFields.data(4),
                provenance: provenance
            )
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }
}
