/// One branch-specific blind-confirmation ceremony.
public enum SecretSyncRecoveryConfirmationOperation: String, Sendable, Hashable {
  case enrollment = "mootx01.secret-recovery.confirmation.enrollment.v1"
  case rotation = "mootx01.secret-recovery.confirmation.rotation.v1"
  case breakGlass = "mootx01.secret-recovery.confirmation.break-glass.v1"
}
