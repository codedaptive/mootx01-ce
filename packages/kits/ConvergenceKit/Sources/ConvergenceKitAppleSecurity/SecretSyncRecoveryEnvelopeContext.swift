import Foundation

/// Typed break-glass-recovery HPKE context.
public struct SecretSyncRecoveryEnvelopeContext: Sendable {
  public let boundContext: SecretSyncV1BoundContext
  public let recoveryRecipientID: UUID

  /// Creates a recovery-only binding context.
  public init(
    boundContext: SecretSyncV1BoundContext,
    recoveryRecipientID: UUID
  ) {
    self.boundContext = boundContext
    self.recoveryRecipientID = recoveryRecipientID
  }
}
