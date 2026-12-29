// TrainingDaemonTests+Enrichment.swift
// TrainingDaemonTests: the enrichment pipeline (suite declared in TrainingDaemonTests.swift).

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension TrainingDaemonTests {
    // MARK: - Enrichment pipeline

    @Test
    func enrichmentUpdatesMatricesFromAuditLog() {
        let log = makeCaptureLog(count: 8)
        var tier = MatrixTier()
        var calibration = MatrixCalibrationRegistry()
        let pipeline = EnrichmentPipeline()
        let result = pipeline.run(log: log,
                                  tier: &tier,
                                  calibration: &calibration)
        #expect(result.transitionsConsidered == 8)
        #expect(result.fCellsTouched > 0,
                "captures should land on the F matrix")
        #expect(tier.liveRowCount == 8,
                "every capture row contributes to liveRowCount")
        #expect(!tier.fieldPresence.isEmpty,
                "field presence should be non-empty after enrichment")
    }

    @Test
    func enrichmentRespectsAlreadyProcessedWatermark() {
        // First pass: enrich the first 4 captures. Second pass over
        // the full 8-entry log should add the new 4 only.
        let initialLog = makeCaptureLog(count: 4)
        var tier = MatrixTier()
        var calibration = MatrixCalibrationRegistry()
        let pipeline = EnrichmentPipeline()
        let first = pipeline.run(log: initialLog,
                                 tier: &tier,
                                 calibration: &calibration)
        #expect(first.transitionsConsidered == 4)
        let priorRowCount = tier.liveRowCount

        let fullLog = makeCaptureLog(count: 8)
        let second = pipeline.run(log: fullLog,
                                  tier: &tier,
                                  calibration: &calibration,
                                  highWaterMark: first.highWaterMark)
        #expect(second.transitionsConsidered == 4,
                "second pass should only see the tail entries")
        #expect(tier.liveRowCount == priorRowCount + 4)
    }
}
