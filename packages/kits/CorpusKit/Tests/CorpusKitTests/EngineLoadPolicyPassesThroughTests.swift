import Testing
import CorpusKit
@testable import CorpusKitProviders

private actor PolicyLatch {
    private var opened = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    func wait() async {
        if opened { return }
        await withCheckedContinuation { waiters.append($0) }
    }

    func open() {
        opened = true
        let pending = waiters
        waiters.removeAll()
        for waiter in pending { waiter.resume() }
    }
}

private struct PlainPolicyError: Error {}

@Suite("Engine load policy pass-through")
struct EngineLoadPolicyPassesThroughTests {
    @Test("an operation cancellation outside a cancelled task does not pass through")
    func uncancelledCancellation() {
        #expect(!Task.isCancelled)
        #expect(!EngineLoadPolicy.passesThrough(CancellationError()))
    }

    @Test("a caller cancellation passes through")
    func cancelledCancellation() async {
        let ready = PolicyLatch()
        let proceed = PolicyLatch()
        let task = Task {
            await ready.open()
            await proceed.wait()
            return (Task.isCancelled, EngineLoadPolicy.passesThrough(CancellationError()))
        }
        await ready.wait()
        task.cancel()
        await proceed.open()
        let (cancelled, passesThrough) = await task.value
        #expect(cancelled)
        #expect(passesThrough)
    }

    @Test("a deadline error passes through")
    func deadlineExceeded() {
        #expect(EngineLoadPolicy.passesThrough(EncoderError.deadlineExceeded("deadline")))
    }

    @Test("a dead model error passes through")
    func modelDead() {
        #expect(EngineLoadPolicy.passesThrough(EncoderError.modelDead("dead")))
    }

    @Test("an inference error does not pass through")
    func inferenceFailed() {
        #expect(!EngineLoadPolicy.passesThrough(EncoderError.inferenceFailed("inference")))
    }

    @Test("a load error does not pass through")
    func loadFailed() {
        #expect(!EngineLoadPolicy.passesThrough(EncoderError.loadFailed("load")))
    }

    @Test("an unrelated error does not pass through")
    func plainError() {
        #expect(!EngineLoadPolicy.passesThrough(PlainPolicyError()))
    }
}
