// SynapseKitTelemetryConformanceTests.swift
//
// §4 of the VectorStore telemetry tests: results are unchanged by telemetry. Isolation rules and the
// shared helpers: SynapseKitTestSupport+Telemetry.swift.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit
import IntellectusLib

// MARK: - §4 Conformance gate

/// VectorStore results are byte-identical whether or not monitoring
/// is enabled. Telemetry MUST NOT alter vector math, engram bytes,
/// result ordering, or counts.
@Suite("§4 SynapseKitTelemetry — conformance (results unchanged by telemetry)", .serialized, .scratchDirectory)
struct SynapseKitTelemetryConformanceTests {

    /// findNearest returns the same ordered results with monitoring
    /// disabled vs enabled.
    @Test("findNearest results are identical with monitoring disabled and enabled")
    func findNearestResultsUnchangedByTelemetry() async throws {
        let storeOff = try await makeFreshStore()
        let storeOn = try await makeFreshStore()
        try await GlobalTestLock.shared.withLock {
            try await withTelemetryCapture { sink in
                let probe = Engram(
                    blocks: 0xAAAA_AAAA_AAAA_AAAA,
                            0xBBBB_BBBB_BBBB_BBBB,
                            0xCCCC_CCCC_CCCC_CCCC,
                            0xDDDD_DDDD_DDDD_DDDD
                )
                let engrams: [(String, Engram)] = [
                    ("d1", Engram(blocks: 0xAAAA_AAAA_AAAA_AAAA, 0xBBBB_BBBB_BBBB_BBBB,
                                  0xCCCC_CCCC_CCCC_CCCC, 0xDDDD_DDDD_DDDD_DDDD)),
                    ("d2", Engram(blocks: 0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_0000_0000,
                                  0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_0000_0000)),
                    ("d3", Engram(blocks: 0x1234_5678_9ABC_DEF0, 0xFEDC_BA98_7654_3210,
                                  0x0F0F_0F0F_0F0F_0F0F, 0xF0F0_F0F0_F0F0_F0F0)),
                ]
                let now = Date(timeIntervalSince1970: 1_700_000_000)

                // --- Run with monitoring OFF ---
                Intellectus.setEnabled(false)
                for (id, eng) in engrams {
                    try await storeOff.addVector(itemID: id, engram: eng,
                                                 modelID: "m", modelVersion: "1",
                                                 filedAt: now)
                }
                let resultsOff = try await storeOff.findNearest(probe: probe, modelID: "m", limit: 3)

                // --- Run with monitoring ON (samples captured by this body) ---
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }
                for (id, eng) in engrams {
                    try await storeOn.addVector(itemID: id, engram: eng,
                                                modelID: "m", modelVersion: "1",
                                                filedAt: now)
                }
                let resultsOn = try await storeOn.findNearest(probe: probe, modelID: "m", limit: 3)

                // Results must be identical regardless of monitoring state.
                #expect(resultsOff.count == resultsOn.count,
                    "findNearest must return same count with monitoring off and on")
                for i in 0..<resultsOff.count {
                    #expect(resultsOff[i].itemID == resultsOn[i].itemID,
                        "result[\(i)].itemID must match; off=\(resultsOff[i].itemID) on=\(resultsOn[i].itemID)")
                    #expect(resultsOff[i].distance == resultsOn[i].distance,
                        "result[\(i)].distance must match; off=\(resultsOff[i].distance) on=\(resultsOn[i].distance)")
                }

                // Monitoring was on: at least some metrics were emitted.
                #expect(sink.count > 0, "at least one metric must be emitted when monitoring is enabled")
            }
        }
    }

    /// addVector + getVector round-trip preserves the engram exactly,
    /// regardless of monitoring state.
    @Test("addVector/getVector round-trip is byte-identical with monitoring disabled and enabled")
    func addVectorGetVectorRoundTripUnchangedByTelemetry() async throws {
        let storeOff = try await makeFreshStore()
        let storeOn = try await makeFreshStore()
        try await GlobalTestLock.shared.withLock {
            try await withTelemetryCapture { _ in
                let now = Date(timeIntervalSince1970: 1_700_000_000)

                // With monitoring OFF.
                Intellectus.setEnabled(false)
                try await storeOff.addVector(itemID: "d1", engram: testEngram,
                                             modelID: "m", modelVersion: "1",
                                             filedAt: now)
                let fetchedOff = try await storeOff.getVector(itemID: "d1", modelID: "m")

                // With monitoring ON.
                Intellectus.setEnabled(true)
                defer { Intellectus.setEnabled(false) }
                try await storeOn.addVector(itemID: "d1", engram: testEngram,
                                            modelID: "m", modelVersion: "1",
                                            filedAt: now)
                let fetchedOn = try await storeOn.getVector(itemID: "d1", modelID: "m")

                #expect(fetchedOff == testEngram,
                    "getVector must return the exact engram with monitoring off")
                #expect(fetchedOn == testEngram,
                    "getVector must return the exact engram with monitoring on")
            }
        }
    }
}
