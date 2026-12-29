import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncHPKEEnvelopeProvider {
  /// Wraps one 256-bit generation key for a routine recipient.
  public func sealGenerationKey(
    _ generationKey: SecretSyncGenerationKey,
    for recipientPublicKey: KeyAgreementPublicKeyDescriptor,
    context: SecretSyncRecipientEnvelopeContext
  ) throws -> Data {
    let publicKey = try Self.publicKey(from: recipientPublicKey)
    let bindingBytes = try Self.recipientBinding(context)
    return try Self.seal(
      generationKey,
      for: publicKey,
      bindingBytes: bindingBytes
    )
  }

  /// Opens one routine-recipient envelope into an opaque generation key.
  public func openRecipientGenerationKey(
    _ wrappedKeyBytes: Data,
    using privateKey: P256.KeyAgreement.PrivateKey,
    context: SecretSyncRecipientEnvelopeContext
  ) throws -> SecretSyncGenerationKey {
    let bindingBytes = try Self.recipientBinding(context)
    return try Self.open(
      wrappedKeyBytes,
      using: privateKey,
      bindingBytes: bindingBytes
    )
  }

  private static func recipientBinding(
    _ context: SecretSyncRecipientEnvelopeContext
  ) throws -> Data {
    do {
      return try SecretSyncV1Binding.recipientBytes(context: context)
    } catch {
      throw SecretSyncV1CryptoError.invalidBinding
    }
  }
}
