import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public struct LatticeApplyResult: Sendable {
    public let request: LatticeApplyRequest
    public let disposition: LatticeApplyDisposition
}
