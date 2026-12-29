// CapturePathBenchmarkTests+EndToEndCapture.swift
//
// CapturePathBenchmarkTests suite 1: end-to-end embed and store. The suite:
// CapturePathBenchmarkTests.swift; its helpers: CapturePathBenchmarkTests+Fixtures.swift.

import Testing
import SubstrateML
import EngramLib
import PersistenceKit
import IntellectusLib
import Foundation
@testable import SynapseKit

extension CapturePathBenchmarkTests {
    // MARK: - Suite 1: End-to-end capture (always runs)

    /// 100 text → embed → store operations through a
    /// FloatSimHashEmbeddingProvider driven by a deterministic
    /// inference closure. The closure stands in for a Core AI model so
    /// the suite runs unconditionally in CI; it exercises the real
    /// embed (closure + canonical FloatSimHash projection) and store
    /// path, which is what the capture-path budget governs. Measures
    /// P99 and median every run; ceilings are enforced only under
    /// MOOTX01_PERF=1. GENIUSLOCUS_ARCHITECTURE_SPEC §12.4 specifies only
    /// the iPhone capture-path P99 < 100 ms target; median < 50 ms is
    /// this suite's local benchmark assertion.
    // slow: 100 text embeds through the 384-dimensional FloatSimHash projection
    // plus stores define the P99 sample; reducing them changes the benchmark.
    // ~32.2 s alone (serial run, 2026-11-05, debug build).
    @Test func testEndToEndCapturePathP99Under100Milliseconds() async throws {
        // Each sample holds GlobalTestLock shared (suite doc, **Telemetry
        // flag**). The P99 and median ceilings are gated on MOOTX01_PERF=1, so
        // the latency numbers logged here are informational unless that flag
        // is set.
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "minilm-v6",
            modelVersion: "1.0.0",
            projectionSeed: 0x4D49_4E4C_4D_5F76_31
        ) { text in
            // Deterministic 384-dim vector derived from the text bytes.
            // Stands in for MiniLM inference; the canonical projection
            // runs against it so the engram geometry is real.
            var v = [Float](repeating: 0, count: 384)
            for (i, byte) in text.utf8.enumerated() {
                v[i % 384] += Float(byte) / 255.0
            }
            return v
        }
        let store = try await Self.freshStore()
        let texts = Self.captureCorpus(count: 100)

        var nanos: [UInt64] = []
        nanos.reserveCapacity(texts.count)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for (offset, text) in texts.enumerated() {
            let sample = try await GlobalTestLock.shared.withSharedLock { () async throws -> UInt64 in
                let started = ContinuousClock.now
                let engram = try await provider.embed(text)
                try await store.addVector(
                    itemID: "capture-\(offset)",
                    engram: engram,
                    modelID: provider.modelID,
                    modelVersion: provider.modelVersion,
                    filedAt: now)
                let elapsed = ContinuousClock.now - started
                return Self.nanoseconds(of: elapsed)
            }
            nanos.append(sample)
        }

        let stats = Self.percentiles(of: nanos)
        Self.report(suite: "end-to-end capture (n=\(texts.count))", stats: stats)

        // P99/median threshold assertions are load-sensitive: calibrated on a
        // quiescent machine; under concurrent CPU load (parallel CI workers, other
        // in-flight swift test runs) the measured percentile regularly exceeds these
        // ceilings even though the code is correct. Gate them behind MOOTX01_PERF=1
        // so the default `swift test` is deterministic. The measurement loop and
        // Self.report(...) above always run, so numbers appear in every test log.
        // To run with thresholds enforced: MOOTX01_PERF=1 swift test --package-path packages/kits/SynapseKit
        if Self.perfAssertionsEnabled {
            #expect(stats.p99Ms < 100.0,
                    "capture-path P99 budget exceeded: \(stats.p99Ms) ms")
            #expect(stats.medianMs < 50.0,
                    "capture-path median budget exceeded: \(stats.medianMs) ms")
        }
    }
}
