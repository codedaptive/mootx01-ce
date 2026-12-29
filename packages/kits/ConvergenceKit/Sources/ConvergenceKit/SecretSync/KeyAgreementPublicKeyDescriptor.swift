import Foundation

/// Public key-agreement descriptor, kept type-distinct from signing keys.
public struct KeyAgreementPublicKeyDescriptor: Sendable, Codable, Hashable {
    public let algorithmIdentifier: String
    public let keyIdentifier: Data
    public let publicKeyBytes: Data

    public init(
        algorithmIdentifier: String,
        keyIdentifier: Data,
        publicKeyBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireAlgorithmIdentifier(algorithmIdentifier)
        try SecretSyncContractBounds.requireOpaqueBytes(
            keyIdentifier,
            field: "keyAgreementKeyIdentifier"
        )
        try SecretSyncContractBounds.requireOpaqueBytes(
            publicKeyBytes,
            field: "keyAgreementPublicKeyBytes"
        )
        self.algorithmIdentifier = algorithmIdentifier
        self.keyIdentifier = keyIdentifier
        self.publicKeyBytes = publicKeyBytes
    }

    private enum CodingKeys: String, CodingKey {
        case algorithmIdentifier
        case keyIdentifier
        case publicKeyBytes
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            algorithmIdentifier: container.decode(
                String.self,
                forKey: .algorithmIdentifier
            ),
            keyIdentifier: container.decode(Data.self, forKey: .keyIdentifier),
            publicKeyBytes: container.decode(Data.self, forKey: .publicKeyBytes)
        )
    }
}
