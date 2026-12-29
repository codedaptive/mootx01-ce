// GraphCentralityCapTests.swift
//
// Cap tests for the NeuronKit pool-reduce path.
//
// Findings covered:
//   • Pool-reduce bounded drain: over the cap the tick FIRES and drains a
//     bounded batch (≤ poolReduceFileCap = 500); it never defers, because a
//     deferred reduce cannot shrink an over-cap pool.
//
// Lock: pool-reduce tick tests run over FakeGovernorSubstrate (no
// estate) and hold shared from tick through stop; over the fake no duty reaches
// an emitter. File setup, cleanup and local assertions stay outside the lock so
// they cannot hold up telemetry captures. See
// IntellectusTestLock.swift.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import NeuronKit

// ──────────────────────────────────────────────────────────────────────────────
// MARK: - Pool-reduce file-count back-pressure
// ──────────────────────────────────────────────────────────────────────────────

@Suite("AutonomicGovernor pool-reduce bounded drain", .serialized)
struct PoolReduceBackPressureTests {

    // Shared governor factory over a fresh FakeGovernorSubstrate, so no estate
    // is opened — every cadence except the pool reducer's is Int.max. The first
    // tick still spawns the graph-centrality duty (its first fire ignores the
    // cadence); over the fake that duty does nothing.
    private func makeGovernor(
        poolDir: URL?,
        tableURL: URL?,
        poolReduceCadenceMs: Int = 0   // 0 = fire every tick
    ) -> AutonomicGovernor {
        FakeGovernorSubstrate().makeGovernor(
            poolReduceCadenceMs: poolReduceCadenceMs,
            poolDirectory: poolDir,
            poolTableArtifactURL: tableURL)
    }

    /// Over the cap the tick must FIRE and drain a bounded batch (≤ cap), never
    /// defer: deferring would skip the very reduce that shrinks the pool, so the
    /// pool would grow without bound. With 501 submissions, one tick drains exactly
    /// the cap (500), leaving one for the next tick.
    @Test("pool dir over cap drains a bounded batch — one tick drains the cap")
    func poolReduce_drainsBoundedBatch_whenOverCap() async throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("neuronkit-pool-cap-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        // 501 valid submissions (one above the cap), named so filename order is
        // chronological — the reducer drains oldest-first.
        let fileCount = 501
        for i in 0..<fileCount {
            let body = #"{"table_version":"1.0.0","platform":"test","tagger_version":"1","entries":[{"token":"tok\#(i)","tag":"NOUN"}]}"#
            let name = String(format: "pool_%04d.json", i)
            try Data(body.utf8).write(to: tmp.appendingPathComponent(name))
        }

        let tableURL = tmp.appendingPathComponent("table.json")
        let gov = makeGovernor(poolDir: tmp, tableURL: tableURL, poolReduceCadenceMs: 0)

        let report = try await withSharedIntellectusLock {
            let report = await gov.tick(now: Date())
            await gov.stop()
            return report
        }

        // Remaining top-level pool_*.json submissions (drained ones moved to the
        // archive/ or quarantine/ subdirs).
        let remaining = try FileManager.default.contentsOfDirectory(atPath: tmp.path)
            .filter { $0.hasPrefix("pool_") && $0.hasSuffix(".json") }
            .count

        #expect(report.poolReduceFired,
            "over-cap must FIRE a bounded drain, not defer — the deadlock is fixed")
        #expect(remaining == fileCount - 500,
            "one tick drains exactly the cap (500); the remainder stays for the next tick")
    }

    /// When the pool directory is empty (0 files), the tick should fire the
    /// reducer normally (no back-pressure skip). The reducer will return a
    /// noop (empty pool), so poolReduceFired = true and tableSwapped = false.
    @Test("empty pool dir fires reducer normally — poolReduceFired is true")
    func poolReduce_fires_normally_with_empty_dir() async throws {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("neuronkit-pool-empty-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let tableURL = tmp.appendingPathComponent("table.json")
        let gov = makeGovernor(poolDir: tmp, tableURL: tableURL, poolReduceCadenceMs: 0)

        let report = try await withSharedIntellectusLock {
            let report = await gov.tick(now: Date())
            await gov.stop()
            return report
        }
        // poolReduceFired is true (the reduce ran — it just returned noop because
        // the pool dir is empty, but the attempt happened).
        #expect(report.poolReduceFired,
            "poolReduceFired must be true when pool dir is empty (reduce proceeds, returns noop)")
    }
}
