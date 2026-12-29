// TrainingDaemonTests+Daemon.swift
// TrainingDaemonTests: the daemon on the standing-signal scheduler, and its test boxes (suite declared in TrainingDaemonTests.swift).

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension TrainingDaemonTests {
    // MARK: - Daemon

    @Test
    func daemonDormantBelowThresholdProducesNoMatrixWork() async {
        let log = makeCaptureLog(count: 3)
        var tier = MatrixTier()
        var calibration = MatrixCalibrationRegistry()
        let daemon = TrainingDaemon(
            gate: TrainingThresholdGate(transitionThreshold: 10))
        let tick = await daemon.runOnce(
            log: log,
            tier: &tier,
            calibration: &calibration)
        #expect(!tick.decision.isActive)
        #expect(tick.passResult.transitionsConsidered == 0,
                "dormant daemon must do no enrichment work")
        #expect(tier.fieldPresence.isEmpty)
        #expect(tier.liveRowCount == 0)
    }

    @Test
    func daemonActiveAtThresholdFiresPipeline() async {
        let log = makeCaptureLog(count: 12)
        var tier = MatrixTier()
        var calibration = MatrixCalibrationRegistry()
        let daemon = TrainingDaemon(
            gate: TrainingThresholdGate(transitionThreshold: 10))
        let tick = await daemon.runOnce(
            log: log,
            tier: &tier,
            calibration: &calibration)
        #expect(tick.decision.isActive)
        #expect(tick.passResult.transitionsConsidered == 12)
        #expect(tier.liveRowCount == 12)
    }

    @Test
    func daemonSchedulerRegistrationFiresOnlyWhenAdmitted() async throws {
        // Register the daemon as a standing signal with a short
        // interval, tick over time, and observe that a below-threshold
        // log does no enrichment while an above-threshold log does.
        // The signal's emit closure captures the daemon and shared
        // mutable state through reference-typed boxes.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-training")
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        defer {
            Task { try? await kit.close(handle) }
        }

        let logBox = AuditLogBox(log: makeCaptureLog(count: 6))
        let tierBox = MatrixTierBox()
        let calibrationBox = CalibrationBox()
        let daemon = TrainingDaemon(
            gate: TrainingThresholdGate(transitionThreshold: 10))

        let spec = SignalSpec(
            name: "training.daemon",
            trigger: .interval(seconds: 0.001),
            emit: { _ in
                let tick = await daemon.runOnce(
                    log: logBox.read(),
                    tier: &tierBox.value,
                    calibration: &calibrationBox.value)
                return [
                    .diagnostic(DiagnosticReport(
                        title: "training.daemon.tick",
                        detail: "transitions=\(tick.decision.transitionCount) " +
                                "active=\(tick.decision.isActive)",
                        observedAt: Date(timeIntervalSince1970: 0)))
                ]
            })

        let signalID = try await kit.registerStandingSignal(
            spec,
            in: handle,
            now: Date(timeIntervalSince1970: 0))

        // Tick 1 — log holds 6 transitions, threshold is 10 → dormant.
        try await kit.signalTick(
            in: handle,
            now: Date(timeIntervalSince1970: 60))
        #expect(tierBox.value.liveRowCount == 0,
                "below-threshold daemon must not enrich")

        // Push the log over the threshold and tick again — the daemon
        // crosses to active and the pipeline runs.
        logBox.replace(with: makeCaptureLog(count: 14))
        try await kit.signalTick(
            in: handle,
            now: Date(timeIntervalSince1970: 120))
        #expect(tierBox.value.liveRowCount == 14,
                "above-threshold daemon must enrich on the next tick")

        // The scheduler-registered daemon produced two diagnostic
        // emissions across the two ticks (one per tick); both surface
        // on the signal's report.
        let status = try await kit.signalStatus(in: handle)
        let report = status.first(where: { $0.signalID == signalID })
        #expect(report != nil)
        #expect(report?.emissionCount == 2,
                "daemon emits one diagnostic per tick regardless of gate state")
    }
}

// MARK: - Test scaffolding

/// Mutable box around an audit log so the spec closure (which captures
/// the box by reference) can observe log growth across ticks.
private final class AuditLogBox: @unchecked Sendable {
    private var current: UnifiedAuditLog
    init(log: UnifiedAuditLog) { self.current = log }
    func read() -> UnifiedAuditLog { current }
    func replace(with log: UnifiedAuditLog) { self.current = log }
}

/// Mutable box around a `MatrixTier`. The `&tierBox.value` syntax in
/// tests requires settable storage and `inout` is not legal across a
/// class boundary directly, so we expose `value` as a `var`.
private final class MatrixTierBox: @unchecked Sendable {
    var value: MatrixTier = MatrixTier()
}

private final class CalibrationBox: @unchecked Sendable {
    var value: MatrixCalibrationRegistry = MatrixCalibrationRegistry()
}
