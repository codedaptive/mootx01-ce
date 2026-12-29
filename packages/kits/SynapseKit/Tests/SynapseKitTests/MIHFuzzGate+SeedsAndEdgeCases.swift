// MIHFuzzGate+SeedsAndEdgeCases.swift
//
// MIHFuzzGate across many seeds, on near-duplicate codes, on an empty index and
// with k larger than n. The suite: MIHFuzzGate.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension MIHFuzzGate {
    @Test func fuzz_allM_multipleSeeds() async throws {
        // Five seeds × four m values. Near items within 4 bits of probe.
        let seeds: [UInt64] = [
            0xCAFEBABEDEADBEEF,
            0x1234567890ABCDEF,
            0xFEEDFACECAFEBEEF,
            0xA5A5A5A5A5A5A5A5,
            0x0F0F0F0F0F0F0F0F,
        ]
        let bandCounts: [MIHBandCount] = [.m4, .m8, .m16, .m32]

        for (seedIdx, seed) in seeds.enumerated() {
            for bandCount in bandCounts {
                var state = seed
                let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                                    xorshift64(&state), xorshift64(&state))
                let n = 20 + Int(xorshift64(&state) % 30)  // 20..49
                let k = 2 + Int(xorshift64(&state) % 5)    // 2..6
                let records = nearFarRecords(n: n, k: k, maxNearDist: 4,
                                             probeE: probeE, state: &state)
                try await fuzzRun(
                    records: records,
                    probe: VectorPayload(engram: probeE),
                    k: k, bandCount: bandCount,
                    context: "fuzz-m\(bandCount.rawValue)-n\(n)-k\(k)-seed\(seedIdx)"
                )
            }
        }
    }

    @Test func fuzz_nearDuplicateCodes() async throws {
        // All codes are near-duplicates of the probe — stresses tie-break
        // at boundary distance and multi-band radius expansion.
        var state: UInt64 = 0xAAAAAAAAAAAAAAAA
        let probe = Engram(blocks: 0xFFFF_FFFF_FFFF_FFFF, 0, 0, 0)
        let n = 60
        var records: [(key: VectorRecordKey, payload: VectorPayload)] = []
        for i in 0..<n {
            let flip = UInt64(1) << (xorshift64(&state) % 64)
            let b0 = probe.block0 ^ flip
            let itemID = "near-\(String(format: "%04d", i))"
            records.append((
                key: VectorRecordKey(itemID: itemID, vectorIndex: 0,
                                     modelID: "model-a", modelVersion: "1"),
                payload: VectorPayload(engram: Engram(blocks: b0, 0, 0, 0))
            ))
        }
        for bandCount in [MIHBandCount.m4, .m8, .m16, .m32] {
            try await fuzzRun(
                records: records,
                probe: VectorPayload(engram: probe),
                k: 10, bandCount: bandCount,
                context: "near-dup-m\(bandCount.rawValue)"
            )
        }
    }

    @Test func fuzz_emptyIndex() async throws {
        // Empty index: both should return empty.
        let mih   = MIHIndex(bandCount: .m4)
        let brute = BruteForceIndex()
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "empty-index")
    }

    @Test func fuzz_kLargerThanN() async throws {
        // k > n: both should return all n codes. Near data so termination is fast.
        var state: UInt64 = 0x1111111111111111
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let n = 10, k = 50
        let records = nearFarRecords(n: n, k: n, maxNearDist: 4,
                                     probeE: probeE, state: &state)
        for bandCount in [MIHBandCount.m4, .m8, .m16, .m32] {
            try await fuzzRun(
                records: records,
                probe: VectorPayload(engram: probeE),
                k: k, bandCount: bandCount,
                context: "k-larger-than-n-m\(bandCount.rawValue)"
            )
        }
    }
}
