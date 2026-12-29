import Testing
import CorpusKit
import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private actor FatalReports {
    private(set) var errors: [EncoderError] = []
    func append(_ error: EncoderError) { errors.append(error) }
}

@Suite struct SpanEncoderLaneWatchTests {
    @Test func forwardsResultsAndControlOperations() async throws {
        let base = ScriptedSpanEncoder()
        let reports = FatalReports()
        let watch = SpanEncoderLaneWatch(base: base, deadCause: { nil }) { await reports.append($0) }
        #expect(watch.spec == .floor)
        #expect(await watch.computePlacement() == .on(.gpu))
        await watch.reattemptEngine()
        #expect(await base.reattempts == 1)
        #expect(try await watch.encodeQuery("query") == [0.25, 0.75])
        #expect(try await watch.encodeSpans(["one", "two"]) == [[0.5, 0.5], [0.5, 0.5]])
        #expect(await base.queries == ["query"])
        #expect(await base.batches == [["one", "two"]])
        #expect(await reports.errors.isEmpty)
    }

    @Test func deadLaneDoesNotReattemptEngine() async {
        let base = ScriptedSpanEncoder()
        let watch = SpanEncoderLaneWatch(base: base, deadCause: { "stopped" }) { _ in }
        await watch.reattemptEngine()
        #expect(await base.reattempts == 0)
    }

    @Test func liveLaneReattemptsEngine() async {
        let base = ScriptedSpanEncoder()
        let watch = SpanEncoderLaneWatch(base: base, deadCause: { nil }) { _ in }
        await watch.reattemptEngine()
        #expect(await base.reattempts == 1)
    }

    @Test func deadLaneRejectsBothEncodingCallsWithoutNotifyingAgain() async throws {
        let base = ScriptedSpanEncoder()
        let reports = FatalReports()
        let watch = SpanEncoderLaneWatch(base: base, deadCause: { "stopped" }) { await reports.append($0) }
        await #expect(throws: EncoderError.modelDead("stopped")) { try await watch.encodeQuery("query") }
        await #expect(throws: EncoderError.modelDead("stopped")) { try await watch.encodeSpans(["span"]) }
        #expect(await base.queries.isEmpty)
        #expect(await base.batches.isEmpty)
        #expect(await reports.errors.isEmpty)
    }

    @Test(arguments: [EncoderError.deadlineExceeded("late"), .modelDead("broken")])
    func fatalErrorsAreReportedOncePerThrowAndRethrown(error: EncoderError) async throws {
        let reports = FatalReports()
        let watch = SpanEncoderLaneWatch(base: ScriptedSpanEncoder(failure: error), deadCause: { nil }) { await reports.append($0) }
        await #expect(throws: error) { try await watch.encodeQuery("query") }
        #expect(await reports.errors == [error])
        await #expect(throws: error) { try await watch.encodeSpans(["span"]) }
        #expect(await reports.errors == [error, error])
    }

    @Test func nonFatalErrorsAreRethrownWithoutReporting() async throws {
        let error = EncoderError.inferenceFailed("deadlineExceeded")
        let reports = FatalReports()
        let watch = SpanEncoderLaneWatch(base: ScriptedSpanEncoder(failure: error), deadCause: { nil }) { await reports.append($0) }
        await #expect(throws: error) { try await watch.encodeQuery("query") }
        await #expect(throws: error) { try await watch.encodeSpans(["span"]) }
        #expect(await reports.errors.isEmpty)
    }
}
