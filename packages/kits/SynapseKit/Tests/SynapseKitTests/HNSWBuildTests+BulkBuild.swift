// HNSWBuildTests+BulkBuild.swift
//
// HNSWIndex bulk build: stored-norm distances, recall, duplicates. The suite:
// HNSWBuildTests.swift. The cross-run and cross-thread-count identity test is
// in Tests/Integration/SynapseKitIntegrationTests/HNSWBulkBuildTests.swift.

import Testing
import Foundation
@testable import SynapseKit

extension HNSWBuildTests {
    /// The stored-norm distance equals the per-call recomputation bit for bit,
    /// over 384-dim vectors of widely varied magnitude (not unit length, so
    /// the norms are not trivially 1), a zero vector, and a zero probe.
    // slow: 301 sequential inserts at 384 dims, then 44 x 301 bit-pattern
    // comparisons. Keep the full seeded magnitude and every-7th probe coverage;
    // reducing the draw count changes both. ~121.0 s alone
    // (serial run, 2026-11-05, debug build).
    @Test func storedNormDistanceIsBitIdenticalToRecomputed() async {
        var rng = HNSWBuildRNG(state: 0x5EED)
        let dim = 384
        var vecs: [[Float]] = (0..<300).map { _ in
            // Magnitude 10^[-2, 2]: exercises norms far from 1.
            let scale = Float(pow(10.0, 2.0 * Double(rng.unit())))
            return (0..<dim).map { _ in rng.unit() * scale }
        }
        vecs.append([Float](repeating: 0, count: dim))

        let idx = HNSWIndex()
        for (i, v) in vecs.enumerated() { await idx.insert(itemID: "n\(i)", modelID: "m", vector: v) }
        #expect(await idx.totalCount == vecs.count)

        var probes = stride(from: 0, to: vecs.count, by: 7).map { vecs[$0] }
        probes.append([Float](repeating: 0, count: dim))
        var mismatches = 0, compared = 0
        for p in probes {
            for (i, v) in vecs.enumerated() {
                let stored = await idx.storedNormDistanceForTesting(probe: p, nodeIdx: i)
                if stored.bitPattern != recomputedCosineDistance(p, v).bitPattern { mismatches += 1 }
                compared += 1
            }
        }
        #expect(compared == probes.count * vecs.count)
        #expect(mismatches == 0, "stored-norm distance differs from the recomputed one")
    }

    /// The bulk graph's recall@10 against brute force is no worse than the
    /// one-row-at-a-time graph's, on the same rows in the same order.
    // slow: a sequential and a 4-thread bulk build of 6,000 rows at 48 dims,
    // then 100 recall probes against a shared brute-force oracle. Keep the
    // size: smaller corpora risk saturating both recalls, making >= vacuous.
    // ~226 s alone (serial runs, 2026-11-05, debug build).
    @Test func bulkBuildRecallIsNoWorseThanSequential() async throws {
        let data = hnswBuildCorpus(seed: 0x2EC4, n: 6_100, dim: 48, clusters: 60)
        let rows = Array(data[0..<6_000]), probes = Array(data[6_000...])

        let seq = HNSWIndex()
        for (i, v) in rows.enumerated() {
            await seq.insert(itemID: String(format: "item-%05d", i), modelID: "m", vector: v)
        }
        print("bulk recall: sequential build done")
        let bulk = HNSWIndex()
        await bulk.buildBulk(
            rows.enumerated().map { (itemID: String(format: "item-%05d", $0.offset), modelID: "m", vector: $0.element) },
            threads: 4
        )
        print("bulk recall: bulk build done")
        // Both indexes see the same rows and probes, so their exact oracle is shared.
        let truth = probes.map { p in
            var scored: [(Float, Int)] = []
            for (i, v) in rows.enumerated() {
                var dot: Float = 0
                for j in 0..<p.count { dot += v[j] * p[j] }
                scored.append((dot, i))
            }
            scored.sort { $0.0 != $1.0 ? $0.0 > $1.0 : $0.1 < $1.1 }
            return scored.prefix(10).map { $0.1 }
        }
        print("bulk recall: oracle done")
        let rSeq = try await recallAtK(seq, probes: probes, truth: truth, k: 10)
        let rBulk = try await recallAtK(bulk, probes: probes, truth: truth, k: 10)
        print("recall@10 sequential=\(rSeq) bulk=\(rBulk)")
        #expect(rBulk >= rSeq, "bulk recall \(rBulk) below sequential \(rSeq)")
    }

    /// Upsert and dimension rules match insert: a repeated itemID keeps its
    /// LAST vector, and a vector of the wrong dimension is skipped.
    @Test func bulkBuildKeepsLastDuplicateAndSkipsWrongDimension() async throws {
        let idx = HNSWIndex()
        await idx.buildBulk([
            (itemID: "a", modelID: "m", vector: [1, 0, 0]),
            (itemID: "b", modelID: "m", vector: [0, 1, 0]),
            (itemID: "a", modelID: "m", vector: [0, 0, 1]),
            (itemID: "c", modelID: "m", vector: [1, 1]),
        ], threads: 2)
        #expect(await idx.liveCount == 2, "a (last occurrence) and b; c has the wrong dimension")
        #expect(await idx.totalCount == 2, "the superseded 'a' row is never admitted")
        let hit = try await idx.search(probe: [0, 0, 1], modelID: "m", k: 1)
        #expect(hit.first?.itemID == "a")
        #expect(hit.first?.distance == 0, "'a' carries its LAST vector")
    }
}
