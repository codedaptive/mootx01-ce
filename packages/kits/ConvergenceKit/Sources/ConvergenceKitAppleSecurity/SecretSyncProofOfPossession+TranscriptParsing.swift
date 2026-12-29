import ConvergenceKit
import Foundation

extension SecretSyncProofOfPossession {
  static func parseTranscript(
    _ bytes: Data
  ) throws -> SecretSyncProofOfPossessionTranscript {
    // Validate the exact tag sequence and suite constants in one guard so no
    // partially parsed transcript can omit a security-relevant binding field.
    let document: SecretSyncCanonicalDocument
    do {
      document = try SecretSyncCanonicalEncoding.decode(
        bytes,
        expectedDomain: .deviceEnrollmentProof
      )
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    guard document.fields.map(\.tag) == Array(1...18),
      value(1, in: document.fields) == uint16(1),
      value(15, in: document.fields)
        == uint16(SecretSyncAlgorithmRegistry.suiteID),
      value(16, in: document.fields)
        == Data(SecretSyncAlgorithmRegistry.suiteName.utf8),
      value(17, in: document.fields)
        == uint16(SecretSyncAlgorithmRegistry.version),
      let challengeID = uuidValue(2, in: document.fields),
      let sessionID = uuidValue(3, in: document.fields),
      let issuedAt = dateValue(4, in: document.fields),
      let expiresAt = dateValue(5, in: document.fields),
      let device = uuidValue(6, in: document.fields),
      let credential = uuidValue(7, in: document.fields),
      let signingAlgorithm = stringValue(8, in: document.fields),
      let signingIdentifier = value(9, in: document.fields),
      let signingBytes = value(10, in: document.fields),
      let agreementAlgorithm = stringValue(11, in: document.fields),
      let agreementIdentifier = value(12, in: document.fields),
      let agreementBytes = value(13, in: document.fields),
      let authority = uuidValue(14, in: document.fields),
      let freshnessBytes = value(18, in: document.fields)
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    return try SecretSyncProofOfPossessionTranscript(
      challengeID: challengeID,
      sessionID: sessionID,
      issuedAt: issuedAt,
      expiresAt: expiresAt,
      deviceID: TrustedDeviceID(device),
      credentialID: DeviceCredentialID(credential),
      signingPublicKey: SigningPublicKeyDescriptor(
        algorithmIdentifier: signingAlgorithm,
        keyIdentifier: signingIdentifier,
        publicKeyBytes: signingBytes
      ),
      agreementPublicKey: KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: agreementAlgorithm,
        keyIdentifier: agreementIdentifier,
        publicKeyBytes: agreementBytes
      ),
      authorityCredentialID: DeviceCredentialID(authority),
      freshnessCommitment: try parseFreshness(freshnessBytes)
    )
  }

  private static func parseFreshness(
    _ bytes: Data
  ) throws -> SecretBootstrapFreshnessCommitment {
    let document: SecretSyncCanonicalDocument
    do {
      document = try SecretSyncCanonicalEncoding.decode(
        bytes,
        expectedDomain: .bootstrapFreshnessCommitment
      )
    } catch {
      throw SecretSyncCustodyError.invalidProof
    }
    guard document.fields.map(\.tag) == [1, 2, 3, 4],
      let scope = uuidValue(1, in: document.fields),
      let epoch = uint64Value(2, in: document.fields),
      let head = value(3, in: document.fields),
      let policy = value(4, in: document.fields)
    else {
      throw SecretSyncCustodyError.invalidProof
    }
    return try SecretBootstrapFreshnessCommitment(
      scopeID: SecretScopeID(scope),
      latestPolicyEpoch: epoch,
      headCommitDigest: SecretRecordDigest(bytes: head),
      policyDigest: SecretRecordDigest(bytes: policy)
    )
  }

  private static func stringValue(
    _ tag: UInt16,
    in fields: [SecretSyncCanonicalField]
  ) -> String? {
    guard let data = value(tag, in: fields) else { return nil }
    return String(data: data, encoding: .utf8)
  }

  private static func uuidValue(
    _ tag: UInt16,
    in fields: [SecretSyncCanonicalField]
  ) -> UUID? {
    guard let text = stringValue(tag, in: fields) else { return nil }
    return UUID(uuidString: text)
  }

  private static func dateValue(
    _ tag: UInt16,
    in fields: [SecretSyncCanonicalField]
  ) -> Date? {
    guard let value = uint64Value(tag, in: fields) else { return nil }
    return Date(timeIntervalSince1970: TimeInterval(value) / 1_000)
  }

  private static func uint64Value(
    _ tag: UInt16,
    in fields: [SecretSyncCanonicalField]
  ) -> UInt64? {
    guard let bytes = value(tag, in: fields), bytes.count == 8 else {
      return nil
    }
    return bytes.reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
  }
}
