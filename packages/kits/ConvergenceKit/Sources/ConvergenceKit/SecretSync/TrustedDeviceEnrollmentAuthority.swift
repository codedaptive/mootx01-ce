import Foundation

/// Normal enrollment authority supplied by an already-trusted credential.
public struct TrustedDeviceEnrollmentAuthority:
    Sendable,
    Codable,
    Hashable
{
    public let credentialID: DeviceCredentialID
    public let signature: Data

    public init(credentialID: DeviceCredentialID, signature: Data) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            signature,
            field: "enrollmentAuthoritySignature"
        )
        self.credentialID = credentialID
        self.signature = signature
    }

    private enum CodingKeys: String, CodingKey {
        case credentialID
        case signature
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            credentialID: container.decode(
                DeviceCredentialID.self,
                forKey: .credentialID
            ),
            signature: container.decode(Data.self, forKey: .signature)
        )
    }
}
