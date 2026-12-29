// DreamingDaemonTests.swift
//
// Dreaming daemon conformance (NEURONKIT_SPEC § 12) over a file-private
// history store: ALPHA ignores proposal history for dreamed pairs. The cases
// over InMemoryDreamingPolicyStore are in
// Tests/Integration/NeuronKitIntegrationTests/DreamingDaemonTests.swift.
//
// All substrate interaction is through NeuronKit-owned seams; these
// tests inject in-memory fakes. They import GeniusLocusKit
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

private actor DreamingRecordingSink: DreamingProposalSink {
    struct DreamCall: Sendable {
        let pairs: [DreamTunnelPair]
        let changedBy: String
        let now: Date
    }
    private(set) var dreamCalls: [DreamCall] = []
    private(set) var proposals: [ProposeFrame] = []
    /// `(entry.filedAt, now)` from each `recordCycleDiary` call, in call order.
    private(set) var diaryInstants: [(filedAt: Date, now: Date)] = []
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        dreamCalls.append(DreamCall(pairs: pairs, changedBy: changedBy, now: now))
    }

    func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        diaryInstants.append((entry.filedAt, now))
    }
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }

    func proposalCount() -> Int { proposals.count }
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
}

private actor HistoryStore: DreamingPolicyStore {
    private var state: DreamingDaemonState?
    func loadPolicy() async throws -> DreamingPolicy? { nil }
    func savePolicy(_ policy: DreamingPolicy) async throws {}
    func loadDaemonState() async throws -> DreamingDaemonState? { state }
    func saveDaemonState(_ state: DreamingDaemonState) async throws { self.state = state }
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
    sink: DreamingRecordingSink,
    policyStore: DreamingPolicyStore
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

@Suite("Dreaming daemon conformance")
struct DreamingDaemonTests {
    @Test func alphaIgnoresProposalHistoryForDreamedPairs() async throws {
        try await withSharedIntellectusLock {
            let store = HistoryStore()
            let state = try JSONDecoder().decode(DreamingDaemonState.self, from: Data("""
                {"proposedKeys":["a|b"],"lastReindexVocab":-1,"consolidated":{},"cycleCount":0}
                """.utf8))
            try await store.saveDaemonState(state)
            let reader = FakeReader(traces: [trace("a", used: true), trace("b", used: true)],
                windowBatches: [[["a", "b"], ["a", "b"], ["a", "b"]]])
            let sink = DreamingRecordingSink()
            let d = daemon(reader: reader, sink: sink, policyStore: store)
            try await d.loadPersistedPolicy()
            let report = try await d.triggerDreamingCycle(now: t0, sessionID: "history")
            #expect(report.dreamedTunnelPairs == [DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")])
            #expect(await sink.dreamCalls.count == 1)
            #expect(await sink.proposalCount() == 0)
            // The cycle's diary entry is filed at, and handed with, the cycle's now.
            let diary = await sink.diaryInstants
            #expect(diary.map(\.filedAt) == [Date(timeIntervalSince1970: 1_800_000_000)])
            #expect(diary.map(\.now) == [Date(timeIntervalSince1970: 1_800_000_000)])
        }
    }
}
