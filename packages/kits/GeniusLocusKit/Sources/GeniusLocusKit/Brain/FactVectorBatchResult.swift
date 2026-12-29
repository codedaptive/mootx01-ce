import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

struct FactVectorBatchResult: Sendable, Equatable {
    let encoded: Int
    let reclaimed: Int
    let failed: Int
    var gaveWay = false
}
