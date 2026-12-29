// MIHFuzzGate.swift
//
// MIHIndex == BruteForceIndex on random near data, one test per band count.
// Seeds and edge cases: MIHFuzzGate+SeedsAndEdgeCases.swift. Suite fixtures:
// MIHFuzzGate+Fixtures.swift. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 3: Randomised fuzz cross-check (the exactness gate)

/// The real exactness gate: many random configurations assert
/// MIH == BruteForce on randomised inputs.
///
/// Fuzz strategy: generate k "near" items within small Hamming distance
/// of the probe, plus n-k random "far" items. This guarantees the stopping
/// rule fires early (when k items are found at small distance), keeping
/// the colex enumeration tractable. Correctness is fully exercised:
/// MIH must find the exact k nearest from a mixed population of near+far codes.
///
/// Motivation: MIH's progressive-radius expansion is sub-linear only on
/// CLUSTERED binary codes. For purely uniform random 256-bit codes, the k
/// nearest are at ~128-bit distance, requiring rho=32+ per band (m=4,
/// sub_bits=64) and C(64,32)≈10^18 enumerations — intractable for tests.
@Suite("MIHIndex == BruteForce fuzz cross-check", .serialized, .scratchDirectory)
struct MIHFuzzGate {
    @Test func fuzz_m4_nearData() async throws {
        // m=4 (sub_bits=64): near items within 4 bits → rho ≤ 1 per band → fast.
        var state: UInt64 = 0xCAFEBABEDEADBEEF
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let n = 50, k = 5
        let records = nearFarRecords(n: n, k: k, maxNearDist: 4, probeE: probeE, state: &state)
        try await fuzzRun(records: records, probe: VectorPayload(engram: probeE),
                          k: k, bandCount: .m4, context: "fuzz-m4-n\(n)-k\(k)")
    }

    @Test func fuzz_m8_nearData() async throws {
        // m=8 (sub_bits=32): near items within 8 bits → rho ≤ 1 per band → fast.
        var state: UInt64 = 0xDEADBEEFCAFEBABE
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let n = 80, k = 10
        let records = nearFarRecords(n: n, k: k, maxNearDist: 8, probeE: probeE, state: &state)
        try await fuzzRun(records: records, probe: VectorPayload(engram: probeE),
                          k: k, bandCount: .m8, context: "fuzz-m8-n\(n)-k\(k)")
    }

    @Test func fuzz_m16_nearData() async throws {
        // m=16 (sub_bits=16): near items within 16 bits → rho ≤ 1 per band → fast.
        var state: UInt64 = 0x0102030405060708
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let n = 80, k = 10
        let records = nearFarRecords(n: n, k: k, maxNearDist: 8, probeE: probeE, state: &state)
        try await fuzzRun(records: records, probe: VectorPayload(engram: probeE),
                          k: k, bandCount: .m16, context: "fuzz-m16-n\(n)-k\(k)")
    }

    @Test func fuzz_m32_nearData() async throws {
        // m=32 (sub_bits=8): near items within 8 bits → rho ≤ 1 per band → fast.
        var state: UInt64 = 0xFEDCBA9876543210
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let n = 80, k = 10
        let records = nearFarRecords(n: n, k: k, maxNearDist: 8, probeE: probeE, state: &state)
        try await fuzzRun(records: records, probe: VectorPayload(engram: probeE),
                          k: k, bandCount: .m32, context: "fuzz-m32-n\(n)-k\(k)")
    }
}
