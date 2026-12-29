import Foundation

/// Recovery provenance that is intentionally not a device credential.
public struct GlobalRecoveryEnrollmentAuthority:
    Sendable,
    Codable,
    Hashable
{
    public let requestID: UUID
    public let recoveryRecipientID: UUID

    public init(requestID: UUID, recoveryRecipientID: UUID) {
        self.requestID = requestID
        self.recoveryRecipientID = recoveryRecipientID
    }
}
