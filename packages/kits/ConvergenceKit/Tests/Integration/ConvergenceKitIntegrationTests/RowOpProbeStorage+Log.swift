// RowOpProbeStorage+Log.swift: the observation and completion log RowOpProbeStorage shares, for the Federation expunge fence suite.

import Foundation
import PersistenceKit

extension RowOpProbeStorage {
    /// The observations and transaction completions seen so far, in order, shared by every row
    /// store this storage hands out.
    final class Log: @unchecked Sendable {
        private let lock = NSLock()
        private var traced: [Observation] = []
        private var finished: [Completion] = []
        func append(_ call: Call, transactionID: UUID?, isolation: IsolationLevel?) {
            lock.lock(); defer { lock.unlock() }
            traced.append(Observation(call: call, transactionID: transactionID, isolation: isolation))
        }
        func complete(_ transactionID: UUID, rolledBack: Bool) {
            lock.lock(); defer { lock.unlock() }
            finished.append(Completion(transactionID: transactionID, rolledBack: rolledBack))
        }
        var observations: [Observation] { lock.lock(); defer { lock.unlock() }; return traced }
        var completions: [Completion] { lock.lock(); defer { lock.unlock() }; return finished }
    }
}
