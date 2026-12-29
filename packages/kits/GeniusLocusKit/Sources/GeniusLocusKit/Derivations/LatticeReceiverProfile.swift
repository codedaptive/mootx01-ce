import Foundation
import LatticeLib

/// Approved local metadata is enough to accept a remote derivation. No model,
/// weights or provider object is consulted on the receiving device.
public struct LatticeReceiverProfile: Sendable {
    public let catalog: LatticeLabelCatalog
    public let policy: LatticeScorePolicy
    public init(catalog: LatticeLabelCatalog, policy: LatticeScorePolicy) {
        self.catalog = catalog; self.policy = policy
    }
}
