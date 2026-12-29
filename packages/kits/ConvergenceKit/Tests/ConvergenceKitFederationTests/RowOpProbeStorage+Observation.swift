// RowOpProbeStorage.Observation: one logged call with its transaction context and bindings.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    /// Records the actual transaction context and every predicate/write binding,
    /// including table_name, before an operation is forwarded or refused.
    struct Observation: Sendable {
        let call: Call
        let transactionID: UUID?
        let isolation: IsolationLevel?
        let bindings: [TypedValue]
    }
}
