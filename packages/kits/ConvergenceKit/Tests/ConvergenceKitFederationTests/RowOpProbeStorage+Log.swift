// RowOpProbeStorage.Log: the shared, ordered log of probed calls.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    /// The calls seen so far, in order, shared by every row store this storage hands out.
    final class Log: @unchecked Sendable {
        private let lock = NSLock()
        private var stored: [Call] = []
        private var traced: [Observation] = []
        private var finished: [Completion] = []
        func append(_ call: Call, transactionID: UUID? = nil, isolation: IsolationLevel? = nil,
                    bindings: [TypedValue] = []) {
            lock.lock(); defer { lock.unlock() }
            stored.append(call)
            traced.append(Observation(call: call, transactionID: transactionID,
                                      isolation: isolation, bindings: bindings))
        }
        func complete(_ transactionID: UUID, rolledBack: Bool) {
            lock.lock(); defer { lock.unlock() }
            finished.append(Completion(transactionID: transactionID, rolledBack: rolledBack))
        }
        var observations: [Observation] { lock.lock(); defer { lock.unlock() }; return traced }
        var completions: [Completion] { lock.lock(); defer { lock.unlock() }; return finished }
        var calls: [Call] { lock.lock(); defer { lock.unlock() }; return stored }
        func calls(on table: String) -> [Call] { calls.filter { $0.table == table } }
        /// The calls on `table` made after the first `mark` calls.
        func calls(on table: String, after mark: Int) -> [Call] {
            calls.dropFirst(mark).filter { $0.table == table }
        }
    }
}
