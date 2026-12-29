import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync v1 adversarial crypto matrix")
struct SecretSyncCryptoAdversarialTests {
  @Test("bound contexts and generation-key fixtures fail closed")
  func invalidBoundInputsReject() throws {
    #expect(throws: SecretSyncV1CryptoError.invalidBinding) {
      _ = try SecretSyncV1GoldenVectors.boundContext(policyEpoch: 0)
    }
    #expect(throws: SecretSyncV1CryptoError.invalidBinding) {
      _ = try SecretSyncV1GoldenVectors.boundContext(formatVersion: 2)
    }
    #expect(throws: SecretSyncV1CryptoError.invalidGenerationKey) {
      _ = try SecretSyncGenerationKey(
        fixtureBytes: Data(repeating: 0, count: 31)
      )
    }
  }

  @Test("all providers reject manufactured or unavailable suites")
  func suiteMutationsReject() throws {
    // Every tuple component is varied against every provider in one atomic
    // matrix so leaf-local validation cannot diverge by provider type.
    let exact = SecretSyncV1GoldenVectors.exactIdentifiers()
    #expect(throws: SecretSyncAppleSecurityError.suiteUnavailable) {
      _ = try SecretSyncAlgorithmRegistry.resolve(
        exact,
        availability: .unavailable
      )
    }

    let mutations = [
      manufacturedSuite(suiteID: 2),
      manufacturedSuite(suiteName: "wrong-suite"),
      manufacturedSuite(version: 2),
      manufacturedSuite(digestAlgorithm: "sha512"),
      manufacturedSuite(signatureAlgorithm: "ecdsa-p256-der"),
      manufacturedSuite(publicKeyEncoding: "p256-compressed"),
      manufacturedSuite(keyEnvelopeAlgorithm: "hpke-alternate"),
      manufacturedSuite(payloadAlgorithm: "aes-gcm-alternate"),
    ]
    for mutated in mutations {
      #expect(throws: SecretSyncAppleSecurityError.unsupportedSuite) {
        _ = try SecretSyncSHA256DigestProvider(suite: mutated)
      }
      #expect(throws: SecretSyncAppleSecurityError.unsupportedSuite) {
        _ = try SecretSyncP256SignatureProvider(suite: mutated)
      }
      #expect(throws: SecretSyncAppleSecurityError.unsupportedSuite) {
        _ = try SecretSyncHPKEEnvelopeProvider(suite: mutated)
      }
      #expect(throws: SecretSyncAppleSecurityError.unsupportedSuite) {
        _ = try SecretSyncAESGCMProvider(suite: mutated)
      }
      #expect(throws: SecretSyncAppleSecurityError.unsupportedSuite) {
        _ = try SecretSyncV1CryptoProvider(suite: mutated)
      }
    }
  }

  private func manufacturedSuite(
    suiteID: UInt16 = SecretSyncAlgorithmRegistry.suiteID,
    suiteName: String = SecretSyncAlgorithmRegistry.suiteName,
    version: UInt16 = SecretSyncAlgorithmRegistry.version,
    digestAlgorithm: String = SecretSyncAlgorithmRegistry.digestAlgorithm,
    signatureAlgorithm: String = SecretSyncAlgorithmRegistry.signatureAlgorithm,
    publicKeyEncoding: String = SecretSyncAlgorithmRegistry.publicKeyEncoding,
    keyEnvelopeAlgorithm: String = SecretSyncAlgorithmRegistry.keyEnvelopeAlgorithm,
    payloadAlgorithm: String = SecretSyncAlgorithmRegistry.payloadAlgorithm
  ) -> SecretSyncAlgorithmSuite {
    SecretSyncAlgorithmSuite(
      suiteID: suiteID,
      suiteName: suiteName,
      version: version,
      digestAlgorithm: digestAlgorithm,
      signatureAlgorithm: signatureAlgorithm,
      publicKeyEncoding: publicKeyEncoding,
      keyEnvelopeAlgorithm: keyEnvelopeAlgorithm,
      payloadAlgorithm: payloadAlgorithm
    )
  }
}
