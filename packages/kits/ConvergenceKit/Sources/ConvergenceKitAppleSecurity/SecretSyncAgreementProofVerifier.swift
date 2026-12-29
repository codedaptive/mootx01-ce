import ConvergenceKit
import CryptoKit
import Foundation

/// Verifier-held ephemeral state for an agreement possession challenge.
public struct SecretSyncAgreementProofVerifier: Sendable {
  private let privateKey: P256.KeyAgreement.PrivateKey
  private let challengeBytes: Data

  init(
    privateKey: P256.KeyAgreement.PrivateKey,
    challengeBytes: Data
  ) {
    self.privateKey = privateKey
    self.challengeBytes = challengeBytes
  }

  /// Verifies evidence using verifier-held state and the candidate public key.
  public func verify(
    _ proofBytes: Data,
    challenge: SecretSyncAgreementProofChallenge,
    candidatePublicKey: KeyAgreementPublicKeyDescriptor
  ) throws -> Bool {
    guard
      challenge.canonicalBytes == challengeBytes,
      candidatePublicKey.algorithmIdentifier
        == SecretSyncAlgorithmRegistry.publicKeyEncoding,
      candidatePublicKey.publicKeyBytes
        == challenge.transcript.agreementPublicKey.publicKeyBytes,
      candidatePublicKey.keyIdentifier
        == challenge.transcript.agreementPublicKey.keyIdentifier
    else {
      return false
    }
    let candidate: P256.KeyAgreement.PublicKey
    do {
      candidate = try P256.KeyAgreement.PublicKey(
        x963Representation: candidatePublicKey.publicKeyBytes
      )
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    let shared: SharedSecret
    do {
      shared = try privateKey.sharedSecretFromKeyAgreement(with: candidate)
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    return SecretSyncProofOfPossession.constantTimeEqual(
      proofBytes,
      SecretSyncProofOfPossession.response(
        sharedSecret: shared,
        challengeBytes: challengeBytes
      )
    )
  }
}
