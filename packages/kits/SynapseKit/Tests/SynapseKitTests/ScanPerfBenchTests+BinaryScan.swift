// ScanPerfBenchTests+BinaryScan.swift
//
// The model-scoped binary scan benchmark. The suite: ScanPerfBenchTests.swift;
// fixtures: ScanPerfBenchTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ScanPerfBenchTests {
    @Test("model-scoped binary scan benchmark",
          .enabled(if: env["MOOTX01_SCAN_BENCH"] == "1"))
    func modelScopedBinaryScanBench() async throws {
        let rows = Self.envInt("SCAN_BENCH_ROWS", 15_000)
        let models = Self.envInt("SCAN_BENCH_MODELS", 3)
        let runs = Self.envInt("SCAN_BENCH_RUNS", 15)
        let k = 10

        let storage = try await Self.sqliteStorage("binary-scan-bench", hint: .ramResident)
        let store = VectorStore(
            storage: storage, sidecarURL: scratchURL("binary-scan-bench", "vec"))
        let ids = Self.modelIDs(models)
        var rng = HNSWBuildRNG(state: 0xB1A5_C0DE)

        for chunkStart in stride(from: 0, to: rows, by: 5000) {
            var batch: [VectorPayloadInput] = []
            for i in chunkStart..<min(chunkStart + 5000, rows) {
                for id in ids {
                    let engram = Engram(blocks: rng.next(), rng.next(), rng.next(), rng.next())
                    batch.append(VectorPayloadInput(
                        itemID: String(format: "item-%07d", i), vectorIndex: 0,
                        payload: VectorPayload(engram: engram),
                        modelID: id, modelVersion: "1", filedAt: Self.filedAt))
                }
            }
            try await store.addPayloads(batch)
        }
        let probe = Engram(blocks: rng.next(), rng.next(), rng.next(), rng.next())

        // The first query builds the resident index; time it apart from the scans.
        let buildStart = DispatchTime.now().uptimeNanoseconds
        _ = try await store.findNearest(probe: probe, modelID: ids[0], limit: k)
        let buildMs = Double(DispatchTime.now().uptimeNanoseconds - buildStart) / 1_000_000.0

        var times: [Double] = []
        for _ in 0..<runs {
            let start = DispatchTime.now().uptimeNanoseconds
            let hits = try await store.findNearest(probe: probe, modelID: ids[0], limit: k)
            let end = DispatchTime.now().uptimeNanoseconds
            times.append(Double(end - start) / 1_000_000.0)
            #expect(hits.count == k)
        }
        let (median, minimum) = Self.medianAndMin(times)
        print(String(
            format: "SCAN_BENCH binary-model-scoped-scan models=%d rows_per_model=%d slots=%d first_query_build_ms=%.1f runs=%d median_ms=%.3f min_ms=%.3f",
            models, rows, rows * models, buildMs, runs, median, minimum))
    }
}
