import ConvergenceKit
import Foundation

enum SecretSyncProofOfPossession {
  enum Role: String {
    case signing = "secret-sync/signing-possession/v1"
    case agreement = "secret-sync/agreement-possession/v1"
  }

  static func transcriptBytes(
    _ transcript: SecretSyncProofOfPossessionTranscript
  ) throws -> Data {
    try SecretSyncCanonicalEncoding.encode(
      domain: .deviceEnrollmentProof,
      fields: [
        field(1, uint16(1)),
        field(2, uuid(transcript.challengeID)),
        field(3, uuid(transcript.sessionID)),
        field(4, try milliseconds(transcript.issuedAt)),
        field(5, try milliseconds(transcript.expiresAt)),
        field(6, uuid(transcript.deviceID.rawValue)),
        field(7, uuid(transcript.credentialID.rawValue)),
        field(8, Data(transcript.signingPublicKey.algorithmIdentifier.utf8)),
        field(9, transcript.signingPublicKey.keyIdentifier),
        field(10, transcript.signingPublicKey.publicKeyBytes),
        field(
          11,
          Data(transcript.agreementPublicKey.algorithmIdentifier.utf8)
        ),
        field(12, transcript.agreementPublicKey.keyIdentifier),
        field(13, transcript.agreementPublicKey.publicKeyBytes),
        field(14, uuid(transcript.authorityCredentialID.rawValue)),
        field(15, uint16(SecretSyncAlgorithmRegistry.suiteID)),
        field(16, Data(SecretSyncAlgorithmRegistry.suiteName.utf8)),
        field(17, uint16(SecretSyncAlgorithmRegistry.version)),
        field(18, try transcript.freshnessCommitment.canonicalBytes()),
      ]
    )
  }

  static func challengeBytes(
    role: Role,
    transcript: SecretSyncProofOfPossessionTranscript,
    verifierPublicKey: Data?
  ) throws -> Data {
    var fields = [
      field(1, uint16(1)),
      field(2, Data(role.rawValue.utf8)),
      field(3, try transcriptBytes(transcript)),
    ]
    if let verifierPublicKey {
      fields.append(field(4, verifierPublicKey))
    }
    return try SecretSyncCanonicalEncoding.encode(
      domain: .deviceEnrollmentProof,
      fields: fields
    )
  }

  private static func field(
    _ tag: UInt16,
    _ value: Data
  ) -> SecretSyncCanonicalField {
    SecretSyncCanonicalField(tag: tag, value: value)
  }

  private static func uuid(_ value: UUID) -> Data {
    Data(value.uuidString.lowercased().utf8)
  }

  static func uint16(_ value: UInt16) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }

  /// Encodes finite, nonnegative Unix seconds as rounded UInt64 milliseconds.
  /// Throws `SecretSyncCustodyError.invalidProof` for non-finite or negative
  /// intervals, or when the rounded millisecond value is at least 2^64.
  private static func milliseconds(_ value: Date) throws -> Data {
    let interval = value.timeIntervalSince1970
    guard interval.isFinite, interval >= 0 else {
      throw SecretSyncCustodyError.invalidProof
    }
    let roundedMilliseconds = (interval * 1_000).rounded()
    guard roundedMilliseconds < 0x1p64 else {
      throw SecretSyncCustodyError.invalidProof
    }
    var milliseconds = UInt64(roundedMilliseconds).bigEndian
    return withUnsafeBytes(of: &milliseconds) { Data($0) }
  }
}
