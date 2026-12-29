// CapturePathBenchmarkTests.swift
//
// The capture-path benchmark suite and its suite 2, VectorStore-only latency. Suite 1:
// +EndToEndCapture; suite 3: +RetrievalLatency; helpers: +Fixtures.

import Testing
import SubstrateML
import EngramLib
import PersistenceKit
import IntellectusLib
import Foundation
@testable import SynapseKit

/// Capture-path benchmark suites: embed, store, and retrieve.
///
/// **Why these numbers.** GENIUSLOCUS_ARCHITECTURE_SPEC §12.4 sets only
/// the capture-path target: P99 under 100 ms on iPhone 13+ Apple Silicon
/// for text → embed → store. This suite's benchmark ceilings are listed
/// below; median, addVector, and retrieval ceilings are local assertions,
/// not requirements from §12.4:
///
/// - End-to-end embed+store: P99 < 100 ms, median < 50 ms.
/// - VectorStore.addVector (no embedding): P99 < 5 ms over 1000 calls.
/// - VectorStore.findNearest (10k corpus, top-K via EngramLib): P99 <
///   75 ms over 100 queries.
///
/// **Note on the retrieval budget.** The path measured here goes
/// through `VectorStore.findNearest`, which uses the resident array and
/// dense-index hot path (BruteForceIndex or MIHIndex). The 75 ms ceiling leaves
/// a meaningful margin (about 1.7x the typical P99 on slower hosts) while keeping
/// the assertion non-flaky: a 50 ms ceiling was crossed by single-sample noise.
///
/// All three suites run unconditionally. The end-to-end suite drives a
/// `FloatSimHashEmbeddingProvider` with a deterministic inference
/// closure standing in for a Core AI model, so the embed+store path is
/// measured without shipping a compiled `.aimodel` asset. Concrete
/// model providers (MiniLM, mpnet, EmbeddingGemma) live in
/// CorpusKitProviders and carry their own tokenizers and projection seeds.
///
/// **Methodology.** Every benchmark captures min / median / P99 over the full sample
/// and asserts on P99 rather than on average. Timing uses
/// `ContinuousClock.now` (monotonic, not subject to wall-clock jumps)
/// and arithmetic is performed in nanoseconds to avoid Double precision
/// loss at sub-millisecond scales. Each suite prints the percentile
/// triplet to the test log so the decision record can cite measured
/// numbers without re-running the binary.
///
/// **Execution model.** These three suites assert wall-clock latency
/// budgets (P99 / median) that were calibrated with each benchmark
/// having the machine to itself while measuring. swift-testing runs
/// `@Test` functions in parallel by default, which would let the three
/// heavy benchmarks contend for CPU and inflate the measured
/// percentiles past their calibrated ceilings. The `.serialized` trait
/// keeps the serial execution the budgets were calibrated under — it
/// changes scheduling only, not a single assertion.
///
/// **Telemetry flag.** The telemetry tests toggle Intellectus'
/// process-wide enabled flag, and while it is on the store also reports its
/// metrics. Each measured sample holds `GlobalTestLock` shared, so the flag
/// cannot change inside a sample. The setup before the first sample (the
/// provider, the store, the retrieval corpus) holds no lock, and the lock is
/// released between samples. A queued telemetry test is admitted when the
/// sample releases unless another exclusive holder precedes it.
///
/// **P99 threshold assertions are load-sensitive and gated behind `MOOTX01_PERF=1`.**
/// Calibrated ceilings (P99 < 100 ms, < 5 ms, < 75 ms; median < 50 ms) can be exceeded
/// by system load from concurrent test runners or background processes, causing spurious
/// failures unrelated to code correctness. The measurement loops and `Self.report(...)` calls
/// always execute so latency numbers appear in every test log; only the ceiling `#expect`
/// calls are suppressed when the flag is absent. To enforce thresholds:
///
///     MOOTX01_PERF=1 swift test --package-path packages/kits/SynapseKit
@Suite("CapturePathBenchmark", .serialized, .scratchDirectory)
struct CapturePathBenchmarkTests {
    private func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    // MARK: - Suite 2: VectorStore-only latency (always runs)

    /// 1000 `addVector` calls with a precomputed `Engram.zero`. Isolates
    /// storage latency from embedding and projection. Measures P99 every
    /// run; ceiling assertion (P99 < 5 ms — the storage half of the
    /// capture-path budget) enforced only under MOOTX01_PERF=1.
    @Test func testVectorStoreAddVectorP99Under5Milliseconds() async throws {
        // Each sample holds GlobalTestLock shared (suite doc, **Telemetry flag**).
        let store = try await Self.freshStore()
        // `Engram.zero` is the canonical empty value; reusing one
        // instance across all calls isolates storage cost from any
        // per-call allocation in the engram construction path.
        let zeroEngram = Engram(blocks: 0, 0, 0, 0)
        let now = Date(timeIntervalSince1970: 1_700_000_100)

        let sampleCount = 1000
        var nanos: [UInt64] = []
        nanos.reserveCapacity(sampleCount)
        for index in 0..<sampleCount {
            let sample = try await GlobalTestLock.shared.withSharedLock { () async throws -> UInt64 in
                let started = ContinuousClock.now
                try await store.addVector(
                    itemID: "store-\(index)",
                    engram: zeroEngram,
                    modelID: "minilm-v6",
                    modelVersion: "1.0.0",
                    filedAt: now)
                let elapsed = ContinuousClock.now - started
                return Self.nanoseconds(of: elapsed)
            }
            nanos.append(sample)
        }

        let stats = Self.percentiles(of: nanos)
        Self.report(suite: "vector-store-only (n=\(sampleCount))", stats: stats)

        // Load-sensitive P99 assertion — runs only under MOOTX01_PERF=1.
        // See suite-level doc for rationale.
        if Self.perfAssertionsEnabled {
            #expect(stats.p99Ms < 5.0,
                    "storage-only P99 budget exceeded: \(stats.p99Ms) ms")
        }
    }
}
