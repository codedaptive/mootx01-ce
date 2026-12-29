import Foundation

/// Opaque proof-of-possession and typed policy-authority evidence for enrollment.
public struct DeviceCredentialEnrollmentProof:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let challengeID: UUID
    public let challengeBytes: Data
    public let signingProofBytes: Data
    public let keyAgreementProofBytes: Data
    public let provenance: DeviceCredentialEnrollmentProvenance

    public var trustedDeviceAuthority: TrustedDeviceEnrollmentAuthority? {
        guard case .trustedDevice(let value) = provenance else { return nil }
        return value
    }

    public var globalRecoveryAuthority: GlobalRecoveryEnrollmentAuthority? {
        guard case .globalRecovery(let value) = provenance else { return nil }
        return value
    }

    public init(
        challengeID: UUID,
        challengeBytes: Data,
        signingProofBytes: Data,
        keyAgreementProofBytes: Data,
        provenance: DeviceCredentialEnrollmentProvenance
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            challengeBytes,
            field: "challengeBytes"
        )
        try SecretSyncContractBounds.requireOpaqueBytes(
            signingProofBytes,
            field: "signingProofBytes"
        )
        try SecretSyncContractBounds.requireOpaqueBytes(
            keyAgreementProofBytes,
            field: "keyAgreementProofBytes"
        )
        self.challengeID = challengeID
        self.challengeBytes = challengeBytes
        self.signingProofBytes = signingProofBytes
        self.keyAgreementProofBytes = keyAgreementProofBytes
        self.provenance = provenance
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .deviceEnrollmentProof
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        var fields = [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(challengeID)
            ),
            SecretSyncCanonicalField(tag: 2, value: challengeBytes),
            SecretSyncCanonicalField(tag: 3, value: signingProofBytes),
            SecretSyncCanonicalField(tag: 4, value: keyAgreementProofBytes),
        ]
        switch provenance {
        case .trustedDevice(let authority):
            fields.append(
                SecretSyncCanonicalField(
                    tag: 5,
                    value: SecretSyncCanonicalValue.uuid(
                        authority.credentialID.rawValue
                    )
                )
            )
        case .globalRecovery(let authority):
            fields.append(
                SecretSyncCanonicalField(
                    tag: 6,
                    value: SecretSyncCanonicalValue.uuid(authority.requestID)
                )
            )
            fields.append(
                SecretSyncCanonicalField(
                    tag: 7,
                    value: SecretSyncCanonicalValue.uuid(
                        authority.recoveryRecipientID
                    )
                )
            )
        }
        return fields
    }

    private enum CodingKeys: String, CodingKey {
        case challengeID
        case challengeBytes
        case signingProofBytes
        case keyAgreementProofBytes
        case provenance
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            challengeID: container.decode(UUID.self, forKey: .challengeID),
            challengeBytes: container.decode(Data.self, forKey: .challengeBytes),
            signingProofBytes: container.decode(Data.self, forKey: .signingProofBytes),
            keyAgreementProofBytes: container.decode(
                Data.self,
                forKey: .keyAgreementProofBytes
            ),
            provenance: container.decode(
                DeviceCredentialEnrollmentProvenance.self,
                forKey: .provenance
            )
        )
    }
}
