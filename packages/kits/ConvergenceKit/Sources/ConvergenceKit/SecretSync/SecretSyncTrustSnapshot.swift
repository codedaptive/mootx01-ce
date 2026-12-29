import Foundation

/// Atomic exact view of approved credentials and the one global trusted group.
public struct SecretSyncTrustSnapshot: Sendable, Hashable {
    public let approvedDevices: ApprovedDeviceTrustSnapshot
    public let globalTrustedGroup: GlobalTrustedGroupSnapshot

    public init(
        approvedDevices: ApprovedDeviceTrustSnapshot,
        globalTrustedGroup: GlobalTrustedGroupSnapshot
    ) throws {
        guard approvedDevices.policyEpoch == globalTrustedGroup.policyEpoch else {
            throw SecretSyncInterfaceError.trustSnapshotEpochMismatch
        }
        let approvedIDs = Set(
            approvedDevices.credentials.map(\.credentialID)
        )
        guard globalTrustedGroup.memberCredentialIDs.allSatisfy(
            approvedIDs.contains
        ) else {
            throw SecretSyncInterfaceError
                .trustedGroupContainsUnapprovedCredential
        }
        self.approvedDevices = approvedDevices
        self.globalTrustedGroup = globalTrustedGroup
    }
}
