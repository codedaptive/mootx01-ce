import Foundation

/// Immutable device credential with distinct signing and agreement roles.
public struct TrustedDeviceCredential:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let deviceID: TrustedDeviceID
    public let credentialID: DeviceCredentialID
    public let credentialVersion: UInt16
    public let status: TrustedDeviceCredentialStatus
    public let signingPublicKey: SigningPublicKeyDescriptor
    public let keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor
    public let enrollmentProof: DeviceCredentialEnrollmentProof

    public init(
        deviceID: TrustedDeviceID,
        credentialID: DeviceCredentialID,
        credentialVersion: UInt16,
        status: TrustedDeviceCredentialStatus,
        signingPublicKey: SigningPublicKeyDescriptor,
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor,
        enrollmentProof: DeviceCredentialEnrollmentProof
    ) throws {
        guard credentialVersion > 0 else {
            throw SecretSyncContractError.invalidCredentialVersion
        }
        guard
            signingPublicKey.keyIdentifier != keyAgreementPublicKey.keyIdentifier,
            signingPublicKey.publicKeyBytes != keyAgreementPublicKey.publicKeyBytes
        else {
            throw SecretSyncContractError.keyRoleReuse
        }
        if let authority = enrollmentProof.trustedDeviceAuthority,
           authority.credentialID == credentialID {
            throw SecretSyncContractError.selfAuthorizedEnrollment
        }

        self.deviceID = deviceID
        self.credentialID = credentialID
        self.credentialVersion = credentialVersion
        self.status = status
        self.signingPublicKey = signingPublicKey
        self.keyAgreementPublicKey = keyAgreementPublicKey
        self.enrollmentProof = enrollmentProof
    }

    private enum CodingKeys: String, CodingKey {
        case deviceID
        case credentialID
        case credentialVersion
        case status
        case signingPublicKey
        case keyAgreementPublicKey
        case enrollmentProof
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            deviceID: container.decode(TrustedDeviceID.self, forKey: .deviceID),
            credentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .credentialID
            ),
            credentialVersion: container.decode(
                UInt16.self,
                forKey: .credentialVersion
            ),
            status: container.decode(
                TrustedDeviceCredentialStatus.self,
                forKey: .status
            ),
            signingPublicKey: container.decode(
                SigningPublicKeyDescriptor.self,
                forKey: .signingPublicKey
            ),
            keyAgreementPublicKey: container.decode(
                KeyAgreementPublicKeyDescriptor.self,
                forKey: .keyAgreementPublicKey
            ),
            enrollmentProof: container.decode(
                DeviceCredentialEnrollmentProof.self,
                forKey: .enrollmentProof
            )
        )
    }
}
