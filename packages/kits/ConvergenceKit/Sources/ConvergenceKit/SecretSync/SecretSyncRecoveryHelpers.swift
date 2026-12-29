import Foundation

func recoverySigningDescriptor(
    _ value: SigningPublicKeyDescriptor
) throws -> Data {
    try SecretSyncCanonicalValue.sequence([
        SecretSyncCanonicalValue.string(value.algorithmIdentifier),
        value.keyIdentifier,
        value.publicKeyBytes,
    ])
}

func recoveryAgreementDescriptor(
    _ value: KeyAgreementPublicKeyDescriptor
) throws -> Data {
    try SecretSyncCanonicalValue.sequence([
        SecretSyncCanonicalValue.string(value.algorithmIdentifier),
        value.keyIdentifier,
        value.publicKeyBytes,
    ])
}
