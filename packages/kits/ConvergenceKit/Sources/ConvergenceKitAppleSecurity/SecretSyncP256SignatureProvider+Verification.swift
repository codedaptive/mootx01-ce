import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncP256SignatureProvider {
  /// Verifies one exact raw64 low-S signature and exact X9.63 public key.
  public func verify(
    signature: Data,
    canonicalBytes: Data,
    signingPublicKey: SigningPublicKeyDescriptor
  ) throws -> Bool {
    let publicKey = try Self.publicKey(from: signingPublicKey)
    try Self.validateRawSignature(signature)
    let parsed: P256.Signing.ECDSASignature
    do {
      parsed = try P256.Signing.ECDSASignature(
        rawRepresentation: signature
      )
    } catch {
      throw SecretSyncV1CryptoError.invalidSignatureEncoding
    }
    return publicKey.isValidSignature(parsed, for: canonicalBytes)
  }

  private static func publicKey(
    from descriptor: SigningPublicKeyDescriptor
  ) throws -> P256.Signing.PublicKey {
    guard
      descriptor.algorithmIdentifier
        == SecretSyncAlgorithmRegistry.publicKeyEncoding,
      descriptor.publicKeyBytes.count == 65,
      descriptor.publicKeyBytes.first == 0x04
    else {
      throw SecretSyncV1CryptoError.invalidPublicKeyEncoding
    }
    do {
      return try P256.Signing.PublicKey(
        x963Representation: descriptor.publicKeyBytes
      )
    } catch {
      throw SecretSyncV1CryptoError.invalidPublicKeyEncoding
    }
  }
}
