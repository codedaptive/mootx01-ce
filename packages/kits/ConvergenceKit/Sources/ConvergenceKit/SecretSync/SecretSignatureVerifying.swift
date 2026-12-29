import Foundation

/// Signature-verification seam.
///
/// The verifier receives canonical bytes and a public descriptor. This
/// protocol does not select an algorithm or provide an implementation.
public protocol SecretSignatureVerifying: Sendable {
    func verify(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool
}
