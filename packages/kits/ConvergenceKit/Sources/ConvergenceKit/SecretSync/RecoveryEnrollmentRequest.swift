import Foundation

/// Request to stage the one global recovery recipient.
public struct RecoveryEnrollmentRequest: Sendable, Hashable {
    public let requestID: UUID
    public let recoveryRecipient: RecoveryRecipientDescriptor
    public let blindConfirmation: BlindRecoveryConfirmationEvidence

    public init(
        requestID: UUID,
        recoveryRecipient: RecoveryRecipientDescriptor,
        blindConfirmation: BlindRecoveryConfirmationEvidence
    ) throws {
        guard
            recoveryRecipient.recoveryRecipientID
                == blindConfirmation.recoveryRecipientID
        else {
            throw SecretSyncInterfaceError.recoveryRecipientMismatch
        }
        self.requestID = requestID
        self.recoveryRecipient = recoveryRecipient
        self.blindConfirmation = blindConfirmation
    }
}
