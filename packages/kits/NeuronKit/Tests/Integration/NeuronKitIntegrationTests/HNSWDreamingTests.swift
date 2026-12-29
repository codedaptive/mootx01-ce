// HNSWDreamingTests.swift
//
// Conformance tests for DreamingDaemon's HNSW graph maintenance duties.
//
// BETA calls the HNSW maintenance seam. ALPHA's reindex and THETA's retrain
// publish through publishShadowRegistry; CorpusKit then rebuilds the HNSW index
// for each trainable model in its post-publish loop.
//
//   HM-1: ALPHA — vocabulary drift triggers probe.reindex after a baseline pump.
//   HM-2: THETA consolidation makes no seam call and reports no rebuild metric.
//   HM-3: THETA no-data path makes no seam call and reports no rebuild metric.
//   HM-4: BETA — compactFloatIndexTombstones fires once.
//   HM-5: nil maintenance, THETA — cycle completes without crash; no calls.
//   HM-6: nil maintenance, BETA — cycle completes without crash; no calls.
//   HM-8: BETA maintenance throws → non-fatal; cycle returns nil normally.
//   HM-9: OMEGA does not call the HNSW maintenance seam.
//
// Substrate interaction uses in-memory seam fakes. HM-2 and HM-3 hold the
// exclusive Intellectus lock because they inspect captured metrics. Emitting
// ALPHA and BETA tests hold the shared lock; non-emitting tests remain lock-free.

import Testing
import Foundation
import IntellectusLib
import GeniusLocusKit
@testable import NeuronKit

// MARK: - Fake HNSWGraphMaintenance

/// Recording fake. Tracks calls to the two maintenance methods.
/// `HNSWGraphMaintenance` has no clear method.
private actor FakeHNSWMaintenance: HNSWGraphMaintenance {

    /// Timestamps passed to `compactFloatIndexTombstones(now:)`, in call order.
    private(set) var compactCalls: [Date] = []

    /// Timestamps passed to `reclaimSupersededGenerations(now:)`, in call order.
    private(set) var reclaimCalls: [Date] = []

    /// When true, every method throws a sentinel error (non-fatal test path).
    var shouldThrow: Bool

    init(shouldThrow: Bool = false) {
        self.shouldThrow = shouldThrow
    }

    func compactFloatIndexTombstones(now: Date) async throws {
        if shouldThrow { throw FakeMaintenanceError() }
        compactCalls.append(now)
    }

    func reclaimSupersededGenerations(now: Date) async throws {
        if shouldThrow { throw FakeMaintenanceError() }
        reclaimCalls.append(now)
    }

    var compactCount: Int { compactCalls.count }
    var reclaimCount: Int { reclaimCalls.count }
}

private struct FakeMaintenanceError: Error {}

/// Intellectus delivers samples synchronously, so captured names use a lock.
private final class HNSWMetricCaptureSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var names: [String] = []

    func receive(_ sample: StatSample) {
        guard case let .metric(name, _, _, _) = sample else { return }
        lock.lock(); defer { lock.unlock() }
        names.append(name)
    }

    func count(of name: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return names.filter { $0 == name }.count
    }
}

// MARK: - Fake CorpusGrowthProbe

/// Returns configurable vocab anchors on successive calls, enabling deterministic
/// trigger of the auto-reindex gate inside `runCycle` / `pump`.
///
/// Behaviour:
///   • First `vocabAnchor()` call → `firstVocab`  (sets daemon baseline, no reindex).
///   • All subsequent calls       → `laterVocab`  (triggers reindex when delta ≥ trigger).
private actor FakeGrowthProbe: CorpusGrowthProbe {

    private var callCount: Int = 0
    private let firstVocab: Int
    private let laterVocab: Int

    init(first: Int = 100, later: Int = 200) {
        self.firstVocab = first
        self.laterVocab = later
    }

    func vocabAnchor() async throws -> Int {
        callCount += 1
        return callCount == 1 ? firstVocab : laterVocab
    }

    /// Recording reindex: the daemon calls this when the growth gate fires.
    /// The probe does no real work; it records the call so tests can assert
    /// the shadow swap triggered exactly once.
    private(set) var reindexCalls: [Date] = []
    var reindexCount: Int { reindexCalls.count }

    @discardableResult
    func reindex(now: Date) async throws -> Bool {
        reindexCalls.append(now)
        return true
    }
}

// MARK: - Minimal seam fakes (shared across all tests)

/// Minimal reader: empty traces, empty drain, no existing tunnels.
private actor HNSWFakeReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem]
    init(traces: [RecallTraceItem] = []) { self.traces = traces }
    func recentRecallTraces(since _: Date, now _: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { [] }
    func dreamedActiveTunnels() async throws -> [Tunnel] { [] }
}

/// Recording sink that captures proposals and diary writes.
private actor HNSWFakeSink: DreamingProposalSink {
    private(set) var proposals: [ProposeFrame] = []
    func propose(_ frame: ProposeFrame, now: Date) async throws { proposals.append(frame) }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan _: Date) async throws -> Int { 0 }
}

// MARK: - DreamingDaemon builders

/// Daemon wired with hnswMaintenance and an optional growthProbe.
///
/// Passes `policy: DreamingPolicy(tickIntervalMs: 1)` directly to the init so
/// consecutive pump() calls fire without needing 30-second timestamp gaps.
/// `policyStore` holds an identical policy for consistency; `pump` reads from
/// the actor's inline `policy` property, not from the store.
private func makeAlphaDaemon(
    hnsw: (any HNSWGraphMaintenance)?,
    probe: (any CorpusGrowthProbe)?
) -> DreamingDaemon {
    let fastPolicy = DreamingPolicy(tickIntervalMs: 1)
    let store = InMemoryDreamingPolicyStore(fastPolicy)
    let reader = HNSWFakeReader()
    let sink = HNSWFakeSink()
    return DreamingDaemon(
        reader: reader,
        sink: sink,
        rewardSource: RecallTraceRewardSource(),
        policyStore: store,
        policy: fastPolicy,
        growthProbe: probe,
        hnswMaintenance: hnsw
    )
}

/// Daemon wired with hnswMaintenance for THETA tests.
/// Uses two used traces so the consolidation path is taken.
private func makeThetaDaemon(
    hnsw: (any HNSWGraphMaintenance)?,
    traces: [RecallTraceItem] = []
) -> DreamingDaemon {
    let store = InMemoryDreamingPolicyStore(.default)
    let reader = HNSWFakeReader(traces: traces)
    let sink = HNSWFakeSink()
    return DreamingDaemon(
        reader: reader,
        sink: sink,
        rewardSource: RecallTraceRewardSource(),
        policyStore: store,
        hnswMaintenance: hnsw
    )
}

/// Two used recall traces: enough for the THETA consolidation path.
private func twoUsedTraces() -> [RecallTraceItem] {
    [
        RecallTraceItem(target: "drawer-1", recalledAt: Date(),
                        operationalBitmap: RecallTraceItem.flagUsed),
        RecallTraceItem(target: "drawer-2", recalledAt: Date(),
                        operationalBitmap: RecallTraceItem.flagUsed),
    ]
}

// MARK: - Tests

@Suite("HNSWGraphMaintenance — dreaming cadence integration")
struct HNSWDreamingTests {

    // ── HM-1: ALPHA shadow swap fires ─────────────────────────────────────

    /// Two pump() calls are needed:
    ///   • First: lastReindexVocab is –1 (sentinel) → baseline set to firstVocab=100.
    ///     No reindex, no HNSW action.
    ///   • Second (2 s later): delta = laterVocab – firstVocab = 100.
    ///     Default trigger = max(25, floor(100 × 0.10)) = 25.
    ///     100 ≥ 25 → probe.reindex fires (shadow swap).
    ///
    /// The maintenance seam has no clear method. ALPHA's probe.reindex publishes
    /// through publishShadowRegistry, after which CorpusKit rebuilds the HNSW
    /// index for each trainable model.
    @Test("HM-1: ALPHA shadow swap fires (no-clear guarantee is compile-time)")
    func hm1_alphaShadowSwapFires() async throws {
        try await withSharedIntellectusLock {
            let hnsw = FakeHNSWMaintenance()
            let probe = FakeGrowthProbe(first: 100, later: 200)
            let daemon = makeAlphaDaemon(hnsw: hnsw, probe: probe)

            let t0 = Date(timeIntervalSinceReferenceDate: 1_000_000)

            // First pump: sets vocab baseline (100). No reindex gate fires.
            _ = try await daemon.pump(now: t0, sessionID: "test-cycle")
            let reindexAfterFirst = await probe.reindexCount
            #expect(reindexAfterFirst == 0, "no reindex on the first pump (baseline-only cycle)")

            // Second pump: 2 seconds later. delta=100 ≥ trigger=25 → shadow swap fires
            // via probe.reindex.
            _ = try await daemon.pump(now: t0.addingTimeInterval(2.0), sessionID: "test-cycle")
            let reindexAfterSecond = await probe.reindexCount
            #expect(reindexAfterSecond == 1,
                "probe.reindex (shadow swap) must fire exactly once after vocab drift crosses trigger")
            // The no-clear guarantee is compile-time: the seam has no clear method.
        }
    }

    // ── HM-2: THETA consolidation path makes no HNSW seam call ──────────────

    @Test("HM-2: THETA consolidation path makes no HNSW seam call and reports no hnsw_rebuild metric")
    func hm2_thetaConsolidationPathMakesNoSeamCall() async throws {
        try await withIntellectusLock {
            let capture = HNSWMetricCaptureSink()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let hnsw = FakeHNSWMaintenance()
            let daemon = makeThetaDaemon(hnsw: hnsw, traces: twoUsedTraces())
            let now = Date(timeIntervalSinceReferenceDate: 2_000_000)

            let result = try await daemon.runThetaCycle(now: now)
            #expect(result != nil)
            #expect(await hnsw.compactCount == 0)
            #expect(await hnsw.reclaimCount == 0)
            #expect(capture.count(of: "neuronkit.dream.hnsw_rebuild") == 0)
            #expect(capture.count(of: "neuronkit.dream.hnsw_rebuild_error") == 0)
        }
    }

    // ── HM-3: THETA no-data path makes no HNSW seam call ─────────────────────

    @Test("HM-3: THETA no-data path makes no HNSW seam call and reports no hnsw_rebuild metric")
    func hm3_thetaNoDataPathMakesNoSeamCall() async throws {
        try await withIntellectusLock {
            let capture = HNSWMetricCaptureSink()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let hnsw = FakeHNSWMaintenance()
            // Empty traces → usedSet.count < 2 → early return.
            let daemon = makeThetaDaemon(hnsw: hnsw, traces: [])
            let now = Date(timeIntervalSinceReferenceDate: 3_000_000)

            let result = try await daemon.runThetaCycle(now: now)
            #expect(result == nil)
            #expect(await hnsw.compactCount == 0)
            #expect(await hnsw.reclaimCount == 0)
            #expect(capture.count(of: "neuronkit.dream.hnsw_rebuild") == 0)
            #expect(capture.count(of: "neuronkit.dream.hnsw_rebuild_error") == 0)
        }
    }

    // ── HM-4: BETA compact fires ────────────────────────────────────────────

    @Test("HM-4: compactFloatIndexTombstones fires once per BETA cycle")
    func hm4_betaCompactFires() async throws {
        try await withSharedIntellectusLock {
            let hnsw = FakeHNSWMaintenance()
            let daemon = makeThetaDaemon(hnsw: hnsw)
            let now = Date(timeIntervalSinceReferenceDate: 4_000_000)

            _ = try await daemon.runBetaCycle(now: now)

            let count = await hnsw.compactCount
            #expect(count == 1, "compactFloatIndexTombstones must fire exactly once per BETA cycle")
        }
    }

    // ── HM-5: nil maintenance, THETA — no crash ─────────────────────────────

    @Test("HM-5: nil hnswMaintenance — THETA cycle completes without crash")
    func hm5_nilMaintenanceThetaNoOp() async throws {
        // daemon with no hnswMaintenance (default nil)
        let daemon = makeThetaDaemon(hnsw: nil, traces: twoUsedTraces())
        let now = Date(timeIntervalSinceReferenceDate: 5_000_000)

        // Must complete without throwing.
        _ = try await daemon.runThetaCycle(now: now)
        // No assertion on method call counts — maintenance object is nil.
    }

    // ── HM-6: nil maintenance, BETA — no crash ──────────────────────────────

    @Test("HM-6: nil hnswMaintenance — BETA cycle completes without crash")
    func hm6_nilMaintenanceBetaNoOp() async throws {
        let daemon = makeThetaDaemon(hnsw: nil)
        let now = Date(timeIntervalSinceReferenceDate: 6_000_000)

        _ = try await daemon.runBetaCycle(now: now)
        // Must complete without throwing. No assertions on a nil maintenance.
    }

    // ── HM-8: BETA maintenance throws → non-fatal ───────────────────────────

    @Test("HM-8: BETA maintenance error is non-fatal — nil returned normally")
    func hm8_betaMaintenanceFailureNonFatal() async throws {
        try await withSharedIntellectusLock {
            let hnsw = FakeHNSWMaintenance(shouldThrow: true)
            let daemon = makeThetaDaemon(hnsw: hnsw)
            let now = Date(timeIntervalSinceReferenceDate: 8_000_000)

            // Must not throw.
            let result = try await daemon.runBetaCycle(now: now)
            // BETA always returns nil (it produces no proposals).
            #expect(result == nil)

            let count = await hnsw.compactCount
            #expect(count == 0, "throwing maintenance records no successful compact calls")
        }
    }

    // ── HM-9: OMEGA has no HNSW duty ─────────────────────────────────────────

    /// OMEGA retires dreamed tunnels. No HNSW graph maintenance fires.
    /// Verify that neither seam method is invoked.
    @Test("HM-9: OMEGA cycle does not invoke any HNSWGraphMaintenance method")
    func hm9_omegaHasNoHNSWDuty() async throws {
        let hnsw = FakeHNSWMaintenance()
        let daemon = makeThetaDaemon(hnsw: hnsw)
        let now = Date(timeIntervalSinceReferenceDate: 9_000_000)

        _ = try await daemon.runOmegaCycle(now: now)

        let compacts = await hnsw.compactCount
        let reclaims = await hnsw.reclaimCount
        #expect(compacts == 0, "OMEGA must not call compactFloatIndexTombstones")
        #expect(reclaims == 0, "OMEGA must not call reclaimSupersededGenerations")
    }

    // ── n1: Below-threshold vocab growth — no swap fires ──────────────────

    /// Below-threshold growth on the HEALTHY probe path: probe.vocabAnchor
    /// returns first=100 (baseline), then 101 (delta=1 < trigger=25). The
    /// drift gate does NOT fire reindex; no shadow swap occurs.
    @Test("n1: below-threshold vocab growth does not trigger shadow swap")
    func n1_belowThresholdNoSwap() async throws {
        try await withSharedIntellectusLock {
            // delta = 101 - 100 = 1, trigger = max(25, floor(100 * 0.10)) = 25 → gate skips
            let hnsw = FakeHNSWMaintenance()
            let probe = FakeGrowthProbe(first: 100, later: 101)
            let daemon = makeAlphaDaemon(hnsw: hnsw, probe: probe)
            let t0 = Date(timeIntervalSinceReferenceDate: 10_000_000)

            // First pump: sets baseline to 100.
            _ = try await daemon.pump(now: t0, sessionID: "test-cycle")
            // Second pump: liveVocab=101, delta=1 < trigger=25 — gate skips.
            _ = try await daemon.pump(now: t0.addingTimeInterval(2.0), sessionID: "test-cycle")

            let reindexCount = await probe.reindexCount
            #expect(reindexCount == 0, "probe.reindex must NOT fire when delta is below the trigger")
            // The no-clear guarantee is compile-time.
        }
    }

    // ── n2: Crossing threshold fires exactly once; second cycle with no growth skips ──

    /// Crossing the drift threshold triggers probe.reindex exactly once.
    /// A subsequent cycle where liveVocab has not grown does NOT fire again
    /// (baseline was advanced to liveVocab after the first swap).
    @Test("n2: crossing threshold triggers swap exactly once; baseline advance prevents second fire")
    func n2_thresholdCrossOnceBaselineAdvances() async throws {
        try await withSharedIntellectusLock {
            // delta = 200 - 100 = 100 ≥ trigger = 25 → fires on second pump.
            // Third pump: liveVocab still 200, delta = 200 - 200 = 0 < trigger → skips.
            let hnsw = FakeHNSWMaintenance()
            let probe = FakeGrowthProbe(first: 100, later: 200)
            let daemon = makeAlphaDaemon(hnsw: hnsw, probe: probe)
            let t0 = Date(timeIntervalSinceReferenceDate: 11_000_000)

            // First pump: sets baseline = 100.
            _ = try await daemon.pump(now: t0, sessionID: "test-cycle")
            let afterFirst = await probe.reindexCount
            #expect(afterFirst == 0, "no swap on baseline-setting pump")

            // Second pump: delta=100 ≥ 25 → swap fires.
            _ = try await daemon.pump(now: t0.addingTimeInterval(2.0), sessionID: "test-cycle")
            let afterSecond = await probe.reindexCount
            #expect(afterSecond == 1, "probe.reindex must fire exactly once after threshold crossed")

            // Third pump: liveVocab still 200. Baseline was advanced to 200 after
            // the swap, so delta = 200 - 200 = 0 < 25 → gate skips.
            _ = try await daemon.pump(now: t0.addingTimeInterval(4.0), sessionID: "test-cycle")
            let afterThird = await probe.reindexCount
            #expect(afterThird == 1,
                "probe.reindex must NOT fire again when liveVocab has not grown since last swap")
        }
    }

    // ── n4: BETA cycle calls reclaimSupersededGenerations exactly once ────

    /// The BETA cycle fires both `compactFloatIndexTombstones` and
    /// `reclaimSupersededGenerations` on the maintenance seam exactly once
    /// per due cycle. The fake records both calls for witness.
    @Test("n4: BETA cycle calls reclaimSupersededGenerations once alongside tombstone compaction")
    func n4_betaReclaimsAlongWithCompact() async throws {
        try await withSharedIntellectusLock {
            let hnsw = FakeHNSWMaintenance()
            let daemon = makeThetaDaemon(hnsw: hnsw)
            let now = Date(timeIntervalSinceReferenceDate: 14_000_000)

            _ = try await daemon.runBetaCycle(now: now)

            let compactCount = await hnsw.compactCount
            let reclaimCount = await hnsw.reclaimCount
            #expect(compactCount == 1, "compactFloatIndexTombstones must fire exactly once per BETA")
            #expect(reclaimCount == 1, "reclaimSupersededGenerations must fire exactly once per BETA")
        }
    }

    // ── n6: ALPHA drift-gate regression guard ─────────────────────────────

    /// After the drift gate fires and the shadow swap completes (probe.reindex),
    /// probe.reindex must have fired exactly once. The no-clear guarantee is
    /// compile-time: the seam has no clear method, so nothing can call one.
    @Test("n6: ALPHA drift-gate fires shadow swap; no-clear guarantee is compile-time")
    func n6_alphaSwapDoesNotCallClear() async throws {
        try await withSharedIntellectusLock {
            let hnsw = FakeHNSWMaintenance()
            let probe = FakeGrowthProbe(first: 100, later: 200)
            let daemon = makeAlphaDaemon(hnsw: hnsw, probe: probe)
            // Use the same reference epoch as n2 (11_000_000) where the bandit is
            // known to select .timer for both pump calls. A different epoch can cause
            // the bandit to select .event after pump #1, blocking pump #2. This is a
            // bandit-seeding property of the timestamp, not the test's concern.
            let t0 = Date(timeIntervalSinceReferenceDate: 11_000_000)

            // First pump: baseline set.
            _ = try await daemon.pump(now: t0, sessionID: "test-cycle")
            // Second pump: drift gate crosses threshold → probe.reindex (shadow swap) fires.
            _ = try await daemon.pump(now: t0.addingTimeInterval(2.0), sessionID: "test-cycle")

            let reindexCount = await probe.reindexCount
            #expect(reindexCount == 1, "shadow swap must fire exactly once when threshold crossed (n6 gate)")
        }
    }
}
