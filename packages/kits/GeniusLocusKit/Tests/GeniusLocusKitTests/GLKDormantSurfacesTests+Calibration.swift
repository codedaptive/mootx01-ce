// GLKDormantSurfacesTests+Calibration.swift
// GLKDormantSurfacesTests: calibration curve round-trip, decay and closed-handle cases (suite declared in GLKDormantSurfacesTests.swift).

import Testing
import SubstrateTypes
import SubstrateML
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLKDormantSurfacesTests {
    // MARK: - Calibration round-trip

    @Test("calibration: record and read back — single success in bucket 14")
    func calibrationRecordAndRead() async throws {
        let (kit, handle) = try await makeKit()

        // confidence 0.7 → idx = Int(0.7 * 20) = 14
        let now = Date(timeIntervalSince1970: 0)
        try await kit.glkRecordCalibrationOutcome(
            for: handle,
            modelID: "test-model",
            claimedConfidence: 0.7,
            succeeded: true,
            at: now
        )

        let curve = try await kit.glkCalibrationCurve(for: handle, modelID: "test-model")
        let bucket = try #require(curve).buckets[14]
        #expect(bucket.count == 1)
        #expect(bucket.successRate == 1.0)
    }

    @Test("calibration: unknown model returns nil curve")
    func calibrationUnknownModel() async throws {
        let (kit, handle) = try await makeKit()
        let curve = try await kit.glkCalibrationCurve(for: handle, modelID: "no-such-model")
        #expect(curve == nil)
    }

    @Test("calibration: 30-day decay halves bucket count at next write")
    func calibrationDecayHalvesBucketCount() async throws {
        let (kit, handle) = try await makeKit()

        let t0 = Date(timeIntervalSince1970: 0)
        let modelID = "decay-test-model"

        // Record 10 successes at t=0.
        for _ in 0..<10 {
            try await kit.glkRecordCalibrationOutcome(
                for: handle,
                modelID: modelID,
                claimedConfidence: 0.7,
                succeeded: true,
                at: t0
            )
        }

        // Verify 10 successes landed in bucket 14.
        let curveAfter10 = try await kit.glkCalibrationCurve(for: handle, modelID: modelID)
        let b14After10 = try #require(curveAfter10).buckets[14]
        #expect(b14After10.count == 10)
        #expect(abs(b14After10.successRate - 1.0) < 0.001)

        // 30 days later: decay factor = 0.5^(30/30) = 0.5
        // count = round(10 * 0.5) = round(5.0) = 5 (ties round to even = 4 via banker's rounding,
        // but Double.rounded() uses schoolbook rounding — 5.0 → 5).
        // Then record 1 failure: count = 6, rate = (1.0*5 + 0.0)/6 = 5/6 ≈ 0.8333
        let t30 = t0.addingTimeInterval(30 * 24 * 3_600)
        try await kit.glkRecordCalibrationOutcome(
            for: handle,
            modelID: modelID,
            claimedConfidence: 0.7,
            succeeded: false,
            at: t30
        )

        let curveAfterDecay = try await kit.glkCalibrationCurve(for: handle, modelID: modelID)
        let b14AfterDecay = try #require(curveAfterDecay).buckets[14]
        // Count should be 5 (decayed from 10) + 1 new = 6.
        #expect(b14AfterDecay.count == 6)
        // Success rate: (1.0 * 5 + 0.0) / 6 ≈ 0.8333
        #expect(abs(b14AfterDecay.successRate - (5.0 / 6.0)) < 0.001)
    }

    @Test("calibration: estateNotOpen error for glkCalibrationCurve")
    func calibrationCurveUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            _ = try await kit.glkCalibrationCurve(for: handle, modelID: "m")
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }

    @Test("calibration: estateNotOpen error for glkRecordCalibrationOutcome")
    func calibrationRecordUnknownHandle() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        do {
            try await kit.glkRecordCalibrationOutcome(
                for: handle, modelID: "m",
                claimedConfidence: 0.5, succeeded: true,
                at: Date(timeIntervalSince1970: 0))
            Issue.record("Expected estateNotOpen to be thrown")
        } catch let err as GeniusLocusKitError {
            if case .estateNotOpen = err { /* expected */ }
            else { Issue.record("Wrong error type: \(err)") }
        }
    }
}
