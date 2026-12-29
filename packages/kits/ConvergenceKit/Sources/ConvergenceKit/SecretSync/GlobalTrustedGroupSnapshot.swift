import Foundation

/// Immutable membership of the one global trusted group.
///
/// There is deliberately no group identifier: the store protocol exposes one
/// singleton snapshot and cannot select product-specific audience groups.
public struct GlobalTrustedGroupSnapshot: Sendable, Hashable {
    public let policyEpoch: UInt64
    public let memberCredentialIDs: [DeviceCredentialID]

    public init(
        policyEpoch: UInt64,
        memberCredentialIDs: [DeviceCredentialID]
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncInterfaceError.invalidPolicyEpoch
        }
        let sorted = memberCredentialIDs.sorted {
            $0.rawValue.uuidString.lowercased()
                < $1.rawValue.uuidString.lowercased()
        }
        for index in sorted.indices.dropFirst()
        where sorted[index] == sorted[index - 1] {
            throw SecretSyncInterfaceError.duplicateCredentialID
        }
        self.policyEpoch = policyEpoch
        self.memberCredentialIDs = sorted
    }
}
