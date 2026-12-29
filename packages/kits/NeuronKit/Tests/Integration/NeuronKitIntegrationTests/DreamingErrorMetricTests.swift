// DreamingErrorMetricTests.swift
//
// K-76, Swift side. When a seam throws, the dreaming daemon reports exactly one
// `_error` metric for that failure, and never the `_degraded` twin. The one
// exception is the THETA vocabAnchor seam, which reports no metric (see below).
// Each test injects one throw through a real entry point (`triggerDreamingCycle`
// for the ALPHA cycle, `runThetaCycle` for THETA) and counts the metric samples
// that reach a capturing Intellectus sink.
//
// Seam to metric, as DreamingDaemon emits them:
//   vocabAnchor()           (ALPHA)  -> neuronkit.dream.auto_reindex_error
//   reindex(now:)           (ALPHA)  -> neuronkit.dream.auto_reindex_error
//   maintainScopedBasis     (ALPHA)  -> neuronkit.dream.scoped_basis_error
//   maintainScopedBasis     (THETA)  -> neuronkit.dream.scoped_basis_error
//   retrain(now:)           (THETA)  -> neuronkit.dream.theta_retrain_error
//   vocabAnchor()           (THETA)  -> no metric; the throw is caught, and
//                                       the retrain still runs (pinned below)
//
// Injection points, all private to this file:
//   EMGrowthProbe  one throw switch each for vocabAnchor, reindex, and
//                  maintainScopedBasis; vocabAnchor returns a settable count.
//   EMRetrainHook  one throw switch for retrain; counts every call.
//
// Every assertion is an exact count. Each seam test checks its `_error` count,
// its `_degraded` twin, and that the full list of `neuronkit.dream.*_error`
// samples equals the one expected name, so a duplicate or a stray error fails.
// The THETA vocabAnchor test checks that the list is empty.

import Testing
import Foundation
import IntellectusLib
import GeniusLocusKit
@testable import NeuronKit

// MARK: - Injection

/// The fault every injected seam throws.
private struct EMInjectedFault: Error {}

/// Growth probe with one throw switch per seam. The vocabulary anchor is
/// settable, so a test can store a baseline on one cycle and grow past it on
/// the next.
private actor EMGrowthProbe: CorpusGrowthProbe {

    private var vocab: Int
    private let throwsOnVocab: Bool
    private let throwsOnReindex: Bool
    private let throwsOnScopedBasis: Bool

    init(
        vocab: Int,
        throwsOnVocab: Bool = false,
        throwsOnReindex: Bool = false,
        throwsOnScopedBasis: Bool = false
    ) {
        self.vocab = vocab
        self.throwsOnVocab = throwsOnVocab
        self.throwsOnReindex = throwsOnReindex
        self.throwsOnScopedBasis = throwsOnScopedBasis
    }

    func setVocab(_ n: Int) { vocab = n }

    func maintainScopedBasis(now: Date) async throws -> Bool {
        if throwsOnScopedBasis { throw EMInjectedFault() }
        return true
    }

    func vocabAnchor() async throws -> Int {
        if throwsOnVocab { throw EMInjectedFault() }
        return vocab
    }

    @discardableResult
    func reindex(now: Date) async throws -> Bool {
        if throwsOnReindex { throw EMInjectedFault() }
        return true
    }
}

/// Retrain hook with one throw switch. It counts every call, including the
/// throwing ones, so a test can check that the seam is reached.
private actor EMRetrainHook: ThetaBasisRetrainHook {

    private let throwsOnRetrain: Bool
    private(set) var retrainCalls: Int = 0

    init(throwsOnRetrain: Bool = false) {
        self.throwsOnRetrain = throwsOnRetrain
    }

    @discardableResult
    func retrain(now: Date) async throws -> Bool {
        retrainCalls += 1
        if throwsOnRetrain { throw EMInjectedFault() }
        return true
    }
}

/// Reader with no recall traces and no drawers. ALPHA sees an empty window,
/// and THETA takes its no-data path.
private actor EMNullReader: DreamingSubstrateReader {
    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] { [] }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { [] }
}

private actor EMNullSink: DreamingProposalSink {
    func propose(_ frame: ProposeFrame, now: Date) async throws {}
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {}
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int { 0 }
}

// MARK: - Capture

/// Records the name of every metric sample it receives. `receive` is
/// synchronous, so the storage sits behind a lock rather than an actor.
private final class EMMetricCaptureSink: StatsSink, @unchecked Sendable {

    private let lock = NSLock()
    private var metricNames: [String] = []

    func receive(_ sample: StatSample) {
        guard case let .metric(name, _, _, _) = sample else { return }
        lock.lock(); defer { lock.unlock() }
        metricNames.append(name)
    }

    /// Number of samples whose metric name equals `name`.
    func count(of name: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return metricNames.filter { $0 == name }.count
    }

    /// Every `neuronkit.dream.*` sample name that ends in `suffix`, sorted, one
    /// entry per sample, so a duplicate sample shows up as a duplicate entry.
    func dreamNames(endingWith suffix: String) -> [String] {
        lock.lock(); defer { lock.unlock() }
        return metricNames
            .filter { $0.hasPrefix("neuronkit.dream.") && $0.hasSuffix(suffix) }
            .sorted()
    }
}

/// Installs a fresh capturing sink and turns monitoring on. Call it inside
/// `withIntellectusLock`, and pair it with `restoreEMIntellectus()` in a defer.
private func installEMCapture() -> EMMetricCaptureSink {
    let sink = EMMetricCaptureSink()
    Intellectus.install(sink: sink)
    Intellectus.setEnabled(true)
    return sink
}

/// Returns the process-wide Intellectus state to disabled, with the no-op sink.
private func restoreEMIntellectus() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

private let emT0 = Date(timeIntervalSince1970: 1_800_000_000)

// MARK: - Tests

@Suite("Dreaming _error metrics: one error per injected failure (K-76)")
struct DreamingErrorMetricTests {

    // ALPHA vocabAnchor throw. The growth gate's catch reports
    // auto_reindex_error once. The throw comes before the trigger check, so
    // auto_reindex never fires.
    @Test("ALPHA vocabAnchor throw reports auto_reindex_error once, never degraded")
    func alphaVocabAnchorThrowReportsAutoReindexErrorOnce() async throws {
        let probe = EMGrowthProbe(vocab: 10, throwsOnVocab: true)
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), growthProbe: probe
        )

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.triggerDreamingCycle(now: emT0, sessionID: "em-cycle")

            #expect(capture.count(of: "neuronkit.dream.auto_reindex_error") == 1,
                    "a thrown vocabAnchor must report auto_reindex_error exactly once")
            #expect(capture.count(of: "neuronkit.dream.auto_reindex_degraded") == 0,
                    "a thrown vocabAnchor must not report auto_reindex_degraded")
            #expect(capture.count(of: "neuronkit.dream.auto_reindex") == 0,
                    "the gate has no vocabulary reading, so it must not fire auto_reindex")
            #expect(capture.dreamNames(endingWith: "_error")
                    == ["neuronkit.dream.auto_reindex_error"])
        }
    }

    // ALPHA reindex throw. Cycle 1 stores the baseline (10). Cycle 2 grows by
    // the floor (25), so the gate fires auto_reindex, and the thrown reindex
    // reports auto_reindex_error once.
    @Test("ALPHA reindex throw reports auto_reindex_error once, never degraded")
    func alphaReindexThrowReportsAutoReindexErrorOnce() async throws {
        let probe = EMGrowthProbe(vocab: 10, throwsOnReindex: true)
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), growthProbe: probe,
            reindexVocabGrowthFloor: 25
        )
        try await withSharedIntellectusLock {
            _ = try await daemon.triggerDreamingCycle(now: emT0, sessionID: "em-cycle")
        }
        await probe.setVocab(35)

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.triggerDreamingCycle(
                now: emT0.addingTimeInterval(60), sessionID: "em-cycle")

            #expect(capture.count(of: "neuronkit.dream.auto_reindex") == 1,
                    "the gate must fire, or the reindex step is never reached")
            #expect(capture.count(of: "neuronkit.dream.auto_reindex_error") == 1,
                    "a thrown reindex must report auto_reindex_error exactly once")
            #expect(capture.count(of: "neuronkit.dream.auto_reindex_degraded") == 0,
                    "a thrown reindex must not report auto_reindex_degraded")
            #expect(capture.dreamNames(endingWith: "_error")
                    == ["neuronkit.dream.auto_reindex_error"])
        }
    }

    // ALPHA maintainScopedBasis throw. The scoped step reports
    // scoped_basis_error once. The vocabulary step still runs. On this first
    // cycle it only stores the baseline, so it reports nothing.
    @Test("ALPHA maintainScopedBasis throw reports scoped_basis_error once, never degraded")
    func alphaScopedBasisThrowReportsScopedBasisErrorOnce() async throws {
        let probe = EMGrowthProbe(vocab: 10, throwsOnScopedBasis: true)
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), growthProbe: probe
        )

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.triggerDreamingCycle(now: emT0, sessionID: "em-cycle")

            #expect(capture.count(of: "neuronkit.dream.scoped_basis_error") == 1,
                    "a thrown maintainScopedBasis must report scoped_basis_error exactly once")
            #expect(capture.count(of: "neuronkit.dream.scoped_basis_degraded") == 0,
                    "a thrown maintainScopedBasis must not report scoped_basis_degraded")
            #expect(capture.dreamNames(endingWith: "_error")
                    == ["neuronkit.dream.scoped_basis_error"])
        }
    }

    // THETA maintainScopedBasis throw, inside fireTheta. The scoped step
    // reports scoped_basis_error once. The THETA retrain that follows still
    // runs and reports theta_retrain.
    @Test("THETA maintainScopedBasis throw reports scoped_basis_error once, retrain still runs")
    func thetaScopedBasisThrowReportsScopedBasisErrorOnce() async throws {
        let probe = EMGrowthProbe(vocab: 10, throwsOnScopedBasis: true)
        let hook = EMRetrainHook()
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), growthProbe: probe,
            thetaRetrainHook: hook
        )

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.runThetaCycle(now: emT0)

            #expect(capture.count(of: "neuronkit.dream.scoped_basis_error") == 1,
                    "a thrown THETA maintainScopedBasis must report scoped_basis_error exactly once")
            #expect(capture.count(of: "neuronkit.dream.scoped_basis_degraded") == 0,
                    "a thrown THETA maintainScopedBasis must not report scoped_basis_degraded")
            let retrains = await hook.retrainCalls
            #expect(retrains == 1, "the THETA retrain must still run after a scoped-basis throw")
            #expect(capture.count(of: "neuronkit.dream.theta_retrain") == 1)
            #expect(capture.dreamNames(endingWith: "_error")
                    == ["neuronkit.dream.scoped_basis_error"])
        }
    }

    // THETA retrain throw. No growth probe, so the drift gate is skipped and
    // the retrain runs. The retrain step reports theta_retrain_error once, and
    // neither the success metric nor the degraded metric.
    @Test("THETA retrain throw reports theta_retrain_error once, never degraded")
    func thetaRetrainThrowReportsThetaRetrainErrorOnce() async throws {
        let hook = EMRetrainHook(throwsOnRetrain: true)
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), thetaRetrainHook: hook
        )

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.runThetaCycle(now: emT0)

            let retrains = await hook.retrainCalls
            #expect(retrains == 1, "the throwing retrain must be reached")
            #expect(capture.count(of: "neuronkit.dream.theta_retrain_error") == 1,
                    "a thrown retrain must report theta_retrain_error exactly once")
            #expect(capture.count(of: "neuronkit.dream.theta_retrain_degraded") == 0,
                    "a thrown retrain must not report theta_retrain_degraded")
            #expect(capture.count(of: "neuronkit.dream.theta_retrain") == 0,
                    "a thrown retrain must not report the success metric")
            #expect(capture.dreamNames(endingWith: "_error")
                    == ["neuronkit.dream.theta_retrain_error"])
        }
    }

    // THETA vocabAnchor throw. Swift's THETA drift gate catches the throw
    // without a metric, and the retrain runs anyway. No `_error` is reported.
    // This test pins that silence, so a port that reports auto_reindex_error
    // on this path differs from Swift.
    @Test("THETA vocabAnchor throw is silent: no _error metric, retrain fires unconditionally")
    func thetaVocabAnchorThrowIsSilentAndRetrains() async throws {
        let probe = EMGrowthProbe(vocab: 10, throwsOnVocab: true)
        let hook = EMRetrainHook()
        let daemon = DreamingDaemon(
            reader: EMNullReader(), sink: EMNullSink(),
            policyStore: InMemoryDreamingPolicyStore(), growthProbe: probe,
            thetaRetrainHook: hook
        )

        try await withIntellectusLock {
            let capture = installEMCapture()
            defer { restoreEMIntellectus() }

            _ = try await daemon.runThetaCycle(now: emT0)

            let retrains = await hook.retrainCalls
            #expect(retrains == 1, "the THETA retrain must fire when vocabAnchor throws")
            #expect(capture.count(of: "neuronkit.dream.auto_reindex_error") == 0,
                    "the THETA vocabAnchor catch reports no metric in Swift")
            #expect(capture.count(of: "neuronkit.dream.theta_retrain") == 1)
            #expect(capture.dreamNames(endingWith: "_error") == [])
        }
    }
}
