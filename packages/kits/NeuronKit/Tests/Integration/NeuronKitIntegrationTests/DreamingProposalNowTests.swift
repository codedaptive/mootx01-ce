// DreamingProposalNowTests.swift
//
// Neuron-determinism S3: dreaming sink calls carry the cycle's `now`.
// The daemon owns the clock, and a sink must not read Date() on its behalf.

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

// MARK: - Seam fakes

/// Records the `now` passed to every propose call. Actor isolation keeps it Sendable.
private actor NowRecordingSink: DreamingProposalSink {
    private(set) var proposalNows: [Date] = []
    private(set) var dreamNows: [Date] = []
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        dreamNows.append(now)
    }

    func propose(_ frame: ProposeFrame, now: Date) async throws { proposalNows.append(now) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan _: Date) async throws -> Int { 0 }
}

/// Reader for both cycle kinds. ALPHA drains window batches (one batch per
/// call, then []). THETA reads traces and does not drain. Mirrors the shape of
/// the fakes in DreamingDaemonTests and DreamingThetaTests, which are private
/// to their files.
private actor NowFakeReader: DreamingSubstrateReader {
    private let traces: [RecallTraceItem]
    private var windowBatches: [[[String]]]

    init(traces: [RecallTraceItem] = [], windowBatches: [[[String]]] = []) {
        self.traces = traces
        self.windowBatches = windowBatches
    }

    func recentRecallTraces(since _: Date, now _: Date) async throws -> [RecallTraceItem] { traces }

    func drainDreamingWindow() async throws -> [[String]] {
        guard !windowBatches.isEmpty else { return [] }
        return windowBatches.removeFirst()
    }

    func existingTunnels() async throws -> [Tunnel] { [] }
}

// MARK: - Builders

/// Fixed cycle clock, deliberately not wall time. A daemon or sink that read
/// Date() in place of the passed `now` would produce a different value.
private let cycleNow = Date(timeIntervalSince1970: 1_800_000_000)

/// A RecallTraceItem with `used` set or clear (bit 0 of the bitmap).
private func trace(_ target: String, used: Bool) -> RecallTraceItem {
    RecallTraceItem(
        target: target,
        recalledAt: cycleNow,
        operationalBitmap: used ? RecallTraceItem.flagUsed : 0
    )
}

// MARK: - Suite

@Suite("Dreaming cycles hand their now to every proposal")
struct DreamingProposalNowTests {

    // ALPHA: triggerDreamingCycle(now:sessionID:) with two strong pairs. Each pair has
    // three co-recall events and both endpoints used, so the cycle clears the
    // default gates for both and sends one batch to the dream sink.
    @Test("triggerDreamingCycle passes its now to the ALPHA dream sink")
    func alphaDreamSinkCarriesCycleNow() async throws {
        try await withSharedIntellectusLock {
            let reader = NowFakeReader(
                traces: [
                    trace("a", used: true), trace("b", used: true),
                    trace("g", used: true), trace("h", used: true),
                ],
                windowBatches: [[
                    ["a", "b"], ["a", "b"], ["a", "b"],
                    ["g", "h"], ["g", "h"], ["g", "h"],
                ]]
            )
            let sink = NowRecordingSink()
            let daemon = NeuronKit.dreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: InMemoryDreamingPolicyStore()
            )

            let report = try await daemon.triggerDreamingCycle(now: cycleNow, sessionID: "test-cycle")

            #expect(await sink.dreamNows == [cycleNow])
            #expect(report.dreamedTunnelPairs.count == 2)
            #expect(report.proposalsEmitted.isEmpty)
            #expect(await sink.proposalNows.isEmpty)
        }
    }

    // THETA: runThetaCycle(now:) with a relaxed policy, so one THETA run clears
    // the gate for pair p-q. Same policy as thetaEmitsProposalWhenGateClears.
    @Test("runThetaCycle passes its now to every THETA proposal")
    func thetaProposalsCarryCycleNow() async throws {
        try await withSharedIntellectusLock {
            let policy = DreamingPolicy(
                minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1, tickIntervalMs: 30_000)
            let reader = NowFakeReader(traces: [trace("p", used: true), trace("q", used: true)])
            let sink = NowRecordingSink()
            let daemon = DreamingDaemon(
                reader: reader,
                sink: sink,
                rewardSource: RecallTraceRewardSource(),
                policyStore: InMemoryDreamingPolicyStore(policy),
                policy: policy
            )

            _ = try await daemon.runThetaCycle(now: cycleNow)

            let nows = await sink.proposalNows
            #expect(!nows.isEmpty, "the relaxed THETA gate must clear for pair p-q")
            #expect(nows.allSatisfy { $0 == cycleNow },
                "every THETA proposal must carry the cycle's now; got \(nows)")
        }
    }
}
