// PackagerThresholdsDecodeTests.swift
//
// Coverage F of GLKResultsPackagerTests.swift: PackagerThresholds decoded from
// RecallTuningManifest JSON, partial JSON defaults and the projection golden pin.

import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

// MARK: - PackagerThresholds decode tests

@Suite("PackagerThresholds — RecallTuningManifest projection")
struct PackagerThresholdsDecodeTests {

    // MARK: F1 — default projection matches .default

    @Test("RecallTuningManifest.default.packagerThresholds equals PackagerThresholds.default")
    func defaultManifestProjectsToDefaultThresholds() {
        let manifest = RecallTuningManifest.default
        let projected = manifest.packagerThresholds
        #expect(projected == PackagerThresholds.default)
    }

    // MARK: F2 — partial JSON (packager keys absent) fills spec defaults

    @Test("manifest decoded from JSON with no packager keys projects to spec-default thresholds")
    func partialJSONFillsPackagerDefaults() throws {
        // Only classic tuning keys present — packager keys absent.
        let json = #"{"rrf_k": 80, "mmr_lambda": 0.6}"#.data(using: .utf8)!
        let manifest = try JSONDecoder().decode(RecallTuningManifest.self, from: json)
        let projected = manifest.packagerThresholds
        // All packager threshold fields must equal the spec defaults.
        #expect(abs(projected.t1 - 0.25) < 1e-9)
        #expect(abs(projected.t2 - 0.50) < 1e-9)
        #expect(abs(projected.t1Prime - 0.05) < 1e-9)
        #expect(abs(projected.t3Prime - 0.10) < 1e-9)
        #expect(abs(projected.c - 0.20) < 1e-9)
        #expect(projected.kMin == 3)
        #expect(projected.kMax == 20)
    }

    // MARK: F3 — golden pin: custom packager keys round-trip

    @Test("manifest with custom packager keys round-trips exactly (golden pin F)")
    func goldenPinPackagerThresholds() throws {
        // Golden pin: t1=0.30, t2=0.60, t1'=0.08, t3'=0.15, c=0.25, kMin=5, kMax=15.
        let json = #"""
        {
            "rrf_k": 60,
            "mmr_lambda": 0.7,
            "packager_t1": 0.30,
            "packager_t2": 0.60,
            "packager_t1_prime": 0.08,
            "packager_t3_prime": 0.15,
            "packager_c": 0.25,
            "packager_k_min": 5,
            "packager_k_max": 15
        }
        """#.data(using: .utf8)!
        let manifest = try JSONDecoder().decode(RecallTuningManifest.self, from: json)
        let projected = manifest.packagerThresholds

        // Golden pin: exact values from the JSON.
        #expect(abs(projected.t1 - 0.30) < 1e-9)
        #expect(abs(projected.t2 - 0.60) < 1e-9)
        #expect(abs(projected.t1Prime - 0.08) < 1e-9)
        #expect(abs(projected.t3Prime - 0.15) < 1e-9)
        #expect(abs(projected.c - 0.25) < 1e-9)
        #expect(projected.kMin == 5)
        #expect(projected.kMax == 15)
        // Verify the projected value equals the manually constructed one.
        let manual = PackagerThresholds(
            t1: 0.30, t2: 0.60, t1Prime: 0.08, t3Prime: 0.15,
            c: 0.25, kMin: 5, kMax: 15
        )
        #expect(projected == manual)
    }
}
