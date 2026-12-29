// RowOpProbeStorage.Call: one logged (table, operation) pair.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    struct Call: Hashable, Sendable {
        let table: String
        let op: Op
    }
}
