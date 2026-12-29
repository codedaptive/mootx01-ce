import Foundation

/// Validated view of one authoritative committed head and its exact records.
///
/// Construction is module-internal so external callers cannot manufacture an
/// authoritative head without passing `SecretPolicyValidator`.
public struct SecretControlSnapshot: Sendable, Hashable {
    public var state: SecretTransitionState { .committed }
    public let commit: SecretTransitionCommit
    public let records: SecretControlRecords
    public let trustedDeviceRecords: [DeviceTrustRecord]

    init(
        commit: SecretTransitionCommit,
        records: SecretControlRecords,
        trustedDeviceRecords: [DeviceTrustRecord]
    ) throws {
        guard records.state == .committed else {
            throw SecretPolicyValidationError.currentHeadNotCommitted
        }
        self.commit = commit
        self.records = records
        self.trustedDeviceRecords = trustedDeviceRecords
    }
}
