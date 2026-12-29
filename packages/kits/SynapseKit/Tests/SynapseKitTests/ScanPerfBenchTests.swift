// ScanPerfBenchTests.swift
//
// Scan benchmarks. Skipped unless MOOTX01_SCAN_BENCH=1; run in release.
//
// Two benchmarks over data shaped like a multi-model estate: every item id
// carries one vector per model, so the models' rows interleave in item-id
// order (the order the resident array and the table scan see them).
//
//   - floatTableScanBench: the diskBacked float table scan
//     (`findNearestFloat` under `.diskBacked`) over a SQLite store.
//   - modelScopedBinaryScanBench: a model-scoped `findNearest` on the
//     resident binary lane (brute-force engine; the corpus stays under the
//     MIH threshold), which scans the model's slots of the one shared array.
//
// Run:
//   MOOTX01_SCAN_BENCH=1 \
//   SWIFT_TEST_ARGS="-c release -Xswiftc -enable-testing --filter ScanPerfBenchTests" \
//   make test-one DIR=packages/kits/SynapseKit
//
// Optional env: SCAN_BENCH_ROWS (items per model), SCAN_BENCH_DIM (float
// dimension), SCAN_BENCH_MODELS (model count), SCAN_BENCH_RUNS (timed runs).
// The Rust twin is rust/tests/scan_perf_bench/; the defaults match.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("Scan performance benchmark", .serialized, .scratchDirectory)
struct ScanPerfBenchTests {
    @Test("float table scan benchmark",
          .enabled(if: env["MOOTX01_SCAN_BENCH"] == "1"))
    func floatTableScanBench() async throws {
        let rows = Self.envInt("SCAN_BENCH_ROWS", 10_000)
        let dim = Self.envInt("SCAN_BENCH_DIM", 128)
        let models = Self.envInt("SCAN_BENCH_MODELS", 3)
        let runs = Self.envInt("SCAN_BENCH_RUNS", 15)
        let k = 10

        let storage = try await Self.sqliteStorage("float-scan-bench", hint: .diskBacked)
        // Threshold far above the corpus: no HNSW graph is involved in a table scan.
        let store = VectorStore(storage: storage, hnswThreshold: 1_000_000)
        let ids = Self.modelIDs(models)
        var rng = HNSWBuildRNG(state: 0x5CA7_9E2F)

        let fillStart = Date()
        for chunkStart in stride(from: 0, to: rows, by: 1000) {
            var batch: [VectorPayloadInput] = []
            for i in chunkStart..<min(chunkStart + 1000, rows) {
                for id in ids {
                    let floats = (0..<dim).map { _ in rng.unit() }
                    batch.append(VectorPayloadInput(
                        itemID: String(format: "item-%07d", i), vectorIndex: 0,
                        payload: VectorPayload(floats: floats),
                        modelID: id, modelVersion: "1", filedAt: Self.filedAt))
                }
            }
            try await store.addPayloads(batch)
        }
        let fillSeconds = Date().timeIntervalSince(fillStart)
        let probe = (0..<dim).map { _ in rng.unit() }

        for metric in [FloatMetric.cosine, .l2, .dot] {
            // Warm the page cache and statement cache; not timed.
            _ = try await store.findNearestFloat(
                probe: probe, modelID: ids[0], limit: k, metric: metric)
            var times: [Double] = []
            for _ in 0..<runs {
                let start = DispatchTime.now().uptimeNanoseconds
                let hits = try await store.findNearestFloat(
                    probe: probe, modelID: ids[0], limit: k, metric: metric)
                let end = DispatchTime.now().uptimeNanoseconds
                times.append(Double(end - start) / 1_000_000.0)
                #expect(hits.count == k)
            }
            let (median, minimum) = Self.medianAndMin(times)
            print(String(
                format: "SCAN_BENCH float-table-scan metric=%@ models=%d rows_per_model=%d dim=%d fill_s=%.1f runs=%d median_ms=%.2f min_ms=%.2f",
                "\(metric)", models, rows, dim, fillSeconds, runs, median, minimum))
        }
    }
}
