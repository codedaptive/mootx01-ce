enum SecretSyncV1SuiteValidator {
  static func requireExact(_ suite: SecretSyncAlgorithmSuite) throws {
    guard
      suite.suiteID == SecretSyncAlgorithmRegistry.suiteID,
      suite.suiteName == SecretSyncAlgorithmRegistry.suiteName,
      suite.version == SecretSyncAlgorithmRegistry.version,
      suite.digestAlgorithm
        == SecretSyncAlgorithmRegistry.digestAlgorithm,
      suite.signatureAlgorithm
        == SecretSyncAlgorithmRegistry.signatureAlgorithm,
      suite.publicKeyEncoding
        == SecretSyncAlgorithmRegistry.publicKeyEncoding,
      suite.keyEnvelopeAlgorithm
        == SecretSyncAlgorithmRegistry.keyEnvelopeAlgorithm,
      suite.payloadAlgorithm
        == SecretSyncAlgorithmRegistry.payloadAlgorithm
    else {
      throw SecretSyncAppleSecurityError.unsupportedSuite
    }
  }
}
