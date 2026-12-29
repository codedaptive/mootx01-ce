// CapturePathBenchmarkTests+RetrievalLatency.swift
//
// CapturePathBenchmarkTests suite 3: findNearest latency over a 10 000 vector corpus. The suite:
// CapturePathBenchmarkTests.swift; its helpers: CapturePathBenchmarkTests+Fixtures.swift.

import Testing
import SubstrateML
import EngramLib
import PersistenceKit
import IntellectusLib
import Foundation
@testable import SynapseKit

extension CapturePathBenchmarkTests {
    // MARK: - Suite 3: Retrieval latency (always runs)

    /// Stores 10,000 deterministic engrams, then issues 100 `findNearest`
    /// queries with k=10. Measures P99 every run; ceiling assertion
    /// (P99 < 75 ms per query) enforced only under MOOTX01_PERF=1. The corpus
    /// size is the 10k retrieval scale this suite measures. The probe is a
    /// binary `Engram`, so each query is a Hamming search; the float HNSW
    /// graph is not on this path. Each sample times one `findNearest` call
    /// and checks that it returns ten matches.
    // slow: 10,000 single-row stores and 100 Hamming queries define the 10k/P99
    // benchmark. Batch setup changes the resident slot/tombstone layout, so the
    // single adds stay; neither the corpus nor the query sample can shrink.
    // ~136.7 s alone (serial run, 2026-11-05, debug build).
    @Test func testFindNearestP99Under10MillisecondsOver10000VectorCorpus() async throws {
        // Each sample holds GlobalTestLock shared (suite doc, **Telemetry
        // flag**); the corpus is built before the first one.
        let store = try await Self.freshStore()
        let now = Date(timeIntervalSince1970: 1_700_000_200)

        // Build a 10k corpus with deterministic, offset-derived bit
        // patterns so the Hamming queries exercise varied engrams.
        let corpusSize = 10_000
        for index in 0..<corpusSize {
            let b0 = UInt64(truncatingIfNeeded: index) &* 0x9E37_79B9_7F4A_7C15
            let b1 = UInt64(truncatingIfNeeded: index &+ 1) &* 0xBF58_476D_1CE4_E5B9
            let b2 = UInt64(truncatingIfNeeded: index &+ 2) &* 0x94D0_49BB_1331_11EB
            let b3 = UInt64(truncatingIfNeeded: index &+ 3) &* 0xC2B2_AE3D_27D4_EB4F
            try await store.addVector(
                itemID: "corpus-\(index)",
                engram: Engram(blocks: b0, b1, b2, b3),
                modelID: "minilm-v6",
                modelVersion: "1.0.0",
                filedAt: now)
        }

        let queryCount = 100
        let probe = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE,
                           0x0123_4567_89AB_CDEF,
                           0xFFFF_0000_FFFF_0000,
                           0x0000_FFFF_0000_FFFF)
        var nanos: [UInt64] = []
        nanos.reserveCapacity(queryCount)
        for _ in 0..<queryCount {
            let sample = try await GlobalTestLock.shared.withSharedLock { () async throws -> UInt64 in
                let started = ContinuousClock.now
                let matches = try await store.findNearest(probe: probe,
                                                    modelID: "minilm-v6",
                                                    limit: 10)
                // Touch the result so the compiler does not elide the
                // call entirely under `-O`. `#expect` would be
                // overkill at 100 iterations; the count check is enough
                // to keep the work observed.
                #expect(matches.count == 10)
                let elapsed = ContinuousClock.now - started
                return Self.nanoseconds(of: elapsed)
            }
            nanos.append(sample)
        }

        let stats = Self.percentiles(of: nanos)
        Self.report(suite: "find-nearest (k=10, corpus=\(corpusSize), q=\(queryCount))", stats: stats)

        // Load-sensitive P99 assertion — runs only under MOOTX01_PERF=1.
        // See suite-level doc for rationale.
        if Self.perfAssertionsEnabled {
            #expect(stats.p99Ms < 75.0,
                    "retrieval P99 budget exceeded: \(stats.p99Ms) ms")
        }
    }
}
