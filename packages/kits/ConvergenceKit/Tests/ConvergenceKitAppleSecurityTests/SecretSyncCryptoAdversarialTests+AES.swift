import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncCryptoAdversarialTests {
  @Test("AES binds every field and rejects all malformed payload shapes")
  func aesAdversarialMatrix() throws {
    // A single fixed ciphertext anchors all AAD-field and payload-shape
    // mutations, proving that no malformed case changes the plaintext oracle.
    let provider = try SecretSyncAESGCMProvider(
      suite: SecretSyncV1GoldenVectors.suite()
    )
    let key = try SecretSyncGenerationKey(
      fixtureBytes: SecretSyncV1GoldenVectors.aesKeyBytes
    )
    let original = SecretSyncV1GoldenVectors.payloadBinding
    let sealed = SecretSyncV1GoldenVectors.aesCombined

    for offset in [42, 84, 122, 136, 174, 216, 224, 243, 251, 303] {
      var wrongAAD = original
      wrongAAD[offset] ^= 0x01
      let box = try AES.GCM.SealedBox(combined: sealed)
      #expect(throws: (any Error).self) {
        _ = try AES.GCM.open(
          box,
          using: SymmetricKey(data: SecretSyncV1GoldenVectors.aesKeyBytes),
          authenticating: wrongAAD
        )
      }
    }

    let wrongKey = SecretSyncGenerationKey.generate()
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.open(
        sealedBytes: sealed,
        using: wrongKey,
        context: SecretSyncV1GoldenVectors.boundContext()
      )
    }
    let alternateDigest = try SecretRecordDigest(
      bytes: Data(repeating: 0xa5, count: 32)
    )
    let alternateScope = SecretScopeID(
      UUID(uuidString: "ffffffff-eeee-dddd-cccc-bbbbbbbbbbbb")!
    )
    let alternateGeneration = SecretGenerationID(
      UUID(uuidString: "22222222-3333-4444-5555-666666666666")!
    )
    let mutatedContexts = [
      try SecretSyncV1GoldenVectors.boundContext(scopeID: alternateScope),
      try SecretSyncV1GoldenVectors.boundContext(
        snapshotDigest: alternateDigest
      ),
      try SecretSyncV1GoldenVectors.boundContext(policyEpoch: 43),
      try SecretSyncV1GoldenVectors.boundContext(
        policyDigest: alternateDigest
      ),
      try SecretSyncV1GoldenVectors.boundContext(
        generationID: alternateGeneration
      ),
    ]
    for context in mutatedContexts {
      #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
        _ = try provider.open(
          sealedBytes: sealed,
          using: key,
          context: context
        )
      }
    }
    for length in 0...27 {
      #expect(throws: SecretSyncV1CryptoError.invalidPayload) {
        _ = try provider.open(
          sealedBytes: Data(repeating: 0, count: length),
          using: key,
          context: SecretSyncV1GoldenVectors.boundContext()
        )
      }
    }
    for offset in [0, 11, 12, sealed.count - 1] {
      var corrupt = sealed
      corrupt[offset] ^= 0x01
      #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
        _ = try provider.open(
          sealedBytes: corrupt,
          using: key,
          context: SecretSyncV1GoldenVectors.boundContext()
        )
      }
    }
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.open(
        sealedBytes: sealed + Data([0]),
        using: key,
        context: SecretSyncV1GoldenVectors.boundContext()
      )
    }
    #expect(throws: SecretSyncV1CryptoError.authenticationFailed) {
      _ = try provider.open(
        sealedBytes: Data(sealed.dropLast()),
        using: key,
        context: SecretSyncV1GoldenVectors.boundContext()
      )
    }
  }
}
