// CompositionConformanceTests+AuditAndTraining.swift
// CompositionConformanceTests: the unified audit projection and the training daemon as a standing signal (suite declared in CompositionConformanceTests.swift).

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
@testable import GeniusLocusKit

extension CompositionConformanceTests {
    // MARK: - Audit projection across both tiers

    /// Composes the unified audit log with the matrix tier
    /// over a log that interleaves entries from both storage tiers.
    /// The projection must key per `(tier, rowID)` so cross-tier UUID
    /// collisions do not collapse rows; the matrix tier's enrichment
    /// pass must fold both tiers' entries.
    @Test
    func unifiedAuditProjectionAndEnrichmentFoldBothTiers() {
        var log = UnifiedAuditLog()

        // Three rows in the locus tier, two in the rag tier. The HLCs
        // interleave to exercise the cross-tier ordering invariant.
        let locusRowA = UUID()
        let locusRowB = UUID()
        let ragRowA = UUID()
        let ragRowB = UUID()
        let locusRowC = UUID()

        func addEntry(
            tier: AuditTier, step: Int64, verb: UnifiedAuditVerb,
            row: UUID, path: String, after: UnifiedAuditValue
        ) {
            let hlc = HLC(physicalTime: step, logicalCount: 0, nodeID: 1)
            log.add(UnifiedAuditEntry(
                tier: tier, hlc: hlc, verb: verb, rowID: row,
                fieldPath: path, beforeValue: .null, afterValue: after
            ))
        }

        addEntry(tier: .locus, step: 1, verb: .capture, row: locusRowA,
                 path: "tag_bits", after: .bitmap(0x01))
        addEntry(tier: .rag,   step: 2, verb: .capture, row: ragRowA,
                 path: "tag_bits", after: .bitmap(0x02))
        addEntry(tier: .locus, step: 3, verb: .capture, row: locusRowB,
                 path: "tag_bits", after: .bitmap(0x04))
        addEntry(tier: .rag,   step: 4, verb: .capture, row: ragRowB,
                 path: "tag_bits", after: .bitmap(0x08))
        addEntry(tier: .locus, step: 5, verb: .capture, row: locusRowC,
                 path: "tag_bits", after: .bitmap(0x10))

        let projection = AuditProjectionFold.project(log)
        #expect(projection.count == 5)
        #expect(projection.rows(in: .locus).count == 3)
        #expect(projection.rows(in: .rag).count == 2)

        // Composition with the matrix tier: every capture should land
        // on F-counts and bump `liveRowCount`. The enrichment pipeline
        // folds both tiers; the matrix tier itself is tier-agnostic.
        var tier = MatrixTier()
        var calibration = MatrixCalibrationRegistry()
        let pipeline = EnrichmentPipeline()
        let result = pipeline.run(log: log, tier: &tier, calibration: &calibration)
        #expect(result.transitionsConsidered == 5)
        #expect(tier.liveRowCount == 5,
                "enrichment must fold every capture across both tiers")
        #expect(!tier.fieldPresence.isEmpty,
                "captures must populate F-counts")
    }

    // MARK: - Standing-signal + training-daemon composition

    /// Composes the standing-signal scheduler with the training daemon
    /// (training daemon) on one estate: the daemon is registered as a
    /// standing signal, ticks at a controlled interval, and only
    /// enriches when the gate admits. This proves the scheduler and the
    /// daemon are interchangeable at the SignalSpec boundary.
    @Test
    func trainingDaemonRegistersAsStandingSignalAndGatesProperly() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-daemon-composition")
        let storage = try await self.storage(zoomLow: 0, high: 100)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        defer {
            Task { try? await kit.close(handle) }
        }

        // Synthesise a small audit log so the gate trips only after the
        // log grows past the threshold.
        let logBox = AuditLogBox()
        for i in 0..<4 {
            logBox.append(verb: .capture, row: UUID(),
                          step: Int64(i + 1),
                          after: .bitmap(UInt64(1) << (i % 8)))
        }
        let tierBox = MatrixTierBox()
        let calibBox = CalibrationBox()
        let daemon = TrainingDaemon(
            gate: TrainingThresholdGate(transitionThreshold: 8))

        let spec = SignalSpec(
            name: "training.composition",
            trigger: .interval(seconds: 0.001),
            emit: { _ in
                let tick = await daemon.runOnce(
                    log: logBox.read(),
                    tier: &tierBox.value,
                    calibration: &calibBox.value)
                return [
                    .diagnostic(DiagnosticReport(
                        title: "training.composition.tick",
                        detail: "active=\(tick.decision.isActive) " +
                                "transitions=\(tick.decision.transitionCount)",
                        observedAt: Date(timeIntervalSince1970: 0)))
                ]
            })
        _ = try await kit.registerStandingSignal(
            spec, in: handle, now: Date(timeIntervalSince1970: 0))

        // Tick once with the small log — gate dormant.
        try await kit.signalTick(in: handle, now: Date(timeIntervalSince1970: 60))
        #expect(tierBox.value.liveRowCount == 0,
                "below-threshold daemon must not enrich")

        // Grow the log past the threshold and tick again — gate active.
        for i in 4..<10 {
            logBox.append(verb: .capture, row: UUID(),
                          step: Int64(i + 1),
                          after: .bitmap(UInt64(1) << (i % 8)))
        }
        try await kit.signalTick(in: handle, now: Date(timeIntervalSince1970: 120))
        #expect(tierBox.value.liveRowCount == 10,
                "above-threshold daemon must enrich on next tick")
    }
}

// MARK: - Mutable boxes

/// The standing-signal emit closure captures these by reference so the
/// scheduler-driven daemon can observe and mutate test state across
/// ticks. Mirrors the boxes used in `TrainingDaemonTests`.
private final class AuditLogBox: @unchecked Sendable {
    private var current = UnifiedAuditLog()

    func read() -> UnifiedAuditLog { current }

    func append(verb: UnifiedAuditVerb,
                row: UUID,
                step: Int64,
                after: UnifiedAuditValue) {
        let hlc = HLC(physicalTime: step, logicalCount: 0, nodeID: 1)
        current.add(UnifiedAuditEntry(
            tier: .locus, hlc: hlc, verb: verb, rowID: row,
            fieldPath: "tag_bits", beforeValue: .null, afterValue: after
        ))
    }
}

private final class MatrixTierBox: @unchecked Sendable {
    var value: MatrixTier = MatrixTier()
}

private final class CalibrationBox: @unchecked Sendable {
    var value: MatrixCalibrationRegistry = MatrixCalibrationRegistry()
}
