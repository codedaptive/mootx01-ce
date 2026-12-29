import ConvergenceKit

enum SecretSyncRecoveryKeyRole: Sendable {
  case agreement
  case authorizationSigning

  var label: String {
    switch self {
    case .agreement:
      return "mootx01.secret-sync/global-recovery/agreement-p256/v2"
    case .authorizationSigning:
      return "mootx01.secret-sync/global-recovery/authorization-signing-p256/v2"
    }
  }

  var keyIdentifierDomain: String {
    switch self {
    case .agreement:
      return "mootx01.secret-recovery.agreement-key-id.v1"
    case .authorizationSigning:
      return "mootx01.secret-recovery.authorization-signing-key-id.v1"
    }
  }

  var algorithmIdentifier: String {
    switch self {
    case .agreement:
      return RecoveryRecipientDescriptor.agreementAlgorithmIdentifier
    case .authorizationSigning:
      return RecoveryRecipientDescriptor.authorizationSigningAlgorithmIdentifier
    }
  }
}
