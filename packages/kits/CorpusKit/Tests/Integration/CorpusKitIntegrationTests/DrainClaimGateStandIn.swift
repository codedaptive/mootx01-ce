import Foundation
import QueueKit
import Synchronization
@testable import CorpusKit

actor DrainClaimGateStandIn: QueueClaimGate {
    nonisolated private let refusal = Mutex((triggered: false, refused: false))
    nonisolated private let workerTask = Mutex<Int?>(nil)
    private(set) var isOpen: Bool
    private(set) var asks = 0
    private(set) var workerAsks = 0
    private(set) var samples: [Bool] = []
    /// The samples taken on asks from the identified content drain worker task, in order.
    private(set) var workerSamples: [Bool] = []
    private let sampler: (@Sendable () -> Bool)?
    private let asyncSampler: (@Sendable () async -> Bool)?
    private(set) var asyncSamples: [Bool] = []
    private var waiters: [UUID: (Int, CheckedContinuation<Int?, Never>, Task<Void, Never>)] = [:]
    private var workerWaiters: [UUID: (Int, CheckedContinuation<Int?, Never>, Task<Void, Never>)] = [:]

    init(open: Bool = false, sampler: (@Sendable () -> Bool)? = nil,
         asyncSampler: (@Sendable () async -> Bool)? = nil) {
        isOpen = open
        self.sampler = sampler
        self.asyncSampler = asyncSampler
    }

    func mayClaim() async -> Bool {
        if let sampler { samples.append(sampler()) }
        if let asyncSampler {
            let sample = await asyncSampler()
            asyncSamples.append(sample)
        }
        asks += 1
        let current = withUnsafeCurrentTask { $0?.hashValue }
        if let current, workerTask.withLock({ $0 == current }) {
            if sampler != nil, let sample = samples.last { workerSamples.append(sample) }
            workerAsks += 1
            let ready = workerWaiters.filter { workerAsks >= $0.value.0 }
            for (id, (_, continuation, timeout)) in ready {
                workerWaiters.removeValue(forKey: id)
                timeout.cancel()
                continuation.resume(returning: workerAsks)
            }
        }
        let ready = waiters.filter { asks >= $0.value.0 }
        for (id, (_, continuation, timeout)) in ready {
            waiters.removeValue(forKey: id)
            timeout.cancel()
            continuation.resume(returning: asks)
        }
        return isOpen && !refusal.withLock { $0.refused }
    }

    nonisolated func identifyCurrentWorker() {
        let current = withUnsafeCurrentTask { $0?.hashValue }
        workerTask.withLock { $0 = current }
    }

    nonisolated func refuseOnFirstObservation() {
        refusal.withLock { state in
            guard !state.triggered else { return }
            state.triggered = true
            state.refused = true
        }
    }

    nonisolated var hasRefusedOnObservation: Bool { refusal.withLock { $0.triggered } }

    func open() {
        refusal.withLock { $0.refused = false }
        isOpen = true
    }

    func close() -> Int {
        isOpen = false
        return asks
    }

    /// Closes the gate and returns the identified worker's ask count at the close.
    func closeForWorker() -> Int {
        isOpen = false
        return workerAsks
    }

    func waitForAsks(atLeast count: Int) async -> Int? {
        if asks >= count { return asks }
        let id = UUID()
        return await withCheckedContinuation { continuation in
            let timeout = Task {
                try? await Task.sleep(for: .seconds(30))
                if !Task.isCancelled { expire(id) }
            }
            waiters[id] = (count, continuation, timeout)
        }
    }

    func waitForWorkerAsks(atLeast count: Int) async -> Int? {
        if workerAsks >= count { return workerAsks }
        let id = UUID()
        return await withCheckedContinuation { continuation in
            let timeout = Task {
                try? await Task.sleep(for: .seconds(30))
                if !Task.isCancelled { expireWorker(id) }
            }
            workerWaiters[id] = (count, continuation, timeout)
        }
    }

    private func expireWorker(_ id: UUID) {
        workerWaiters.removeValue(forKey: id)?.1.resume(returning: nil)
    }

    private func expire(_ id: UUID) {
        waiters.removeValue(forKey: id)?.1.resume(returning: nil)
    }
}

