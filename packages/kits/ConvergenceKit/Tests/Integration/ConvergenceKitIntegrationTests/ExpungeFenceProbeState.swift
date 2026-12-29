// ExpungeFenceProbeState.swift: the observations and completions ExpungeFenceProbe shares, for the CloudKit expunge fence suite.

import Foundation
import PersistenceKit

/// The state a probe and every row store and transaction it hands out share.
final class ExpungeFenceProbeState: @unchecked Sendable {
    let refusing: Set<RowOpCall.Call>
    private let lock = NSLock()

    struct Observation: Sendable {
        let call: RowOpCall.Call
        let transactionID: UUID?
        let isolation: IsolationLevel?
        let bindings: [TypedValue]
    }
    struct Completion: Sendable {
        let transactionID: UUID
        let rolledBack: Bool
    }
    private var traced: [Observation] = []
    private var finished: [Completion] = []
    var observations: [Observation] { lock.lock(); defer { lock.unlock() }; return traced }
    var completions: [Completion] { lock.lock(); defer { lock.unlock() }; return finished }

    private func record(_ observation: Observation) {
        lock.lock(); defer { lock.unlock() }
        traced.append(observation)
    }
    func complete(_ transactionID: UUID, rolledBack: Bool) {
        lock.lock(); defer { lock.unlock() }
        finished.append(Completion(transactionID: transactionID, rolledBack: rolledBack))
    }

    init(refusing: Set<RowOpCall.Call>) {
        self.refusing = refusing
    }

    /// Records `call`, and refuses it when it is in `refusing`.
    func enter(_ call: RowOpCall.Call, transactionID: UUID?, isolation: IsolationLevel?,
               bindings: [TypedValue]) async throws {
        record(Observation(call: call, transactionID: transactionID, isolation: isolation, bindings: bindings))
        if refusing.contains(call) {
            throw StorageError.invalidQuery(detail: ExpungeFenceProbe.refusalDetail)
        }
    }
}
