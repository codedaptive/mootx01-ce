import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import QueueKit
import SubstrateTypes
import Synchronization

final class BM25RebuildDuty: BM25RebuildScheduling {
    static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit.BM25RebuildDuty")
    let queue: QueueKit
    let gate: (any QueueClaimGate)?
    let store: InvertedIndexStore
    private let worker = Mutex<Task<Void, Never>?>(nil)
    private let sender = Mutex<(task: Task<Void, Never>?, requested: Bool)>((nil, false))

    init(queue: QueueKit, gate: (any QueueClaimGate)?, store: InvertedIndexStore) {
        self.queue = queue
        self.gate = gate
        self.store = store
    }

    func mount(on store: isolated InvertedIndexStore) {
        store.setRebuildScheduler(self)
        start()
    }

    func start() {
        worker.withLock { task in
            guard task == nil else { return }
            task = Task { [weak self] in
                while !Task.isCancelled {
                    guard let pause = await self?.runPass() else { return }
                    if pause > .zero { try? await Task.sleep(for: pause) }
                }
            }
        }
    }

    func stop() async {
        await store.detachRebuildScheduler(self)
        let task = worker.withLock { $0 }
        task?.cancel()
        await task?.value
        await sender.withLock { $0.task }?.value
    }

    func scheduleRebuild() {
        sender.withLock { state in
            state.requested = true
            guard state.task == nil else { return }
            state.task = Task {
                while takeRequest() { await sendIfNeeded() }
            }
        }
    }

    private func takeRequest() -> Bool {
        sender.withLock { state in
            guard state.requested else {
                state.task = nil
                return false
            }
            state.requested = false
            return true
        }
    }

    func sendIfNeeded() async {
        do {
            guard try await !hasLiveJob() else { return }
            let job = Job(id: bm25RebuildJobID, streamID: bm25RebuildStream, submittedAt: .zero, payload: Data())
            for attempt in 0...1 {
                try await purgeDone()
                do {
                    try await queue.send(job)
                    return
                } catch QueueError.writeFailed(let cause) {
                    guard case StorageError.duplicateKey = cause else { throw cause }
                    if try await hasLiveJob() { return }
                    if attempt == 1 { throw cause }
                }
            }
        } catch {
            Self.log.error("Scheduling rebuild failed: \(error)")
        }
    }

    func purgeDone() async throws {
        while try await queue.purgeCompleted(stream: bm25RebuildStream, submittedBefore: .distantFuture, limit: 128) > 0 {}
    }

    private func hasLiveJob() async throws -> Bool {
        try await queue.liveJobs(stream: bm25RebuildStream).contains { $0.id == bm25RebuildJobID }
    }
}
