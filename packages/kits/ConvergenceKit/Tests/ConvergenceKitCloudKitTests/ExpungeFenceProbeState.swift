// ExpungeFenceProbeState.swift: the state an `ExpungeFenceProbe` shares with its row stores and transactions.

import Foundation
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

/// The state a probe and every row store and transaction it hands out share.
final class ExpungeFenceProbeState: @unchecked Sendable {
    let refusing: Set<CloudKitRowOpProbeStorage.Call>
    let holding: Set<CloudKitRowOpProbeStorage.Call>
    let log = CloudKitRowOpProbeStorage.Log()
    let fenceReads: AsyncStream<Void>
    let held: AsyncStream<Void>
    let released: AsyncStream<Void>
    private let fenceReadSignal: AsyncStream<Void>.Continuation
    private let heldSignal: AsyncStream<Void>.Continuation
    private let releaseSignal: AsyncStream<Void>.Continuation
    private let lock = NSLock()
    private var holdTaken = false

    struct Observation: Sendable {
        let call: CloudKitRowOpProbeStorage.Call
        let transactionID: UUID?
        let isolation: IsolationLevel?
        let bindings: [TypedValue]
    }
    private var traced: [Observation] = []
    var observations: [Observation] { lock.lock(); defer { lock.unlock() }; return traced }

    private func record(_ observation: Observation) {
        lock.lock(); defer { lock.unlock() }
        traced.append(observation)
    }

    init(refusing: Set<CloudKitRowOpProbeStorage.Call>, holding: Set<CloudKitRowOpProbeStorage.Call>) {
        self.refusing = refusing
        self.holding = holding
        (fenceReads, fenceReadSignal) = AsyncStream<Void>.makeStream()
        (held, heldSignal) = AsyncStream<Void>.makeStream()
        (released, releaseSignal) = AsyncStream<Void>.makeStream()
    }

    /// Records `call`, refuses it when it is in `refusing`, and holds the first call in `holding`
    /// until `release()`.
    func enter(_ call: CloudKitRowOpProbeStorage.Call, transactionID: UUID?, isolation: IsolationLevel?,
               bindings: [TypedValue]) async throws {
        record(Observation(call: call, transactionID: transactionID, isolation: isolation, bindings: bindings))
        log.append(call)
        if refusing.contains(call) {
            throw StorageError.invalidQuery(detail: ExpungeFenceProbe.refusalDetail)
        }
        if holding.contains(call), claimHold() {
            heldSignal.yield()
            for await _ in released { break }
        }
    }

    func release() {
        releaseSignal.yield()
        releaseSignal.finish()
    }

    /// One signal per completed enqueue transaction, regardless of repeated reads.
    func completedFenceTransaction(_ reads: CloudKitRowOpProbeStorage.Log) {
        if reads.calls.contains(where: { $0.table == fenceTable }) {
            fenceReadSignal.yield()
        }
    }

    private func claimHold() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard !holdTaken else { return false }
        holdTaken = true
        return true
    }
}
