import ConvergenceKit

@testable import ConvergenceKitAppleSecurity

struct U6BConfirmedBreakGlass: Sendable {
  let handle: SecretSyncRecoveryConfirmationHandle
  let evidence: BlindRecoveryConfirmationEvidence
  /// The exact intent this confirmation is bound to. Staging anything else
  /// through the signing path is refused.
  let intent: GlobalRecoveryTransitionIntent
}
