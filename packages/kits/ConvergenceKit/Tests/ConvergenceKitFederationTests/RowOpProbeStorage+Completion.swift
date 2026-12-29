// RowOpProbeStorage.Completion: how one probed transaction finished.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    struct Completion: Sendable {
        let transactionID: UUID
        let rolledBack: Bool
    }
}
