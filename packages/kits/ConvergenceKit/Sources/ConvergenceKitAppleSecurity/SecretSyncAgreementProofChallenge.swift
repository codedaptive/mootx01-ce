import ConvergenceKit
import CryptoKit
import Foundation

/// Externally verifiable agreement challenge for one exact transcript.
public struct SecretSyncAgreementProofChallenge: Sendable, Hashable {
  public let transcript: SecretSyncProofOfPossessionTranscript
  public let verifierPublicKeyBytes: Data
  public let canonicalBytes: Data

  fileprivate init(
    transcript: SecretSyncProofOfPossessionTranscript,
    verifierPublicKeyBytes: Data
  ) throws {
    guard
      verifierPublicKeyBytes.count == 65,
      verifierPublicKeyBytes.first == 0x04
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    self.transcript = transcript
    self.verifierPublicKeyBytes = verifierPublicKeyBytes
    canonicalBytes = try SecretSyncProofOfPossession.challengeBytes(
      role: .agreement,
      transcript: transcript,
      verifierPublicKey: verifierPublicKeyBytes
    )
  }

  /// Creates one challenge and its verifier-held ephemeral state.
  public static func create(
    transcript: SecretSyncProofOfPossessionTranscript
  ) throws -> (
    challenge: SecretSyncAgreementProofChallenge,
    verifier: SecretSyncAgreementProofVerifier
  ) {
    let privateKey = P256.KeyAgreement.PrivateKey()
    let challenge = try SecretSyncAgreementProofChallenge(
      transcript: transcript,
      verifierPublicKeyBytes: privateKey.publicKey.x963Representation
    )
    return (
      challenge,
      SecretSyncAgreementProofVerifier(
        privateKey: privateKey,
        challengeBytes: challenge.canonicalBytes
      )
    )
  }
}
