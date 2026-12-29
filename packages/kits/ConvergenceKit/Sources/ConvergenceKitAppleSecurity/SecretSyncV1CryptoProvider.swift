/// Composition root for the four non-negotiating SecretSync v1 providers.
public struct SecretSyncV1CryptoProvider: Sendable {
  public let digestProvider: SecretSyncSHA256DigestProvider
  public let signatureProvider: SecretSyncP256SignatureProvider
  public let hpkeEnvelopeProvider: SecretSyncHPKEEnvelopeProvider
  public let aesGCMProvider: SecretSyncAESGCMProvider

  /// Creates all providers from one registry-resolved suite.
  public init(suite: SecretSyncAlgorithmSuite) throws {
    try SecretSyncV1SuiteValidator.requireExact(suite)
    digestProvider = try SecretSyncSHA256DigestProvider(suite: suite)
    signatureProvider = try SecretSyncP256SignatureProvider(suite: suite)
    hpkeEnvelopeProvider = try SecretSyncHPKEEnvelopeProvider(suite: suite)
    aesGCMProvider = try SecretSyncAESGCMProvider(suite: suite)
  }
}
