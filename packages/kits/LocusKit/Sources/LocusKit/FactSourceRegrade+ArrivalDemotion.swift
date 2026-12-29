import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// An inbound accepted fact filed contested on arrival: the row's id, its
    /// source, and the bitmap the peer sent. The seam appends its demotion
    /// event in the write's transaction (`appendArrivalDemotion`).
    struct ArrivalDemotion: Sendable {
        let factID: String
        let sourceID: String
        let sent: Int64
    }
}
