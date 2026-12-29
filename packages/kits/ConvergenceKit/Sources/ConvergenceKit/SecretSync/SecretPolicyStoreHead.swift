import Foundation

/// Immutable public identity of one committed policy head.
public struct SecretPolicyStoreHead: Sendable, Hashable {
    public let scopeID: SecretScopeID
    public let policyEpoch: UInt64
    public let commitDigest: SecretRecordDigest
    public let policyDigest: SecretRecordDigest

    public init(
        scopeID: SecretScopeID,
        policyEpoch: UInt64,
        commitDigest: SecretRecordDigest,
        policyDigest: SecretRecordDigest
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncInterfaceError.invalidPolicyEpoch
        }
        self.scopeID = scopeID
        self.policyEpoch = policyEpoch
        self.commitDigest = commitDigest
        self.policyDigest = policyDigest
    }
}
