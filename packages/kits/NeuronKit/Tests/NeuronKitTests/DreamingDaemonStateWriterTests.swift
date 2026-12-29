import Foundation
import Testing
@testable import NeuronKit

private enum WriterFailure: Error { case injected }

private func writerState(_ cycle: Int) -> DreamingDaemonState {
    DreamingDaemonState(lastTickAt: nil, proposedKeys: [], lastReindexVocab: -1,
                         consolidated: [:], cycleCount: cycle)
}

private actor WriterStore: DreamingPolicyStore {
    var writes: [DreamingDaemonState] = []
    var attempts = 0
    var inFlight = 0
    var maxInFlight = 0
    var failNext = false
    var suspendFirst = false
    var firstStarted = false
    var firstWaiter: CheckedContinuation<Void, Never>?
    var releaseFirst: CheckedContinuation<Void, Never>?

    init(failNext: Bool = false, suspendFirst: Bool = false) {
        self.failNext = failNext
        self.suspendFirst = suspendFirst
    }
    func loadPolicy() async throws -> DreamingPolicy? { nil }
    func savePolicy(_ policy: DreamingPolicy) async throws {}
    func loadDaemonState() async throws -> DreamingDaemonState? { writes.last }
    func saveDaemonState(_ state: DreamingDaemonState) async throws {
        attempts += 1
        inFlight += 1
        maxInFlight = max(maxInFlight, inFlight)
        defer { inFlight -= 1 }
        if failNext {
            failNext = false
            throw WriterFailure.injected
        }
        if suspendFirst && attempts == 1 {
            firstStarted = true
            firstWaiter?.resume()
            firstWaiter = nil
            await withCheckedContinuation { releaseFirst = $0 }
        }
        writes.append(state)
    }
    func waitForFirst() async {
        if firstStarted { return }
        await withCheckedContinuation { firstWaiter = $0 }
    }
    func resumeFirst() { releaseFirst?.resume(); releaseFirst = nil }
}

@Suite struct DreamingDaemonStateWriterTests {
    @Test func equalStatesWriteOnce() async throws {
        let store = WriterStore()
        let writer = DreamingDaemonStateWriter(store: store)
        try await writer.save(writerState(1))
        try await writer.save(writerState(1))
        #expect(await store.writes == [writerState(1)])
    }

    @Test func changedStateIsWritten() async throws {
        let store = WriterStore()
        let writer = DreamingDaemonStateWriter(store: store)
        try await writer.save(writerState(1))
        try await writer.save(writerState(2))
        #expect(await store.writes == [writerState(1), writerState(2)])
    }

    @Test func restoredStateIsNotWrittenAgain() async throws {
        let store = WriterStore()
        let writer = DreamingDaemonStateWriter(store: store)
        await writer.restored(writerState(1))
        try await writer.save(writerState(1))
        #expect(await store.writes.isEmpty)
    }

    @Test func failedSavePropagatesAndIsRetried() async throws {
        let store = WriterStore(failNext: true)
        let writer = DreamingDaemonStateWriter(store: store)
        do {
            try await writer.save(writerState(1))
            Issue.record("Expected the store error")
        } catch WriterFailure.injected {
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        try await writer.save(writerState(1))
        #expect(await store.attempts == 2)
        #expect(await store.writes == [writerState(1)])
    }

    @Test func overlappingDifferentSavesFinishInOrder() async throws {
        let store = WriterStore(suspendFirst: true)
        let writer = DreamingDaemonStateWriter(store: store)
        let first = Task { try await writer.save(writerState(1)) }
        await store.waitForFirst()
        let second = Task { try await writer.save(writerState(2)) }
        while await writer.queuedSaveCount_testOnly() == 0, await store.maxInFlight < 2 {
            await Task.yield()
        }
        await store.resumeFirst()
        try await first.value
        try await second.value
        #expect(await store.maxInFlight == 1)
        #expect(await store.writes == [writerState(1), writerState(2)])
        try await writer.save(writerState(2))
        #expect(await store.attempts == 2)
        #expect(try await store.loadDaemonState()?.cycleCount == 2)
    }
}
