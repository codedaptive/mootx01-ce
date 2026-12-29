import Foundation

/// Immutable admission answer for one stable credential UUID.
///
/// The zero-argument initializer is intentionally fail-closed.
public struct PurgeAdmissionSnapshot: Sendable, Hashable {
    public let status: PurgeAdmissionStatus
    public let pendingRequirementDigests: [SecretRecordDigest]

    public init(
        status: PurgeAdmissionStatus = .blocked,
        pendingRequirementDigests: [SecretRecordDigest] = []
    ) throws {
        guard status != .admitted || pendingRequirementDigests.isEmpty else {
            throw SecretSyncInterfaceError.admissionWouldBypassPendingPurge
        }
        self.status = status
        self.pendingRequirementDigests = pendingRequirementDigests.sorted {
            $0.bytes.lexicographicallyPrecedes($1.bytes)
        }
    }
}
