import ConvergenceKit
import Foundation

/// Public locator and descriptor for one process-local confirmation ceremony.
///
/// The handle contains no phrase, seed, scalar, or private key. It is not
/// authority without matching live state in `SecretSyncRecoveryKeyCustody`.
public struct SecretSyncRecoveryConfirmationHandle: Sendable, Hashable {
  public let operation: SecretSyncRecoveryConfirmationOperation
  public let sessionID: UUID
  public let challengeID: UUID
  public let tokenID: UUID
  public let requestID: UUID
  public let recoveryRecipient: RecoveryRecipientDescriptor

  init(
    operation: SecretSyncRecoveryConfirmationOperation,
    sessionID: UUID,
    challengeID: UUID,
    tokenID: UUID,
    requestID: UUID,
    recoveryRecipient: RecoveryRecipientDescriptor
  ) {
    self.operation = operation
    self.sessionID = sessionID
    self.challengeID = challengeID
    self.tokenID = tokenID
    self.requestID = requestID
    self.recoveryRecipient = recoveryRecipient
  }
}
