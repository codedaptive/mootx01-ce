import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

/// Dream-cycle bracket markers.
///
/// The caller supplies ONE session id per cycle (`sessionID:` on `pump`,
/// `pumpOnEvent`, and `triggerDreamingCycle`). The daemon passes that id
/// unchanged to the sink's `dreamCycleWillStart` / `dreamCycleDidEnd` hooks —
/// start before step 1, end after the cycle's last write — so a production
/// sink (`EstateDreamingSink`) can bracket the cycle in the estate audit log
/// and CYCLE-dreamt time becomes attributable from the audit log alone.
@Suite("DreamCycleBracketTests")
struct DreamCycleBracketTests {

    /// Contract vector T = 1_000_000 s (neuron-determinism-callers contract,
    /// "Test vectors"). The Rust port asserts the same instant, so both ports
    /// check identical timestamps.
    private let vectorT = Date(timeIntervalSince1970: 1_000_000)

    /// Records the lifecycle hook calls the daemon makes, in order.
    private actor BracketRecordingSink: DreamingProposalSink {
        private(set) var events: [(hook: String, sessionID: String, now: Date)] = []

        func propose(_ frame: ProposeFrame, now: Date) async throws {}
        func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
        func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }
        func dreamCycleWillStart(sessionID: String, now: Date) async {
            events.append(("start", sessionID, now))
        }
        func dreamCycleDidEnd(sessionID: String, now: Date) async {
            events.append(("end", sessionID, now))
        }
        func recorded() -> [(hook: String, sessionID: String, now: Date)] { events }
    }

    private actor EmptyReader: DreamingSubstrateReader {
        func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }
        func drainDreamingWindow() async throws -> [[String]] { [] }
        func existingTunnels() async throws -> [Tunnel] { [] }
    }

    @Test("V1: triggerDreamingCycle brackets the cycle under the sessionID it is given")
    func triggerBracketsUnderCallerID() async throws {
        try await withSharedIntellectusLock {
            let sink = BracketRecordingSink()
            let daemon = NeuronKit.dreamingDaemon(
                reader: EmptyReader(),
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore())

            _ = try await daemon.triggerDreamingCycle(now: vectorT, sessionID: "cycle-a")

            let events = await sink.recorded()
            #expect(events.map { $0.hook } == ["start", "end"])
            #expect(events.map { $0.sessionID } == ["cycle-a", "cycle-a"])
            // Both hooks receive the cycle's deterministic `now`.
            #expect(events.map { $0.now } == [vectorT, vectorT])
        }
    }

    @Test("V2: two cycles bracket under the ids they were given, in order")
    func twoCyclesBracketUnderTheirOwnIDs() async throws {
        try await withSharedIntellectusLock {
            let sink = BracketRecordingSink()
            let daemon = NeuronKit.dreamingDaemon(
                reader: EmptyReader(),
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore())

            let second = vectorT.addingTimeInterval(60)
            _ = try await daemon.triggerDreamingCycle(now: vectorT, sessionID: "cycle-a")
            _ = try await daemon.triggerDreamingCycle(now: second, sessionID: "cycle-b")

            let events = await sink.recorded()
            #expect(events.map { $0.hook } == ["start", "end", "start", "end"])
            #expect(events.map { $0.sessionID } == ["cycle-a", "cycle-a", "cycle-b", "cycle-b"])
            #expect(events.map { $0.now } == [vectorT, vectorT, second, second])
        }
    }

    @Test("V3: pump in timer mode brackets its first fire under the sessionID it is given")
    func pumpBracketsUnderCallerID() async throws {
        try await withSharedIntellectusLock {
            let sink = BracketRecordingSink()
            let daemon = NeuronKit.dreamingDaemon(
                reader: EmptyReader(),
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore(),
                triggerMode: .timer)

            // The first timer pump has no prior fire to wait on, so it fires.
            let report = try await daemon.pump(now: vectorT, sessionID: "timer-1")
            _ = try #require(report, "the first timer pump must fire")

            let events = await sink.recorded()
            #expect(events.map { $0.hook } == ["start", "end"])
            #expect(events.map { $0.sessionID } == ["timer-1", "timer-1"])
            #expect(events.map { $0.now } == [vectorT, vectorT])
        }
    }

    @Test("V4: pumpOnEvent in event mode brackets its fire under the sessionID it is given")
    func pumpOnEventBracketsUnderCallerID() async throws {
        try await withSharedIntellectusLock {
            let sink = BracketRecordingSink()
            let daemon = NeuronKit.dreamingDaemon(
                reader: EmptyReader(),
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore(),
                triggerMode: .event)

            // The event gate is `observationCount >= threshold`, so the threshold
            // itself is the smallest count that fires. DreamingPolicy.default and
            // the daemon's init default both use 1 (DreamingPolicy.swift:77,
            // DreamingDaemon.swift:255); an empty policy store leaves the daemon on
            // its init policy.
            let threshold = DreamingPolicy.default.eventObservationThreshold
            let report = try await daemon.pumpOnEvent(
                observationCount: threshold,
                now: vectorT,
                sessionID: "event-1")
            _ = try #require(report, "an event at the threshold must fire")

            let events = await sink.recorded()
            #expect(events.map { $0.hook } == ["start", "end"])
            #expect(events.map { $0.sessionID } == ["event-1", "event-1"])
            #expect(events.map { $0.now } == [vectorT, vectorT])
        }
    }
}
