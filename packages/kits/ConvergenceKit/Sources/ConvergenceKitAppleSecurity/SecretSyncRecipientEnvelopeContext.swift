import ConvergenceKit

/// Typed routine-recipient HPKE context.
public struct SecretSyncRecipientEnvelopeContext: Sendable {
  public let boundContext: SecretSyncV1BoundContext
  public let recipientCredentialID: DeviceCredentialID

  /// Creates a recipient-only binding context.
  public init(
    boundContext: SecretSyncV1BoundContext,
    recipientCredentialID: DeviceCredentialID
  ) {
    self.boundContext = boundContext
    self.recipientCredentialID = recipientCredentialID
  }
}
