import ConvergenceKit
import Foundation

/// One consumed break-glass admission plus the exact full-loss intent signature.
///
/// The custody evidence proves that the process-local blind confirmation was
/// admitted once. The signature is authority only for `intent`'s canonical
/// `GlobalRecoveryTransitionIntent` bytes; callers supply the content address
/// later when constructing `FullLossRecoveryAuthorization`.
public struct SecretSyncFullLossAuthorizationEvidence: Sendable, Hashable {
  public let custodyEvidence: RecoveryOperationEvidence
  public let intent: GlobalRecoveryTransitionIntent
  public let signature: Data

  init(
    custodyEvidence: RecoveryOperationEvidence,
    intent: GlobalRecoveryTransitionIntent,
    signature: Data
  ) {
    self.custodyEvidence = custodyEvidence
    self.intent = intent
    self.signature = signature
  }

  /// Builds the full-loss authorization record after orchestration assigns its
  /// content-addressed digest. No policy, commit, or store graph is created.
  public func authorization(
    recordDigest: SecretRecordDigest
  ) throws -> FullLossRecoveryAuthorization {
    try FullLossRecoveryAuthorization(
      recordDigest: recordDigest,
      intent: intent,
      signature: signature
    )
  }
}
