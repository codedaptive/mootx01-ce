import ConvergenceKit

/// Immutable metadata authenticated by every SecretSync v1 ciphertext.
public struct SecretSyncV1BoundContext: Sendable {
  public let scopeID: SecretScopeID
  public let scopeSnapshotDigest: SecretRecordDigest
  public let policyEpoch: UInt64
  public let policyDigest: SecretRecordDigest
  public let generationID: SecretGenerationID
  public let formatVersion: UInt16

  /// Creates a validated v1 context from authoritative policy metadata.
  public init(
    scopeID: SecretScopeID,
    scopeSnapshotDigest: SecretRecordDigest,
    policyEpoch: UInt64,
    policyDigest: SecretRecordDigest,
    generationID: SecretGenerationID,
    formatVersion: UInt16
  ) throws {
    guard policyEpoch > 0, formatVersion == 1 else {
      throw SecretSyncV1CryptoError.invalidBinding
    }
    self.scopeID = scopeID
    self.scopeSnapshotDigest = scopeSnapshotDigest
    self.policyEpoch = policyEpoch
    self.policyDigest = policyDigest
    self.generationID = generationID
    self.formatVersion = formatVersion
  }
}
