// CapturePathBenchmarkTests+Fixtures.swift
//
// The perf flag, fresh store, capture corpus and percentile helpers of CapturePathBenchmarkTests
// (CapturePathBenchmarkTests.swift).

import Testing
import SubstrateML
import EngramLib
import PersistenceKit
import IntellectusLib
import Foundation
@testable import SynapseKit

extension CapturePathBenchmarkTests {
    // MARK: - Helpers

    /// Returns true when the environment requests load-sensitive P99 threshold
    /// assertions. Set `MOOTX01_PERF=1` to enable. When false the measurement
    /// loops and Self.report(...) calls still run, so latency numbers always
    /// appear in the test log; only the wall-clock ceiling `#expect` calls are
    /// suppressed. This keeps the default `swift test` deterministic under
    /// concurrent CPU load (CI workers, parallel suites, background processes).
    static var perfAssertionsEnabled: Bool {
        ProcessInfo.processInfo.environment["MOOTX01_PERF"] == "1"
    }

    /// Builds a fresh scratch-SQLite-backed VectorStore. Each call gets
    /// a fresh on-disk scratch store (via `makeScratchStorage()`) so
    /// benchmarks do not share corpus state across suites.
    static func freshStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// 100 distinct strings used by the end-to-end suite. Token mix
    /// is varied (length, punctuation, casing) so the tokenizer's hash
    /// fold exercises a range of inputs rather than a single hot path.
    static func captureCorpus(count: Int) -> [String] {
        let templates = [
            "meeting note: client agreed to the revised timeline",
            "todo write the quarterly review summary",
            "Bob asked about the migration plan, see thread 14",
            "follow up next Tuesday on the SaaS contract",
            "decision: defer the Q3 roadmap until budget closes",
            "research: compare capture latency across backends",
            "remember to file the expense report by Friday end of day",
            "personal: gym at 6am, then groceries on the way home",
            "design note — engram bit assignments are stable across v1",
            "shipping update: VEC-04 merged, VEC-05 in flight, all-new files",
        ]
        var out: [String] = []
        out.reserveCapacity(count)
        for index in 0..<count {
            out.append("\(templates[index % templates.count]) [\(index)]")
        }
        return out
    }

    /// Percentile triplet derived from a sample of nanosecond durations.
    /// `p99Index` is `ceil(0.99 * n) - 1` so that for n = 100 the index
    /// is 98 and for n = 1000 the index is 989 — the highest sample
    /// that is still below the top 1%.
    struct PercentileTriplet {
        let minMs: Double
        let medianMs: Double
        let p99Ms: Double
    }

    static func percentiles(of samples: [UInt64]) -> PercentileTriplet {
        precondition(!samples.isEmpty, "percentile of empty sample undefined")
        let sorted = samples.sorted()
        let n = sorted.count
        let minNs = sorted.first!
        let medianNs = sorted[n / 2]
        // `ceil(0.99 * n) - 1` keeps the index inside the array for n
        // as small as 2; for n = 100 → 98, n = 1000 → 989.
        let rawIndex = Int((Double(n) * 0.99).rounded(.up)) - 1
        let p99Index = max(0, min(n - 1, rawIndex))
        let p99Ns = sorted[p99Index]
        return PercentileTriplet(
            minMs: Double(minNs) / 1_000_000.0,
            medianMs: Double(medianNs) / 1_000_000.0,
            p99Ms: Double(p99Ns) / 1_000_000.0)
    }

    static func nanoseconds(of duration: ContinuousClock.Duration) -> UInt64 {
        // `Duration.components` exposes (seconds, attoseconds). Convert
        // both to nanoseconds and add. UInt64 is safe for benchmark
        // sample windows up to ~584 years — well past any test budget.
        let parts = duration.components
        let secondsAsNanos = UInt64(parts.seconds) &* 1_000_000_000
        let attosAsNanos = UInt64(parts.attoseconds / 1_000_000_000)
        return secondsAsNanos &+ attosAsNanos
    }

    static func report(suite: String, stats: PercentileTriplet) {
        // Bracketed prefix lets the test log be grepped for `[capture-bench`.
        let formatted = String(
            format: "[capture-bench %@] min=%.3f ms  median=%.3f ms  p99=%.3f ms",
            suite, stats.minMs, stats.medianMs, stats.p99Ms)
        print(formatted)
    }
}
