import ConvergenceKit
import Foundation

/// Complete, versioned enrollment transcript bound by both possession roles.
public struct SecretSyncProofOfPossessionTranscript: Sendable, Hashable {
  public let challengeID: UUID
  public let sessionID: UUID
  public let issuedAt: Date
  public let expiresAt: Date
  public let deviceID: TrustedDeviceID
  public let credentialID: DeviceCredentialID
  public let signingPublicKey: SigningPublicKeyDescriptor
  public let agreementPublicKey: KeyAgreementPublicKeyDescriptor
  public let authorityCredentialID: DeviceCredentialID
  public let freshnessCommitment: SecretBootstrapFreshnessCommitment

  /// Creates the exact v1 enrollment transcript.
  public init(
    challengeID: UUID,
    sessionID: UUID,
    issuedAt: Date,
    expiresAt: Date,
    deviceID: TrustedDeviceID,
    credentialID: DeviceCredentialID,
    signingPublicKey: SigningPublicKeyDescriptor,
    agreementPublicKey: KeyAgreementPublicKeyDescriptor,
    authorityCredentialID: DeviceCredentialID,
    freshnessCommitment: SecretBootstrapFreshnessCommitment
  ) throws {
    guard
      expiresAt > issuedAt,
      authorityCredentialID != credentialID,
      signingPublicKey.keyIdentifier != agreementPublicKey.keyIdentifier,
      signingPublicKey.publicKeyBytes != agreementPublicKey.publicKeyBytes,
      signingPublicKey.algorithmIdentifier
        == SecretSyncAlgorithmRegistry.publicKeyEncoding,
      agreementPublicKey.algorithmIdentifier
        == SecretSyncAlgorithmRegistry.publicKeyEncoding
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    self.challengeID = challengeID
    self.sessionID = sessionID
    self.issuedAt = issuedAt
    self.expiresAt = expiresAt
    self.deviceID = deviceID
    self.credentialID = credentialID
    self.signingPublicKey = signingPublicKey
    self.agreementPublicKey = agreementPublicKey
    self.authorityCredentialID = authorityCredentialID
    self.freshnessCommitment = freshnessCommitment
  }

  /// Returns a validated copy with selected public bindings replaced.
  public func replacing(
    challengeID: UUID? = nil,
    expiresAt: Date? = nil,
    credentialID: DeviceCredentialID? = nil,
    freshnessCommitment: SecretBootstrapFreshnessCommitment? = nil
  ) throws -> SecretSyncProofOfPossessionTranscript {
    try SecretSyncProofOfPossessionTranscript(
      challengeID: challengeID ?? self.challengeID,
      sessionID: sessionID,
      issuedAt: issuedAt,
      expiresAt: expiresAt ?? self.expiresAt,
      deviceID: deviceID,
      credentialID: credentialID ?? self.credentialID,
      signingPublicKey: signingPublicKey,
      agreementPublicKey: agreementPublicKey,
      authorityCredentialID: authorityCredentialID,
      freshnessCommitment:
        freshnessCommitment ?? self.freshnessCommitment
    )
  }

  var canonicalBytes: Data {
    get throws {
      try SecretSyncProofOfPossession.transcriptBytes(self)
    }
  }
}
