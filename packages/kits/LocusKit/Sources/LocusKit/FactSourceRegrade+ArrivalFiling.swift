import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// An inbound row as it is filed, with the demotion its filing carries.
    struct ArrivalFiling: Sendable {
        let values: [String: TypedValue]
        let demotion: ArrivalDemotion?
    }
}
