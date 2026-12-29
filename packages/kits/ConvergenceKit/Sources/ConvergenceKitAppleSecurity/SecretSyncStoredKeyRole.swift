import MootProductIdentity

enum SecretSyncStoredKeyRole: String, Sendable, Codable {
  case signing
  case agreement

  var service: String {
    switch self {
    case .signing:
      MootProductIdentity.Keychain.secretSyncSigningHandleService
    case .agreement:
      MootProductIdentity.Keychain.secretSyncAgreementHandleService
    }
  }
}
