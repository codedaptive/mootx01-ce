// SolverBanditTests.swift
//
// SolverBandit's DreamingDaemon wiring, run over the real
// InMemoryDreamingPolicyStore.
//
// § 8  DreamingDaemon wiring — bandit posteriors change after pump cycles

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

// MARK: - § 8 DreamingDaemon wiring

@Suite("§8 SolverBandit — DreamingDaemon wiring")
struct SolverBanditDaemonWiringTests {

    // In-memory seam fakes (mirrors DreamingDaemonTests.swift).
    private actor RecordingSink: DreamingProposalSink {
        var proposals: [ProposeFrame] = []
        var diaryEntries: [DiaryEntry] = []
        func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
        func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws { diaryEntries.append(entry) }
        func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }
    }

    private actor FakeReader: DreamingSubstrateReader {
        func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }
        func drainDreamingWindow() async throws -> [[String]] { [] }
        func existingTunnels() async throws -> [Tunnel] { [] }
    }

    @Test("bandit posteriors diverge from uniform after 10 pump cycles")
    func banditPosteriorsChangeAfterCycles() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink   = RecordingSink()
            let store  = InMemoryDreamingPolicyStore()
            // tickIntervalMs: 0 so every pump call fires.
            let daemon = DreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: store,
                policy: DreamingPolicy(tickIntervalMs: 0)
            )

            let t0 = Date(timeIntervalSince1970: 1_800_000_000)
            for i in 0..<10 {
                _ = try await daemon.pump(now: t0.addingTimeInterval(Double(i)), sessionID: "test-cycle")
            }

            // After 10 cycles each arm has been observed at least once.
            // At least one arm's posterior must differ from the (1, 1) prior.
            let bandit = await daemon.currentBandit()
            let anyAlphaChanged = bandit.arms.contains { $0.alpha != 1.0 }
            let anyBetaChanged  = bandit.arms.contains { $0.beta  != 1.0 }
            #expect(anyAlphaChanged || anyBetaChanged,
                    "bandit posteriors must change after pump cycles")
        }
    }

    @Test("bandit is saved to store after each cycle")
    func banditIsSavedToStoreAfterCycle() async throws {
        try await withSharedIntellectusLock {
            let reader = FakeReader()
            let sink   = RecordingSink()
            let store  = InMemoryDreamingPolicyStore()
            let daemon = DreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: store,
                policy: DreamingPolicy(tickIntervalMs: 0)
            )

            let t0 = Date(timeIntervalSince1970: 1_800_000_000)
            let preCycle = try await store.loadBandit()
            #expect(preCycle == nil)

            // Run one cycle — daemon calls policyStore.saveBandit after cycle.
            _ = try await daemon.triggerDreamingCycle(now: t0, sessionID: "test-cycle")

            let saved           = try await store.loadBandit()
            let banditAfterCycle = await daemon.currentBandit()
            #expect(saved != nil)
            #expect(saved == banditAfterCycle)
        }
    }
}
