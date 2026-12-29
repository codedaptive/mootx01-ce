import ConvergenceKit
import Foundation

enum SecretSyncRecoveryBranch: Sendable, Hashable {
  case enrollment
  case rotation(
    scopeID: SecretScopeID,
    currentRecoveryRecipientID: UUID,
    currentGenerationID: SecretGenerationID,
    replacementGenerationID: SecretGenerationID,
    freshness: SecretBootstrapFreshnessCommitment
  )
  /// Full-loss break-glass, bound to the intent the recovery key will sign.
  ///
  /// `intentDigest` is the SHA-256 of the canonical
  /// `GlobalRecoveryTransitionIntent` this ceremony authorizes. It is `nil`
  /// only in the window between `beginBreakGlass` and `confirmBreakGlass`:
  /// the intent embeds the challenge and session identifiers that `begin`
  /// itself mints, so no caller can construct it any earlier. From
  /// confirmation onward the digest is fixed, and every transcript that
  /// `consume` recomputes carries it — which is what makes the signature
  /// cover the intent the user actually confirmed.
  case breakGlass(
    scopeID: SecretScopeID,
    currentRecoveryRecipientID: UUID,
    sealedGenerationID: SecretGenerationID,
    freshness: SecretBootstrapFreshnessCommitment,
    intentDigest: Data?
  )

  var operation: SecretSyncRecoveryConfirmationOperation {
    switch self {
    case .enrollment: .enrollment
    case .rotation: .rotation
    case .breakGlass: .breakGlass
    }
  }

  /// The canonical intent digest this break-glass ceremony is bound to.
  ///
  /// `nil` for enrollment and rotation, which authorize no intent, and for a
  /// break-glass ceremony that has not yet been confirmed.
  var breakGlassIntentDigest: Data? {
    guard case let .breakGlass(_, _, _, _, intentDigest) = self else {
      return nil
    }
    return intentDigest
  }

  /// Returns the same break-glass branch bound to `intentDigest`.
  ///
  /// Returns `nil` for any other branch: enrollment and rotation authorize no
  /// intent and must never acquire one.
  func boundToBreakGlassIntent(
    _ intentDigest: Data
  ) -> SecretSyncRecoveryBranch? {
    guard case let .breakGlass(
      scopeID,
      currentRecoveryRecipientID,
      sealedGenerationID,
      freshness,
      _
    ) = self else {
      return nil
    }
    return .breakGlass(
      scopeID: scopeID,
      currentRecoveryRecipientID: currentRecoveryRecipientID,
      sealedGenerationID: sealedGenerationID,
      freshness: freshness,
      intentDigest: intentDigest
    )
  }
}
