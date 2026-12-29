import Foundation

/// Opaque provider output for a staged recovery request.
///
/// The value is evidence for a later gate. It does not assert that recovery,
/// rotation, enrollment, or any cryptographic operation succeeded.
public struct RecoveryOperationEvidence: Sendable, Hashable {
    public let requestID: UUID
    public let evidenceBytes: Data

    public init(
        requestID: UUID,
        evidenceBytes: Data
    ) throws {
        try SecretSyncContractBounds.requireOpaqueBytes(
            evidenceBytes,
            field: "recoveryOperationEvidenceBytes"
        )
        self.requestID = requestID
        self.evidenceBytes = evidenceBytes
    }
}
