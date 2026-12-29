// DreamingDaemonTests.swift
//
// Conformance tests for the dreaming daemon (NEURONKIT_SPEC § 12).
// Covers (peer-file mirror): Dreaming/DreamingDaemon.swift,
// Dreaming/DreamingDecision.swift, Dreaming/DreamingPolicy.swift,
// Dreaming/DreamingTriggerMode.swift, Dreaming/RewardSource.swift —
// the decision core, policy, trigger mode, and reward seam are
// exercised through the daemon over the shared seam fakes below.
// Covers C-1 (tick cadence), C-2 (confidence gate), C-6 (one diary
// entry per cycle), C-15 (reads RecallTraceItem.used as reward via the
// RewardSource seam), B-4 (idempotency), and dream-sink routing.
//
// All substrate interaction is through NeuronKit-owned seams; these
// tests inject in-memory fakes. They import GeniusLocusKit and LocusKit
// only for the value types (ProposeFrame, RecallTraceItem, DiaryEntry,
// Tunnel) — never for a write path (B-1). The clock is injected by
// passing `now` into every cycle/pump; there are no wall-clock sleeps.
//
// Drain model: FakeReader's drainDreamingWindow() pops the next window batch on
// each call and returns [] once the queue is empty, matching the dreaming queue's
// drain-once semantics (consumed jobs do not reappear). Tests that need N
// co-recall events for pair (a,b) seed windowBatches with N windows each
// containing [a,b].

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

// MARK: - In-memory seam fakes

private actor RecordingSink: DreamingProposalSink {
    struct DreamCall: Sendable {
        let pairs: [DreamTunnelPair]
        let changedBy: String
        let now: Date
    }
    private(set) var dreamCalls: [DreamCall] = []
    private(set) var proposals: [ProposeFrame] = []
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        dreamCalls.append(DreamCall(pairs: pairs, changedBy: changedBy, now: now))
    }
    private(set) var diaryEntries: [DiaryEntry] = []

    func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws { diaryEntries.append(entry) }
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }

    func proposalCount() -> Int { proposals.count }
    func diaryCount() -> Int { diaryEntries.count }
}

/// Drain-queue fake for DreamingSubstrateReader. Each call to
/// drainDreamingWindow() pops the next pre-seeded window batch from the
/// queue. When the queue is exhausted, returns [] — matching the real
/// dreaming-queue drain semantics (consumed jobs do not reappear).
///
/// Tests that need N co-recall events for pair (a, b) seed windowBatches
/// with N inner arrays each containing the string IDs of that pair.
///
/// Two separate tunnel lists separate the two suppression sources:
///   - `tunnels` — returned by existingTunnels(); ALPHA suppresses its
///     declared (not tombstoned, not dreamed) rows. These tests seed none.
///   - `dreamedTunnels` — returned by dreamedActiveTunnels(); used by
///     ALPHA duplicate suppression. Represents non-tombstoned dreamed tunnels.
///     Defaults to [] so tests that do not seed dreamed tunnels see an empty set.
private actor FakeReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem]
    /// Each element is one call's complete return value. Drained FIFO.
    private var windowBatches: [[[String]]]
    var tunnels: [Tunnel]
    /// Non-tombstoned dreamed tunnels for ALPHA duplicate suppression.
    var dreamedTunnels: [Tunnel]

    init(
        traces: [RecallTraceItem] = [],
        windowBatches: [[[String]]] = [],
        tunnels: [Tunnel] = [],
        dreamedTunnels: [Tunnel] = []
    ) {
        self.traces = traces
        self.windowBatches = windowBatches
        self.tunnels = tunnels
        self.dreamedTunnels = dreamedTunnels
    }

    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { traces }

    func drainDreamingWindow() async throws -> [[String]] {
        guard !windowBatches.isEmpty else { return [] }
        return windowBatches.removeFirst()
    }

    func existingTunnels() async throws -> [Tunnel] { tunnels }

    // Returns only non-tombstoned dreamed tunnels, matching the real
    // substrate's dreamedActiveTunnels() semantics. ALPHA uses this
    // for duplicate suppression so that retired (tombstoned) tunnels
    // do NOT block re-formation of the same pair.
    func dreamedActiveTunnels() async throws -> [Tunnel] { dreamedTunnels }

    func setTraces(_ t: [RecallTraceItem]) { traces = t }
    func setDreamedTunnels(_ t: [Tunnel]) { dreamedTunnels = t }
}

// MARK: - Builders

private let t0 = Date(timeIntervalSince1970: 1_800_000_000)

/// A recall-trace row with `used` set or clear (bit 0 of the bitmap).
/// `target` is the drawer ID, the same string used as the window endpoint, so the
/// reward map is keyed by drawer ID to match evidenceTargets = [endpointA, endpointB].
private func trace(_ target: String, used: Bool) -> RecallTraceItem {
    RecallTraceItem(
        target: target,
        recalledAt: t0,
        operationalBitmap: used ? RecallTraceItem.flagUsed : 0
    )
}

private func daemon(
    reader: FakeReader,
    sink: RecordingSink,
    policyStore: DreamingPolicyStore = InMemoryDreamingPolicyStore()
) -> DreamingDaemon {
    NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: policyStore)
}

// ISOLATION NOTE
// Every test that calls triggerDreamingCycle() or pump() acquires the
// shared Intellectus lock (IntellectusTestLock.swift) because those methods
// emit to the global Intellectus singleton. A concurrent telemetry test
// that has enabled monitoring and installed a capturing sink would see
// extra dreaming metrics, corrupting its exact-count assertions. Shared
// emitters run together but exclude telemetry captures across suite
// boundaries via cooperative async suspension (no thread blocked).
// Tests that do not call an emitting function (policy round-trip,
// trigger-mode default) do not hold the mutex.

@Suite("Dreaming daemon conformance")
struct DreamingDaemonTests {
    @Test func alphaPassingCandidateReachesDreamSinkNotPropose() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[["b", "a"], ["a", "b"], ["a", "b"]]])
            let sink = RecordingSink()
            let report = try await daemon(reader: reader, sink: sink).triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            let calls = await sink.dreamCalls
            #expect(calls.count == 1)
            let call = try #require(calls.first)
            #expect(call.pairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(call.changedBy == "dreaming-daemon")
            #expect(call.now == t0)
            #expect(await sink.proposalCount() == 0)
            #expect(report.proposalsEmitted.isEmpty)
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(report.diaryEntry.entry.contains("proposed 0"))
        }
    }

    @Test func alphaRetiredDreamedPairReachesSinkAgain() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[["a", "b"], ["a", "b"], ["a", "b"]],
                                [["a", "b"], ["a", "b"], ["a", "b"]]])
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)
            _ = try await d.triggerDreamingCycle(now: t0, sessionID: "one")
            await reader.setDreamedTunnels([])
            _ = try await d.triggerDreamingCycle(now: t0.addingTimeInterval(60), sessionID: "two")
            let calls = await sink.dreamCalls
            #expect(calls.count == 2)
            #expect(calls.map(\.pairs) == [[DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")],
                                           [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")]])
        }
    }

    @Test func thetaCandidatesStillPropose() async throws {
        try await withSharedIntellectusLock {
            let policy = DreamingPolicy(minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1, tickIntervalMs: 30_000)
            let sink = RecordingSink()
            let d = DreamingDaemon(reader: FakeReader(traces: [trace("a", used: true), trace("b", used: true)]),
                sink: sink, rewardSource: RecallTraceRewardSource(),
                policyStore: InMemoryDreamingPolicyStore(policy), policy: policy)
            let report = try #require(try await d.runThetaCycle(now: t0))
            #expect(await sink.proposalCount() == 1)
            #expect(await sink.dreamCalls.isEmpty)
            #expect(report.proposalsEmitted.count == 1)
            #expect(report.dreamedTunnelPairs.isEmpty)
        }
    }

    // MARK: - C-1: tick cadence (injectable clock, no wall-clock sleeps)

    @Test("C-1: tick fires on configured interval within tolerance")
    func c1TickFiresOnConfiguredIntervalWithinTolerance() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)
            try await d.registerDreamingPolicy(tickIntervalMs: 30_000)

            // First pump always fires (no prior tick).
            let first = try await d.pump(now: t0, sessionID: "test-cycle")
            #expect(first != nil)

            // Mid-interval: not yet due.
            let early = try await d.pump(now: t0.addingTimeInterval(29), sessionID: "test-cycle")
            #expect(early == nil, "tick must not fire before the interval elapses")

            // At the interval: fires.
            let second = try await d.pump(now: t0.addingTimeInterval(30), sessionID: "test-cycle")
            let secondReport = try #require(second)

            // Realised spacing must be within ±10% of the 30_000ms cadence.
            let spacingMs = secondReport.tickedAt.timeIntervalSince(first!.tickedAt) * 1000
            #expect(spacingMs >= 27_000)
            #expect(spacingMs <= 33_000)
        }
    }

    // MARK: - C-2: confidence (and attempts) gate

    // The FakeReader seeds three classes of drain window, one per pair:
    //   Strong (a, b):      3 windows; traces a+b used → attempts=3, confidence≈0.88
    //   LowConf (c, d):     5 windows; traces c+d unused → attempts=5, confidence≈0.05
    //   FewAttempts (e, f): 1 window;  traces e+f used → attempts=1 < minAttempts(3)
    // Only the strong candidate clears both gates (confidence ≥ 0.7 AND attempts ≥ 3).
    @Test("C-2: writes only above confidence and attempts")
    func c2WritesOnlyAboveConfidenceAndAttempts() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(
                traces: [
                    trace("a", used: true),  trace("b", used: true),
                    trace("c", used: false), trace("d", used: false),
                    trace("e", used: true),  trace("f", used: true),
                ],
                windowBatches: [[
                    // Strong: 3 co-recall events for (a, b).
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    // LowConf: 5 co-recall events for (c, d).
                    ["c", "d"], ["c", "d"], ["c", "d"], ["c", "d"], ["c", "d"],
                    // FewAttempts: 1 co-recall event for (e, f).
                    ["e", "f"],
                ]]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")

            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(report.belowThreshold == 2, "low-confidence and few-attempts candidates are gated out")
            #expect(report.proposalsEmitted.isEmpty)
        }
    }

    // MARK: - C-6: exactly one diary entry per cycle

    @Test("C-6: exactly one diary entry per cycle")
    func c6OneDiaryEntryPerCycle() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            _ = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            let afterOne = await sink.diaryCount()
            #expect(afterOne == 1)

            _ = try await d.triggerDreamingCycle(now: t0.addingTimeInterval(60), sessionID: "test-cycle")
            _ = try await d.triggerDreamingCycle(now: t0.addingTimeInterval(120), sessionID: "test-cycle")
            let afterThree = await sink.diaryCount()
            #expect(afterThree == 3, "every cycle writes exactly one DiaryEntry")
        }
    }

    // MARK: - C-15: reward source reads RecallTraceItem.used

    @Test("C-15: reward derived from RecallTraceItem.used")
    func c15RewardDerivedFromRecallTraceUsed() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(
                traces: [trace("r1", used: true), trace("r2", used: false)]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")

            // used → 1.0, unused → 0.0 (the live single-source reward).
            #expect(report.rewardByTarget["r1"] == 1.0)
            #expect(report.rewardByTarget["r2"] == 0.0)

            // The RewardSource seam is present and defaulted to the
            // recall-trace source; the explicit DiaryEntry.reward source is
            // seamed but not read (the field does not exist on the substrate).
            let kind = await d.rewardSourceKind()
            #expect(kind == .recallTrace)
        }
    }

    // MARK: - B-4: idempotency

    // The reader reports the first cycle's tunnel as active before cycle two.
    @Test("B-4: an active dreamed tunnel suppresses the second cycle")
    func b4SecondCycleOverSamePairProposesNothingNew() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(
                traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [
                    // Cycle 1: the pair clears both gates.
                    [["a", "b"], ["a", "b"], ["a", "b"]],
                    // Cycle 2: the active dreamed tunnel suppresses the pair.
                    [["a", "b"], ["a", "b"], ["a", "b"]],
                ]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let first = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            #expect(first.dreamedTunnelPairs.count == 1)
            await reader.setDreamedTunnels([Tunnel(
                id: "tun-1", sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
                targetWing: "w", targetRoom: "r", targetDrawerId: "b",
                label: "related", addedBy: "dreaming-daemon", filedAt: t0
            )])
            let second = try await d.triggerDreamingCycle(now: t0.addingTimeInterval(60), sessionID: "test-cycle")
            #expect(second.dreamedTunnelPairs.isEmpty)
            #expect(second.suppressedDuplicates >= 1)
            #expect(await sink.dreamCalls.count == 1)
            #expect(await sink.proposalCount() == 0)
        }
    }

    // MARK: - ALPHA writes through the dream sink, not propose

    @Test("ALPHA writes dreamed tunnels through the sink, never proposes them")
    func invariantAlphaWritesOnlyThroughDreamSink() async throws {
        try await withSharedIntellectusLock {
            // 3 windows for (a, b); traces a+b used → 3 attempts, high confidence.
            let reader = FakeReader(
                traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[["a", "b"], ["a", "b"], ["a", "b"]]]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")

            #expect(report.proposalsEmitted.isEmpty)
            #expect(await sink.proposalCount() == 0)
            #expect(await sink.dreamCalls.count == 1)
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            let diaryCount = await sink.diaryCount()
            #expect(diaryCount == 1)
        }
    }

    // MARK: - Step 5: active dreamed Tunnel suppresses a duplicate candidate

    // ALPHA reads dreamedActiveTunnels() for dreamed tunnels, so only
    // non-tombstoned dreamed tunnels participate in duplicate suppression.
    // An active dreamed tunnel for pair (a, b) must block a new write for
    // the same pair.
    @Test("duplicate of an active dreamed Tunnel is suppressed")
    func duplicateOfActiveDreamedTunnelIsSuppressed() async throws {
        try await withSharedIntellectusLock {
            let existing = Tunnel(
                id: "tun-1",
                sourceWing: "w", sourceRoom: "r", sourceDrawerId: "a",
                targetWing: "w", targetRoom: "r", targetDrawerId: "b",
                label: "related", addedBy: "user", filedAt: t0
            )
            // 9 windows → high attempts; traces a+b used → high confidence.
            // But the pair duplicates the active dreamed Tunnel → suppressed.
            // dreamedTunnels feeds dreamedActiveTunnels() — the ALPHA dedup path.
            let reader = FakeReader(
                traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    ["a", "b"], ["a", "b"], ["a", "b"],
                ]],
                dreamedTunnels: [existing]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            #expect(report.dreamedTunnelPairs.isEmpty, "candidate duplicates an active dreamed Tunnel")
            #expect(report.suppressedDuplicates >= 1)
        }
    }

    // MARK: - Step 5: retired Tunnel does not suppress re-formation

    // A tunnel retired (tombstoned by OMEGA) must not appear in
    // dreamedActiveTunnels(), so ALPHA must not suppress a new write for the
    // same pair. dreamedTunnels=[] models the tombstoned tunnel being absent.
    @Test("retired (tombstoned) Tunnel does not block re-formation of same pair")
    func retiredTunnelDoesNotSuppressReformation() async throws {
        try await withSharedIntellectusLock {
            // 9 windows → high attempts; traces used → high confidence.
            // dreamedTunnels is empty, simulating: the tunnel for (a, b) was
            // retired by OMEGA so it is no longer in dreamedActiveTunnels().
            // existingTunnels() is also empty — this test focuses purely on
            // the dreamed-active suppression path used by ALPHA.
            let reader = FakeReader(
                traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    ["a", "b"], ["a", "b"], ["a", "b"],
                ]],
                dreamedTunnels: []
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(report.proposalsEmitted.isEmpty)
        }
    }

    // MARK: - Step 4: EWC++ does not catastrophically overwrite priors

    // Cycle 1: 3 windows for (a, b); traces a+b used → confidence≈0.88,
    // consolidated[a|b] ≈ 0.88. Cycle 2: 3 more windows for same pair;
    // traces a+b now unused → fresh score≈0.05. EWC++ retention:
    // max(0.05, 0.88 × 0.9) = 0.792 ≥ 0.7 — prior association preserved.
    @Test("EWC++: prior association not catastrophically overwritten")
    func ewcPriorAssociationNotCatastrophicallyOverwritten() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader(
                traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [
                    // Cycle 1: used traces → high confidence, consolidates.
                    [["a", "b"], ["a", "b"], ["a", "b"]],
                    // Cycle 2: same pair, but traces flipped to unused — fresh
                    // score collapses. EWC++ retention must preserve the prior.
                    [["a", "b"], ["a", "b"], ["a", "b"]],
                ]
            )
            let sink = RecordingSink()
            let d = daemon(reader: reader, sink: sink)

            // Cycle 1: strong evidence consolidates a high confidence.
            let first = try await d.triggerDreamingCycle(now: t0, sessionID: "test-cycle")
            let key = DreamingDaemon.candidateKey("a", "b")
            let firstScore = try #require(first.candidateScores[key])
            #expect(firstScore >= 0.7)

            // Cycle 2: the SAME candidate now has only unused evidence — its
            // fresh contrastive score collapses toward 0. EWC++ retention must
            // keep the consolidated confidence from being wiped out.
            await reader.setTraces([trace("a", used: false), trace("b", used: false)])
            let second = try await d.triggerDreamingCycle(now: t0.addingTimeInterval(60), sessionID: "test-cycle")
            let secondScore = try #require(second.candidateScores[key])

            let freshRaw = DreamingDaemon.contrastiveConfidence(
                evidenceTargets: ["a", "b"],
                rewardByTarget: ["a": 0.0, "b": 0.0],
                baseline: 0.6
            )
            #expect(freshRaw < 0.1, "fresh score collapsed without retention")
            #expect(secondScore >= 0.7, "prior association preserved by EWC++ retention")
            #expect(secondScore > freshRaw)
        }
    }

    // MARK: - Policy round-trips through the manifest seam
    // No emitting call — lock not required.

    @Test("policy round-trips through the manifest seam")
    func policyRoundTripsThroughManifestSeam() async throws {
        let store = InMemoryDreamingPolicyStore()
        let reader = FakeReader()
        let sink = RecordingSink()
        let d = daemon(reader: reader, sink: sink, policyStore: store)

        try await d.registerDreamingPolicy(
            minSuccessRate: 0.5, minConfidence: 0.8, minAttempts: 5, tickIntervalMs: 10_000
        )

        // A fresh daemon over the same store loads the persisted policy.
        let d2 = daemon(reader: reader, sink: sink, policyStore: store)
        try await d2.loadPersistedPolicy()
        let loaded = await d2.currentPolicy()
        #expect(loaded == DreamingPolicy(
            minSuccessRate: 0.5, minConfidence: 0.8, minAttempts: 5, tickIntervalMs: 10_000
        ))
    }

    // MARK: - Trigger mode initial default is .timer
    // The bandit re-selects each cycle; the initial default before any
    // cycle has run is still .timer. No emitting call — lock not required.

    @Test("trigger mode defaults to timer")
    func triggerModeDefaultsToTimer() async throws {
        let d = daemon(reader: FakeReader(), sink: RecordingSink())
        let mode = await d.currentTriggerMode()
        #expect(mode == .timer)
        #expect(DreamingTriggerMode.default == .timer)
    }

    // MARK: - Trigger-source tests
    // These tests verify the three modes behave as named:
    //   .timer  — timer path fires; event path inactive
    //   .event  — event path fires on threshold; timer path inactive
    //   .hybrid — both paths active independently

    // Timer mode: pump fires on cadence; pumpOnEvent returns nil even
    // when observation count is above threshold.
    @Test("timer mode fires on cadence and NOT on event")
    func timerModeFiresOnCadenceNotOnEvent() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink = RecordingSink()
            // Construct a .timer-mode daemon with a short interval.
            let d = DreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore(),
                triggerMode: .timer,
                policy: DreamingPolicy(tickIntervalMs: 30_000)
            )
            // First pump always fires in timer mode (no prior tick).
            let first = try await d.pump(now: t0, sessionID: "test-cycle")
            #expect(first != nil, ".timer: first pump must fire")

            // pumpOnEvent must return nil regardless of observation count —
            // the event path is inactive in timer mode.
            let eventResult = try await d.pumpOnEvent(observationCount: 100, now: t0.addingTimeInterval(1), sessionID: "test-cycle")
            #expect(eventResult == nil, ".timer: pumpOnEvent must return nil (event path inactive)")

            // Timer fires after the cadence elapses.
            let second = try await d.pump(now: t0.addingTimeInterval(30), sessionID: "test-cycle")
            #expect(second != nil, ".timer: pump fires after interval")
        }
    }

    // Event mode: pumpOnEvent fires when observation count meets
    // threshold; pump returns nil (timer path inactive).
    @Test("event mode fires on observation threshold and NOT on timer")
    func eventModeFiresOnEventNotOnTimer() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink = RecordingSink()
            // Construct a .event-mode daemon with threshold = 2.
            // The policy is injected directly so the daemon starts with the
            // configured threshold without requiring a loadPersistedPolicy call.
            let d = DreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore(),
                triggerMode: .event,
                policy: DreamingPolicy(eventObservationThreshold: 2)
            )

            // pump must return nil — timer path is inactive in event mode.
            // The first pump would normally fire (no prior tick), but event
            // mode overrides that: the timer path is fully inactive.
            let timerResult = try await d.pump(now: t0, sessionID: "test-cycle")
            #expect(timerResult == nil, ".event: pump must return nil (timer path inactive)")

            // pumpOnEvent below threshold returns nil.
            let belowThreshold = try await d.pumpOnEvent(observationCount: 1, now: t0, sessionID: "test-cycle")
            #expect(belowThreshold == nil, ".event: pumpOnEvent below threshold must return nil")

            // pumpOnEvent at or above threshold fires.
            let atThreshold = try await d.pumpOnEvent(observationCount: 2, now: t0, sessionID: "test-cycle")
            #expect(atThreshold != nil, ".event: pumpOnEvent at threshold must fire")

            let aboveThreshold = try await d.pumpOnEvent(observationCount: 5, now: t0.addingTimeInterval(1), sessionID: "test-cycle")
            #expect(aboveThreshold != nil, ".event: pumpOnEvent above threshold must fire")
        }
    }

    // Hybrid mode: both pump (timer) AND pumpOnEvent (event) are
    // active independently. Neither path blocks the other.
    @Test("hybrid mode fires on BOTH timer and event independently")
    func hybridModeFiresOnBothTimerAndEvent() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink = RecordingSink()
            // Construct a .hybrid-mode daemon with threshold = 1.
            // The policy is injected directly so the daemon starts with the
            // configured thresholds without requiring a loadPersistedPolicy call.
            let d = DreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore(),
                triggerMode: .hybrid,
                policy: DreamingPolicy(tickIntervalMs: 30_000, eventObservationThreshold: 1)
            )

            // Timer path: first pump fires (no prior tick).
            let timerFire = try await d.pump(now: t0, sessionID: "test-cycle")
            #expect(timerFire != nil, ".hybrid: first pump (timer) must fire")

            // Event path fires independently even when timer has not elapsed.
            // t0 + 1s is before the 30s timer interval — pump would return nil.
            let timerBlocked = try await d.pump(now: t0.addingTimeInterval(1), sessionID: "test-cycle")
            #expect(timerBlocked == nil, ".hybrid: pump returns nil before interval elapses")

            // pumpOnEvent fires independently of the timer.
            let eventFire = try await d.pumpOnEvent(observationCount: 1, now: t0.addingTimeInterval(1), sessionID: "test-cycle")
            #expect(eventFire != nil, ".hybrid: pumpOnEvent must fire independently of timer")

            // Timer path fires again after cadence elapses.
            let timerSecond = try await d.pump(now: t0.addingTimeInterval(30), sessionID: "test-cycle")
            #expect(timerSecond != nil, ".hybrid: pump fires after interval")
        }
    }

    // The event observation threshold round-trips through the policy seam so the
    // host can configure it persistently. No emitting call is made, so no lock is needed.
    @Test("eventObservationThreshold round-trips through policy seam")
    func eventObservationThresholdRoundTrips() async throws {
        let store = InMemoryDreamingPolicyStore()
        let reader = FakeReader()
        let sink = RecordingSink()
        let d = daemon(reader: reader, sink: sink, policyStore: store)

        try await d.registerDreamingPolicy(
            minSuccessRate: 0.5,
            minConfidence: 0.8,
            minAttempts: 5,
            tickIntervalMs: 10_000,
            eventObservationThreshold: 7
        )

        let d2 = daemon(reader: reader, sink: sink, policyStore: store)
        try await d2.loadPersistedPolicy()
        let loaded = await d2.currentPolicy()
        #expect(loaded.eventObservationThreshold == 7, "eventObservationThreshold must round-trip")
    }
}
