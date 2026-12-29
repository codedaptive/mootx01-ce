import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public struct LatticeScoreBatchReport: Sendable {
    public let scanned: Int
    public let scored: Int
    public let negative: Int
    public let deferred: Int
    public var waitingResource: Int = 0
    public var waitingResourceReason: String? = nil
    var outcomeBitmap: Int64 = 0
    static let gaveWayBit: Int64 = 1 << 0
    var gaveWay: Bool { outcomeBitmap & Self.gaveWayBit != 0 }
}
