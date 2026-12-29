import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncHPKEEnvelopeProvider {
  /// Wraps one 256-bit generation key for the break-glass recipient.
  public func sealRecoveryGenerationKey(
    _ generationKey: SecretSyncGenerationKey,
    for recoveryPublicKey: KeyAgreementPublicKeyDescriptor,
    context: SecretSyncRecoveryEnvelopeContext
  ) throws -> Data {
    let publicKey = try Self.publicKey(from: recoveryPublicKey)
    let bindingBytes = try Self.recoveryBinding(context)
    return try Self.seal(
      generationKey,
      for: publicKey,
      bindingBytes: bindingBytes
    )
  }

  /// Opens one recovery envelope into an opaque generation key.
  public func openRecoveryGenerationKey(
    _ wrappedKeyBytes: Data,
    using privateKey: P256.KeyAgreement.PrivateKey,
    context: SecretSyncRecoveryEnvelopeContext
  ) throws -> SecretSyncGenerationKey {
    let bindingBytes = try Self.recoveryBinding(context)
    return try Self.open(
      wrappedKeyBytes,
      using: privateKey,
      bindingBytes: bindingBytes
    )
  }

  private static func recoveryBinding(
    _ context: SecretSyncRecoveryEnvelopeContext
  ) throws -> Data {
    do {
      return try SecretSyncV1Binding.recoveryBytes(context: context)
    } catch {
      throw SecretSyncV1CryptoError.invalidBinding
    }
  }
}
