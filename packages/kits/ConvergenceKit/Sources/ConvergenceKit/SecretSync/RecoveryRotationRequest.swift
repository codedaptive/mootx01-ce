import Foundation

/// Request to rotate recovery custody into a fresh sealed generation.
public struct RecoveryRotationRequest: Sendable, Hashable {
    public let requestID: UUID
    public let scopeID: SecretScopeID
    public let currentRecoveryRecipientID: UUID
    public let replacementRecoveryRecipient: RecoveryRecipientDescriptor
    public let currentGenerationID: SecretGenerationID
    public let replacementGenerationID: SecretGenerationID
    public let expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment
    public let blindConfirmation: BlindRecoveryConfirmationEvidence

    public init(
        requestID: UUID,
        scopeID: SecretScopeID,
        currentRecoveryRecipientID: UUID,
        replacementRecoveryRecipient: RecoveryRecipientDescriptor,
        currentGenerationID: SecretGenerationID,
        replacementGenerationID: SecretGenerationID,
        expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment,
        blindConfirmation: BlindRecoveryConfirmationEvidence
    ) throws {
        guard currentGenerationID != replacementGenerationID else {
            throw SecretSyncInterfaceError.generationReuse
        }
        guard
            replacementRecoveryRecipient.recoveryRecipientID
                == blindConfirmation.recoveryRecipientID,
            scopeID == expectedFreshnessCommitment.scopeID
        else {
            throw SecretSyncInterfaceError.recoveryRecipientMismatch
        }
        self.requestID = requestID
        self.scopeID = scopeID
        self.currentRecoveryRecipientID = currentRecoveryRecipientID
        self.replacementRecoveryRecipient = replacementRecoveryRecipient
        self.currentGenerationID = currentGenerationID
        self.replacementGenerationID = replacementGenerationID
        self.expectedFreshnessCommitment = expectedFreshnessCommitment
        self.blindConfirmation = blindConfirmation
    }
}
