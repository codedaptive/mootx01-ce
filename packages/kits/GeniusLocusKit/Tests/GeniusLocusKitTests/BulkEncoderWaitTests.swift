import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct BulkEncoderWaitTests {
    @Test(arguments: [true, false])
    func waitsForRunningLoadAndTakesItsOutcome(loadSucceeds: Bool) async {
        let encoder = ScriptedSpanEncoder()
        let (gate, release) = AsyncStream<Void>.makeStream()
        let (loadStarted, loadStartedSignal) = AsyncStream<Void>.makeStream()
        let task = Task<BulkSpanEncoderLoad, Never> {
            loadStartedSignal.yield(())
            for await _ in gate {}
            return loadSucceeds ? .loaded(encoder) : .failed
        }
        var started = loadStarted.makeAsyncIterator()
        _ = await started.next()
        let waiting = Task { await BulkEncoderWait.outcome(of: task) }
        release.finish()
        guard case .finished(let result) = await waiting.value else {
            Issue.record("expected finished")
            return
        }
        switch (loadSucceeds, result) {
        case (true, .loaded(let loaded)): #expect((loaded as? ScriptedSpanEncoder) === encoder)
        case (false, .failed): break
        default: Issue.record("unexpected load outcome")
        }
    }

    @Test func cancelledWaitReturnsCancelled() async {
        let (stream, gate) = AsyncStream<Void>.makeStream()
        defer { gate.finish() }
        let task = Task<BulkSpanEncoderLoad, Never> {
            for await _ in stream {}
            return .withdrawn
        }
        let waiting = Task { await BulkEncoderWait.outcome(of: task) }
        waiting.cancel()
        if case .cancelled = await waiting.value {} else { Issue.record("expected cancelled") }
        #expect(task.isCancelled == false)
    }
}
