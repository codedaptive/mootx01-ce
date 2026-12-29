import ConvergenceKit
import Foundation

/// Role-separated signing challenge for one exact enrollment transcript.
public struct SecretSyncSigningProofChallenge: Sendable, Hashable {
  public let transcript: SecretSyncProofOfPossessionTranscript
  public let canonicalBytes: Data

  public init(
    transcript: SecretSyncProofOfPossessionTranscript
  ) throws {
    self.transcript = transcript
    canonicalBytes = try SecretSyncProofOfPossession.challengeBytes(
      role: .signing,
      transcript: transcript,
      verifierPublicKey: nil
    )
  }

  /// Verifies a signing proof for the signed physical-proof host.
  @_spi(SecretSyncPhysicalProof)
  public func verify(
    _ proofBytes: Data,
    publicKey: SigningPublicKeyDescriptor
  ) throws -> Bool {
    try SecretSyncProofOfPossession.verifySigning(
      proofBytes,
      challengeBytes: canonicalBytes,
      publicKey: publicKey
    )
  }
}
