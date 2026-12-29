import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncCryptoAdversarialTests {
  @Test("ECDSA rejects alternate encodings and noncanonical scalars")
  func signatureAdversarialMatrix() throws {
    // Keeping the raw64 scalar and public-key cases together makes alternate
    // parsing or verifier-side normalization visible as one fail-closed matrix.
    let provider = try SecretSyncP256SignatureProvider(
      suite: SecretSyncV1GoldenVectors.suite()
    )
    let descriptor = try SecretSyncV1GoldenVectors.signingDescriptor()
    let message = SecretSyncV1GoldenVectors.signatureMessage
    let signature = SecretSyncV1GoldenVectors.lowSRawSignature

    var wrongMessage = message
    wrongMessage[0] ^= 1
    #expect(
      try !provider.verify(
        signature: signature,
        canonicalBytes: wrongMessage,
        signingPublicKey: descriptor
      )
    )

    var invalidMath = signature
    invalidMath[31] ^= 1
    #expect(
      try !provider.verify(
        signature: invalidMath,
        canonicalBytes: message,
        signingPublicKey: descriptor
      )
    )
    var invalidS = signature
    invalidS[63] ^= 1
    #expect(
      try !provider.verify(
        signature: invalidS,
        canonicalBytes: message,
        signingPublicKey: descriptor
      )
    )
    let otherSigningKey = P256.Signing.PrivateKey()
    #expect(
      try !provider.verify(
        signature: signature,
        canonicalBytes: message,
        signingPublicKey: SecretSyncV1GoldenVectors.signingDescriptor(
          bytes: otherSigningKey.publicKey.x963Representation
        )
      )
    )

    let der = try P256.Signing.ECDSASignature(
      rawRepresentation: signature
    ).derRepresentation
    for malformed in [
      der,
      signature.dropLast(),
      signature + Data([0]),
      Data(repeating: 0, count: 64),
      Data(repeating: 0xff, count: 64),
    ].map(Data.init) {
      #expect(throws: SecretSyncV1CryptoError.invalidSignatureEncoding) {
        _ = try provider.verify(
          signature: malformed,
          canonicalBytes: message,
          signingPublicKey: descriptor
        )
      }
    }

    let order = SecretSyncV1GoldenVectors.data(
      "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551"
    )
    let r = Data(signature.prefix(32))
    let s = Data(signature.suffix(32))
    for malformed in [
      Data(repeating: 0, count: 32) + s,
      r + Data(repeating: 0, count: 32),
      order + s,
      r + order,
    ] {
      #expect(throws: SecretSyncV1CryptoError.invalidSignatureEncoding) {
        _ = try provider.verify(
          signature: malformed,
          canonicalBytes: message,
          signingPublicKey: descriptor
        )
      }
    }

    let highS = SecretSyncP256SignatureProvider.highSTwin(signature)
    #expect(throws: SecretSyncV1CryptoError.highSSignature) {
      _ = try provider.verify(
        signature: highS,
        canonicalBytes: message,
        signingPublicKey: descriptor
      )
    }

    for bytes in [
      Data(repeating: 0, count: 64),
      Data([0x03]) + SecretSyncV1GoldenVectors.signingPublicKey.dropFirst(),
      Data([0x04]) + Data(repeating: 0, count: 64),
    ] {
      let badDescriptor = try SecretSyncV1GoldenVectors.signingDescriptor(
        bytes: Data(bytes)
      )
      #expect(throws: SecretSyncV1CryptoError.invalidPublicKeyEncoding) {
        _ = try provider.verify(
          signature: signature,
          canonicalBytes: message,
          signingPublicKey: badDescriptor
        )
      }
    }
    let wrongAlgorithm = try SecretSyncV1GoldenVectors.signingDescriptor(
      algorithm: "ecdsa-p256-der"
    )
    #expect(throws: SecretSyncV1CryptoError.invalidPublicKeyEncoding) {
      _ = try provider.verify(
        signature: signature,
        canonicalBytes: message,
        signingPublicKey: wrongAlgorithm
      )
    }
  }
}
