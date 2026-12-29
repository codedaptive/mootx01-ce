import ConvergenceKit
import Foundation

extension SecretSyncProofOfPossession {
  static func validateSigningChallenge(
    _ bytes: Data,
    credentialID: DeviceCredentialID,
    signingPublicKey: SigningPublicKeyDescriptor,
    agreementPublicKey: KeyAgreementPublicKeyDescriptor,
    challengeID: UUID? = nil,
    now: Date? = nil
  ) throws -> Bool {
    let parsed = try parseChallenge(bytes, role: .signing)
    return parsed.verifierPublicKey == nil
      && parsed.transcript.credentialID == credentialID
      && parsed.transcript.signingPublicKey == signingPublicKey
      && parsed.transcript.agreementPublicKey == agreementPublicKey
      && (challengeID.map { parsed.transcript.challengeID == $0 } ?? true)
      && (now.map {
        $0 >= parsed.transcript.issuedAt && $0 < parsed.transcript.expiresAt
      } ?? true)
  }

  static func validateAgreementChallenge(
    _ bytes: Data,
    credentialID: DeviceCredentialID,
    signingPublicKey: SigningPublicKeyDescriptor,
    agreementPublicKey: KeyAgreementPublicKeyDescriptor,
    challengeID: UUID? = nil,
    now: Date? = nil
  ) throws -> Bool {
    let parsed = try parseChallenge(bytes, role: .agreement)
    return parsed.verifierPublicKey?.count == 65
      && parsed.transcript.credentialID == credentialID
      && parsed.transcript.signingPublicKey == signingPublicKey
      && parsed.transcript.agreementPublicKey == agreementPublicKey
      && (challengeID.map { parsed.transcript.challengeID == $0 } ?? true)
      && (now.map {
        $0 >= parsed.transcript.issuedAt && $0 < parsed.transcript.expiresAt
      } ?? true)
  }

  static func isUnexpired(_ challengeBytes: Data, now: Date) -> Bool {
    guard
      let parsed = try? parseChallengeWithoutKnownRole(challengeBytes)
    else {
      return false
    }
    return now >= parsed.transcript.issuedAt
      && now < parsed.transcript.expiresAt
  }

  private static func parseChallengeWithoutKnownRole(
    _ bytes: Data
  ) throws -> (
    transcript: SecretSyncProofOfPossessionTranscript,
    verifierPublicKey: Data?
  ) {
    let document = try SecretSyncCanonicalEncoding.decode(
      bytes,
      expectedDomain: .deviceEnrollmentProof
    )
    guard let roleData = value(2, in: document.fields),
      let roleText = String(data: roleData, encoding: .utf8),
      let role = Role(rawValue: roleText)
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    return try parseChallenge(bytes, role: role)
  }

  static func parseChallenge(
    _ bytes: Data,
    role: Role
  ) throws -> (
    transcript: SecretSyncProofOfPossessionTranscript,
    verifierPublicKey: Data?
  ) {
    let document: SecretSyncCanonicalDocument
    do {
      document = try SecretSyncCanonicalEncoding.decode(
        bytes,
        expectedDomain: .deviceEnrollmentProof
      )
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    let expectedTags: [UInt16] =
      role == .signing ? [1, 2, 3] : [1, 2, 3, 4]
    guard
      document.fields.map(\.tag) == expectedTags,
      value(1, in: document.fields) == uint16(1),
      value(2, in: document.fields) == Data(role.rawValue.utf8),
      let transcriptBytes = value(3, in: document.fields)
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    let verifier = value(4, in: document.fields)
    if role == .agreement {
      guard verifier?.count == 65, verifier?.first == 0x04 else {
        throw SecretSyncCustodyError.invalidProof
      }
    } else if verifier != nil {
      throw SecretSyncCustodyError.invalidProof
    }
    return (try parseTranscript(transcriptBytes), verifier)
  }

  static func value(
    _ tag: UInt16,
    in fields: [SecretSyncCanonicalField]
  ) -> Data? {
    fields.first { $0.tag == tag }?.value
  }
}
