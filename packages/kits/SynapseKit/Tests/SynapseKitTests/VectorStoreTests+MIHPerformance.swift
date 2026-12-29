// VectorStoreTests+MIHPerformance.swift
//
// Over 150 lines: one test body (mihFasterThanBruteForceAtLargeN, 142 lines with its doc comment); splitting it would
// change logic.
//
// VectorStoreTests: MIH against brute force at large N. The suite: VectorStoreTests.swift; its
// helpers: VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    /// MIH wiring — performance comparison at large N.
    ///
    /// Directly builds BruteForceIndex and MIHIndex from a 100_000-vector
    /// ResidentVectorArray and measures per-query latency for each,
    /// asserting MIH < brute-force (in release builds). The measured numbers
    /// are emitted to stdout for the perf report.
    ///
    /// Data distribution: clustered near-duplicates (realistic for SimHash
    /// fingerprints of semantically similar content). Random uniform codes
    /// have expected NN distance ~128 bits, forcing MIH's progressive-radius
    /// loop to r~110+ (enormous flip enumeration). Clustered codes have NN
    /// distances of 5-20 bits, where MIH's sub-linear advantage materialises.
    ///
    /// LCG constants from Knuth §3.3.4 — full-period UInt64 sequence, used
    /// for deterministic prototype generation and per-vector bit-flip selection.
    ///
    /// I-7 satisfied: BruteForceIndex and MIHIndex both delegate all Hamming
    /// arithmetic to EngramLib → SubstrateKernel. This test measures the
    /// candidate-generation speedup of MIH, not a different distance kernel.
    // slow: constructing 100,000 rows and bulk-building both indexes remains
    // the dominant setup cost. Keep N for the release speed-ratio assertion;
    // debug still checks identical results on the same corpus. ~7.8 s alone
    // (serial runs, 2026-11-05, debug build).
    @Test func mihFasterThanBruteForceAtLargeN() async throws {
        let n = 100_000

        // 20 prototype codes, LCG-generated deterministically.
        // Each vector is a near-duplicate of one prototype with 5 random
        // bits flipped, giving expected NN distance of ~5 bits. Real
        // SimHash fingerprints of near-duplicate content look like this.
        let nProtos = 20
        let bitsToFlip = 5

        var protoWords = [[UInt64]]()  // nProtos × 4 words
        var lcgState: UInt64 = 0xCAFE_BABE_DEAD_BEEF
        for _ in 0..<nProtos {
            var words = [UInt64](repeating: 0, count: 4)
            for w in 0..<4 {
                lcgState = lcgState &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
                words[w] = lcgState
            }
            protoWords.append(words)
        }

        var keys:    [VectorRecordKey] = []
        var storage: [UInt8]           = [UInt8](repeating: 0, count: n * 32)
        keys.reserveCapacity(n)

        // Build corpus: assign each vector to a prototype (round-robin),
        // then flip `bitsToFlip` bits deterministically via LCG.
        storage.withUnsafeMutableBytes { buf in
            for i in 0..<n {
                let proto = protoWords[i % nProtos]
                var w = proto  // copy prototype words

                // Flip bitsToFlip distinct bits using LCG for position selection.
                var flipped = Set<Int>()
                while flipped.count < bitsToFlip {
                    lcgState = lcgState &* 6_364_136_223_846_793_005
                        &+ 1_442_695_040_888_963_407
                    let pos = Int(lcgState >> 56) % 256  // bit 0..255
                    if flipped.insert(pos).inserted {
                        let word = pos / 64
                        let bit  = pos % 64
                        w[word] ^= UInt64(1) << bit
                    }
                }

                let base = i * 32
                buf.storeBytes(of: w[0].littleEndian, toByteOffset: base +  0, as: UInt64.self)
                buf.storeBytes(of: w[1].littleEndian, toByteOffset: base +  8, as: UInt64.self)
                buf.storeBytes(of: w[2].littleEndian, toByteOffset: base + 16, as: UInt64.self)
                buf.storeBytes(of: w[3].littleEndian, toByteOffset: base + 24, as: UInt64.self)
            }
        }
        for i in 0..<n {
            keys.append(VectorRecordKey(
                itemID: "v\(String(format:"%07d", i))",
                vectorIndex: 0, modelID: "m", modelVersion: "1"
            ))
        }

        // Build the model run table for BruteForceIndex scope.
        let partitions = ResidentVectorArray.buildPartitions(keys: keys)
        let arrayWithPartitions = ResidentVectorArray(
            kind: .binary, stride: 32, count: UInt32(n),
            storage: Data(storage), keys: keys,
            modelPartitions: partitions, tombstones: []
        )

        let bfIndex  = BruteForceIndex()
        let mihIndex = MIHIndex(bandCount: .m16)
        await bfIndex.build(from: arrayWithPartitions)
        await mihIndex.build(from: arrayWithPartitions)

        // Probe: near-duplicate of prototype 0 (5 bits flipped from proto[0]).
        let p0 = protoWords[0]
        let probe = Engram(blocks: p0[0] ^ 0x1F, p0[1], p0[2], p0[3])
        let probePayload = VectorPayload(engram: probe)
        let filter: MetadataFilter? = nil
        let k = 10

        // Only optimized builds assert the timing ratio; correctness runs in both.
        #if !DEBUG
        let runs = 5

        // Warm-up (not measured).
        _ = try await bfIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)
        _ = try await mihIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)

        // Measure brute-force.
        var bfTotalMs = 0.0
        for _ in 0..<runs {
            let t0 = Date().timeIntervalSince1970
            _ = try await bfIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)
            bfTotalMs += (Date().timeIntervalSince1970 - t0) * 1000.0
        }
        let bfAvgMs = bfTotalMs / Double(runs)

        // Measure MIH.
        var mihTotalMs = 0.0
        for _ in 0..<runs {
            let t0 = Date().timeIntervalSince1970
            _ = try await mihIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)
            mihTotalMs += (Date().timeIntervalSince1970 - t0) * 1000.0
        }
        let mihAvgMs = mihTotalMs / Double(runs)

        print("[MIH-PERF] n=\(n) k=\(k) bitsFlipped=\(bitsToFlip) " +
              "BF=\(String(format:"%.3f",bfAvgMs))ms " +
              "MIH=\(String(format:"%.3f",mihAvgMs))ms " +
              "speedup=\(String(format:"%.1f",bfAvgMs/mihAvgMs))x")

        #expect(mihAvgMs < bfAvgMs)
        #endif

        // Identical results: MIH == brute-force on the same corpus.
        let bfHits  = try await bfIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)
        let mihHits = try await mihIndex.search(probe: probePayload, metric: .hamming, k: k, filter: filter)
        #expect(bfHits.map(\.key.itemID) == mihHits.map(\.key.itemID))
        #expect(bfHits.map(\.rawDistance) == mihHits.map(\.rawDistance))
    }
}
