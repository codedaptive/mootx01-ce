import Foundation

/// Opaque evidence that a recovery descriptor was confirmed out of band.
///
/// The bytes are verifier input and do not claim confirmation,
/// biometric approval, or enrollment occurred.
public struct BlindRecoveryConfirmationEvidence: Sendable, Hashable {
    public let recoveryRecipientID: UUID
    public let challengeID: UUID
    public let evidenceBytes: Data

    public init(
        recoveryRecipientID: UUID,
        challengeID: UUID,
        evidenceBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            evidenceBytes,
            field: "blindRecoveryConfirmationEvidenceBytes"
        )
        self.recoveryRecipientID = recoveryRecipientID
        self.challengeID = challengeID
        self.evidenceBytes = evidenceBytes
    }
}
