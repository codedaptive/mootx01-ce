import Foundation

/// Explicit break-glass request bound to one scope and external head commitment.
public struct BreakGlassRecoveryRequest: Sendable, Hashable {
    public let requestID: UUID
    public let scopeID: SecretScopeID
    public let recoveryRecipientID: UUID
    public let sealedGenerationID: SecretGenerationID
    public let expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment
    public let blindConfirmation: BlindRecoveryConfirmationEvidence

    public init(
        requestID: UUID,
        scopeID: SecretScopeID,
        recoveryRecipientID: UUID,
        sealedGenerationID: SecretGenerationID,
        expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment,
        blindConfirmation: BlindRecoveryConfirmationEvidence
    ) throws {
        guard
            recoveryRecipientID == blindConfirmation.recoveryRecipientID,
            scopeID == expectedFreshnessCommitment.scopeID
        else {
            throw SecretSyncInterfaceError.recoveryRecipientMismatch
        }
        self.requestID = requestID
        self.scopeID = scopeID
        self.recoveryRecipientID = recoveryRecipientID
        self.sealedGenerationID = sealedGenerationID
        self.expectedFreshnessCommitment = expectedFreshnessCommitment
        self.blindConfirmation = blindConfirmation
    }
}
