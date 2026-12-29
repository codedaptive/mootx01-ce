import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncCryptoAdversarialTests {
  @Test("every recipient and recovery HPKE field binds both info and AAD")
  func everyHPKEFieldBindsInfoAndAAD() throws {
    try assertHPKEMutationsFail(
      privateKeyBytes: SecretSyncV1GoldenVectors.recipientPrivateKeyBytes,
      wrapped: SecretSyncV1GoldenVectors.recipientWrappedKey,
      original: SecretSyncV1GoldenVectors.recipientBinding,
      valueOffsets: [50, 92, 130, 144, 182, 224, 232, 274, 296, 304, 356]
    )
    try assertHPKEMutationsFail(
      privateKeyBytes: SecretSyncV1GoldenVectors.recoveryPrivateKeyBytes,
      wrapped: SecretSyncV1GoldenVectors.recoveryWrappedKey,
      original: SecretSyncV1GoldenVectors.recoveryBinding,
      valueOffsets: [45, 87, 125, 139, 177, 219, 227, 269, 297, 305, 357]
    )
  }

  @Test("HPKE rejects role swaps, wrong keys, corrupt wrappers, and bad public keys")
  func hpkeMalformedAndCrossRoleInputsReject() throws {
    // This matrix shares one provider setup so wrapper framing, key mismatch,
    // and public-key encoding failures retain stable lane-specific errors.
    let provider = try SecretSyncHPKEEnvelopeProvider(
      suite: SecretSyncV1GoldenVectors.suite()
    )
    let recipientPrivate = try P256.KeyAgreement.PrivateKey(
      rawRepresentation: SecretSyncV1GoldenVectors.recipientPrivateKeyBytes
    )
    let recoveryPrivate = try P256.KeyAgreement.PrivateKey(
      rawRepresentation: SecretSyncV1GoldenVectors.recoveryPrivateKeyBytes
    )

    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecipientGenerationKey(
        SecretSyncV1GoldenVectors.recoveryWrappedKey,
        using: recipientPrivate,
        context: SecretSyncV1GoldenVectors.recipientContext()
      )
    }
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecoveryGenerationKey(
        SecretSyncV1GoldenVectors.recipientWrappedKey,
        using: recoveryPrivate,
        context: SecretSyncV1GoldenVectors.recoveryContext()
      )
    }
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecipientGenerationKey(
        SecretSyncV1GoldenVectors.recipientWrappedKey,
        using: recoveryPrivate,
        context: SecretSyncV1GoldenVectors.recipientContext()
      )
    }
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecoveryGenerationKey(
        SecretSyncV1GoldenVectors.recoveryWrappedKey,
        using: recipientPrivate,
        context: SecretSyncV1GoldenVectors.recoveryContext()
      )
    }

    for length in [0, 64, 65, 112, 114, 65_536] {
      #expect(throws: SecretSyncV1CryptoError.invalidEnvelope) {
        _ = try provider.openRecipientGenerationKey(
          Data(repeating: 0, count: length),
          using: recipientPrivate,
          context: SecretSyncV1GoldenVectors.recipientContext()
        )
      }
    }

    for offset in [0, 1, 64, 65, 96, 112] {
      var corrupt = SecretSyncV1GoldenVectors.recipientWrappedKey
      corrupt[offset] ^= 0x01
      let expected: SecretSyncV1CryptoError =
        offset < 65
        ? .invalidEnvelope
        : .authenticationFailed
      #expect(throws: expected) {
        _ = try provider.openRecipientGenerationKey(
          corrupt,
          using: recipientPrivate,
          context: SecretSyncV1GoldenVectors.recipientContext()
        )
      }
    }
    #expect(throws: SecretSyncV1CryptoError.invalidEnvelope) {
      _ = try provider.openRecipientGenerationKey(
        SecretSyncV1GoldenVectors.recipientWrappedKey + Data([0]),
        using: recipientPrivate,
        context: SecretSyncV1GoldenVectors.recipientContext()
      )
    }

    let key = SecretSyncGenerationKey.generate()
    let ephemeralPublicKey = P256.KeyAgreement.PrivateKey().publicKey
    for bytes in [
      Data(repeating: 0, count: 64),
      Data([0x02]) + ephemeralPublicKey.x963Representation[1...32],
      ephemeralPublicKey.derRepresentation,
      Data([0x02]) + SecretSyncV1GoldenVectors.recipientPublicKeyBytes.dropFirst(),
      Data([0x04]) + Data(repeating: 0, count: 64),
    ] {
      let descriptor = try SecretSyncV1GoldenVectors.recipientDescriptor(
        bytes: Data(bytes)
      )
      #expect(throws: SecretSyncV1CryptoError.invalidPublicKeyEncoding) {
        _ = try provider.sealGenerationKey(
          key,
          for: descriptor,
          context: SecretSyncV1GoldenVectors.recipientContext()
        )
      }
    }
    let wrongAlgorithm = try SecretSyncV1GoldenVectors.recipientDescriptor(
      algorithm: "p256-compressed"
    )
    #expect(throws: SecretSyncV1CryptoError.invalidPublicKeyEncoding) {
      _ = try provider.sealGenerationKey(
        key,
        for: wrongAlgorithm,
        context: SecretSyncV1GoldenVectors.recipientContext()
      )
    }
  }

  @Test("HPKE role and domain separate an identical key and identifier")
  func identicalKeyAndIdentifierCrossRoleReject() throws {
    // The same key and UUID intentionally remove every discriminator except
    // the typed recipient/recovery domain and fixed role embedded in SSCP.
    let provider = try SecretSyncHPKEEnvelopeProvider(
      suite: SecretSyncV1GoldenVectors.suite()
    )
    let sharedPrivateKey = P256.KeyAgreement.PrivateKey()
    let sharedUUID = UUID(
      uuidString: "12345678-1234-5678-9abc-def012345678"
    )!
    let descriptor = try KeyAgreementPublicKeyDescriptor(
      algorithmIdentifier: SecretSyncAlgorithmRegistry.publicKeyEncoding,
      keyIdentifier: Data("shared-cross-role-key".utf8),
      publicKeyBytes: sharedPrivateKey.publicKey.x963Representation
    )
    let boundContext = try SecretSyncV1GoldenVectors.boundContext()
    let recipientContext = SecretSyncRecipientEnvelopeContext(
      boundContext: boundContext,
      recipientCredentialID: DeviceCredentialID(sharedUUID)
    )
    let recoveryContext = SecretSyncRecoveryEnvelopeContext(
      boundContext: boundContext,
      recoveryRecipientID: sharedUUID
    )
    let generationKey = SecretSyncGenerationKey.generate()

    let recipientWrapped = try provider.sealGenerationKey(
      generationKey,
      for: descriptor,
      context: recipientContext
    )
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecoveryGenerationKey(
        recipientWrapped,
        using: sharedPrivateKey,
        context: recoveryContext
      )
    }

    let recoveryWrapped = try provider.sealRecoveryGenerationKey(
      generationKey,
      for: descriptor,
      context: recoveryContext
    )
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.openRecipientGenerationKey(
        recoveryWrapped,
        using: sharedPrivateKey,
        context: recipientContext
      )
    }
  }

  private func assertHPKEMutationsFail(
    privateKeyBytes: Data,
    wrapped: Data,
    original: Data,
    valueOffsets: [Int]
  ) throws {
    // Each bound value must fail independently in both HPKE lanes: mutated
    // info with original AAD, then original info with mutated AAD.
    let privateKey = try P256.KeyAgreement.PrivateKey(
      rawRepresentation: privateKeyBytes
    )
    let encapsulatedKey = wrapped.prefix(65)
    let ciphertext = wrapped.dropFirst(65)
    for offset in valueOffsets {
      var mutation = original
      mutation[offset] ^= 1

      #expect(throws: (any Error).self) {
        var recipient = try HPKE.Recipient(
          privateKey: privateKey,
          ciphersuite: .P256_SHA256_AES_GCM_256,
          info: mutation,
          encapsulatedKey: Data(encapsulatedKey)
        )
        _ = try recipient.open(
          Data(ciphertext),
          authenticating: original
        )
      }
      #expect(throws: (any Error).self) {
        var recipient = try HPKE.Recipient(
          privateKey: privateKey,
          ciphersuite: .P256_SHA256_AES_GCM_256,
          info: original,
          encapsulatedKey: Data(encapsulatedKey)
        )
        _ = try recipient.open(
          Data(ciphertext),
          authenticating: mutation
        )
      }
    }
  }
}
