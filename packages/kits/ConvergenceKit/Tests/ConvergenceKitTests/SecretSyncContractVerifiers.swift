// Shared test setup for the SecretSyncContractTests files: the signature verifiers and digesters they inject.
import Foundation
@testable import ConvergenceKit

struct TestSignatureVerifier: SecretSignatureVerifying {
    let acceptedSignatures: Set<Data>

    func verify(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        acceptedSignatures.contains(signature)
            && !canonicalBytes.isEmpty
            && !signingPublicKey.publicKeyBytes.isEmpty
    }
}

struct BindingSignatureVerifier: SecretSignatureVerifying {
    let acceptedBytesBySignature: [Data: Data]

    func verify(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        acceptedBytesBySignature[signature] == canonicalBytes
            && !signingPublicKey.publicKeyBytes.isEmpty
    }
}

struct TestDigesting: SecretSyncDigesting {
    let mappings: [Data: SecretRecordDigest]

    func digest(canonicalBytes: Data) throws -> SecretRecordDigest {
        try mappings[canonicalBytes]
            ?? SecretRecordDigest(
                bytes: Data(
                    repeating: 0xFF,
                    count: SecretRecordDigest.byteCount
                )
            )
    }
}

struct ConstantDigesting: SecretSyncDigesting {
    let value: SecretRecordDigest

    func digest(canonicalBytes: Data) throws -> SecretRecordDigest {
        value
    }
}
