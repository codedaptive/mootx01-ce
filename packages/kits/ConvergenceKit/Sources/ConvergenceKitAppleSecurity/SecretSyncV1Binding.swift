import ConvergenceKit
import Foundation

/// Sole constructor of the SSCP binding bytes for the v1 HPKE and AES-GCM operations.
enum SecretSyncV1Binding {
  static func recipientBytes(
    context: SecretSyncRecipientEnvelopeContext
  ) throws -> Data {
    try bytes(
      domain: .recipientKeyEnvelope,
      boundContext: context.boundContext,
      roleAndSuiteFields: [
        field(7, uuid(context.recipientCredentialID.rawValue)),
        field(9, Data("routineRecipient".utf8)),
        field(10, uint16(SecretSyncAlgorithmRegistry.suiteID)),
        field(11, Data(SecretSyncAlgorithmRegistry.suiteName.utf8)),
        field(12, uint16(SecretSyncAlgorithmRegistry.version)),
      ]
    )
  }

  static func recoveryBytes(
    context: SecretSyncRecoveryEnvelopeContext
  ) throws -> Data {
    try bytes(
      domain: .recoveryEnvelope,
      boundContext: context.boundContext,
      roleAndSuiteFields: [
        field(7, uuid(context.recoveryRecipientID)),
        field(
          8,
          Data(
            RecoveryEnvelopeUsage.breakGlassRecoveryOnly
              .rawValue.utf8
          )
        ),
        field(10, uint16(SecretSyncAlgorithmRegistry.suiteID)),
        field(11, Data(SecretSyncAlgorithmRegistry.suiteName.utf8)),
        field(12, uint16(SecretSyncAlgorithmRegistry.version)),
      ]
    )
  }

  static func payloadBytes(
    context: SecretSyncV1BoundContext
  ) throws -> Data {
    try bytes(
      domain: .sealedPayload,
      boundContext: context,
      roleAndSuiteFields: [
        field(8, Data("sealedPayload".utf8)),
        field(9, uint16(SecretSyncAlgorithmRegistry.suiteID)),
        field(10, Data(SecretSyncAlgorithmRegistry.suiteName.utf8)),
        field(11, uint16(SecretSyncAlgorithmRegistry.version)),
      ]
    )
  }

  private static func bytes(
    domain: SecretSyncCanonicalDomain,
    boundContext: SecretSyncV1BoundContext,
    roleAndSuiteFields: [SecretSyncCanonicalField]
  ) throws -> Data {
    let boundFields = [
      field(1, uuid(boundContext.scopeID.rawValue)),
      field(2, boundContext.scopeSnapshotDigest.bytes),
      field(3, uint64(boundContext.policyEpoch)),
      field(4, boundContext.policyDigest.bytes),
      field(5, uuid(boundContext.generationID.rawValue)),
      field(6, uint16(boundContext.formatVersion)),
    ]
    return try SecretSyncCanonicalEncoding.encode(
      domain: domain,
      fields: boundFields + roleAndSuiteFields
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

  private static func uint16(_ value: UInt16) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }

  private static func uint64(_ value: UInt64) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }
}
