// StandingSignalsTests+Training.swift
// StandingSignalsTests: the training signal and its scaffolding (suite declared in StandingSignalsTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import GeniusLocusKit

extension StandingSignalsTests {
    // MARK: - Training signal

    /// Assert that the training signal is in the preference-gated name set
    /// (it registers behind `.adaptiveRecall`) and that a tick invokes
    /// TrainingDaemon.runOnce. The daemon is configured
    /// with a zero threshold so the gate is always open; the test verifies the
    /// pipeline ran (liveRowCount > 0 after a capture log) even though the
    /// signal was fired through the scheduler rather than called directly.
    @Test
    func trainingSignalFiresTrainingDaemonRunOnce() async throws {
        let (kit, handle) = try await openOneEstate()

        // Assert the signal name is in the canonical preference-gated set so
        // the test would fail if the signal were ever removed from the registry.
        #expect(GeniusLocusKit.preferenceGatedStandingSignalNames.contains(TrainingSignal.signalName),
            "TrainingSignal must be in the preference-gated standing signal names")

        // Set up mutable boxes — the spec closure must be @Sendable so it
        // captures reference-typed boxes, not inout bindings.
        let logBox = TrainingSignalAuditLogBox(
            log: makeCaptureDaemonLog(count: 12))
        let tierBox = TrainingSignalMatrixTierBox()
        let calibrationBox = TrainingSignalCalibrationBox()
        let daemon = TrainingDaemon(
            gate: TrainingThresholdGate(transitionThreshold: 0))

        // Build a live spec that invokes runOnce on each tick. The detail
        // string encodes the tick outcome for diagnostic observability.
        let spec = TrainingSignal.spec { now in
            let tick = await daemon.runOnce(
                log: logBox.read(),
                tier: &tierBox.value,
                calibration: &calibrationBox.value)
            return "active=\(tick.decision.isActive) " +
                   "transitions=\(tick.decision.transitionCount) " +
                   "considered=\(tick.passResult.transitionsConsidered)"
        }

        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(
            in: handle,
            now: firstFireTime(after: TrainingSignal.defaultCadenceSeconds))

        // The signal should have fired exactly once and emitted one diagnostic.
        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(
            reports.first(where: { $0.signalID == id }),
            "training-daemon signal must appear in the signal status report")
        #expect(report.name == TrainingSignal.signalName)
        #expect(report.emissionCount == 1,
            "training signal emits one diagnostic per tick regardless of gate state")
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "training-daemon.tick",
            "live spec emits training-daemon.tick title on every fire")

        // The daemon's gate was zero-threshold, so the pipeline ran and the
        // matrix tier has data. This is the primary correctness assertion:
        // runOnce was invoked, not no-op'd.
        #expect(tierBox.value.liveRowCount == 12,
            "training daemon must enrich when gate is open (threshold=0, 12 captures)")
    }

    /// Synthesise a capture audit log for training signal tests.
    private func makeCaptureDaemonLog(count n: Int) -> UnifiedAuditLog {
        var log = UnifiedAuditLog()
        for i in 0..<n {
            let hlc = HLC(
                physicalTime: 1_000 + Int64(i),
                logicalCount: 0, nodeID: 1)
            let entry = UnifiedAuditEntry(
                tier: .locus, hlc: hlc,
                verb: .capture,
                rowID: UUID(),
                fieldPath: "tag_bits",
                beforeValue: .null,
                afterValue: .bitmap(UInt64(1) << (i % 8)))
            log.add(entry)
        }
        return log
    }
}

// MARK: - Training signal test scaffolding

/// Mutable box around an audit log for the training signal test. The
/// spec closure (which is @Sendable) captures the box by reference so
/// it can observe log changes across ticks without an inout binding.
private final class TrainingSignalAuditLogBox: @unchecked Sendable {
    private var current: UnifiedAuditLog
    init(log: UnifiedAuditLog) { self.current = log }
    func read() -> UnifiedAuditLog { current }
}

/// Mutable box around a `MatrixTier` for the training signal test.
/// The `&tierBox.value` syntax in the closure requires a settable
/// stored property; `inout` is not legal across a class boundary.
private final class TrainingSignalMatrixTierBox: @unchecked Sendable {
    var value: MatrixTier = MatrixTier()
}

/// Mutable box around a `MatrixCalibrationRegistry` for the training
/// signal test. Same pattern as `TrainingSignalMatrixTierBox`.
private final class TrainingSignalCalibrationBox: @unchecked Sendable {
    var value: MatrixCalibrationRegistry = MatrixCalibrationRegistry()
}
