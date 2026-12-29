// MIHBruteForceGateCanonical.swift
//
// MIHIndex == BruteForceIndex on the canonical vectors. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 2: MIH == BruteForce gate on canonical vectors

/// The conformance condition: MIHIndex.search must equal BruteForceIndex.search
/// bit-for-bit on all canonical vectors. BruteForceIndex is always the
/// oracle. Any disagreement is a bug in MIH.
@Suite("MIHIndex == BruteForce gate (canonical vectors)", .serialized, .scratchDirectory)
struct MIHBruteForceGateCanonical {
    private func mihAndBrute(bandCount: MIHBandCount) -> (MIHIndex, BruteForceIndex) {
        (MIHIndex(bandCount: bandCount), BruteForceIndex())
    }

    @Test func gate_mih1() async throws {
        let (mih, brute) = mihAndBrute(bandCount: .m4)
        let records: [(String, VectorPayload)] = [
            ("id-1", payload(b0: 0)),
            ("id-2", payload(b0: 7)),
            ("id-3", payload(b0: 0xFF)),
            ("id-4", payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000)),
        ]
        for (id, p) in records {
            try await mih.add(key: key(id), vector: p)
            try await brute.add(key: key(id), vector: p)
        }
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "MIH-1")
    }

    @Test func gate_mih2() async throws {
        let (mih, brute) = mihAndBrute(bandCount: .m4)
        let records: [(String, VectorPayload)] = [
            ("id-1", payload(b0: 0)),
            ("id-2", payload(b0: 7)),
            ("id-3", payload(b0: 0xFF)),
            ("id-4", payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000)),
            ("id-5", payload(b0: 1)),
        ]
        for (id, p) in records {
            try await mih.add(key: key(id), vector: p)
            try await brute.add(key: key(id), vector: p)
        }
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "MIH-2")
    }

    @Test func gate_mih3() async throws {
        let (mih, brute) = mihAndBrute(bandCount: .m4)
        let records: [(String, VectorPayload)] = [
            ("id-10", payload(b0: 3, b1: 3)),
            ("id-11", payload(b0: 0, b1: 0, b2: 0, b3: 0x0F)),
            ("id-12", payload(b0: 0x0F)),
            ("id-13", payload(b0: 1)),
        ]
        for (id, p) in records {
            try await mih.add(key: key(id), vector: p)
            try await brute.add(key: key(id), vector: p)
        }
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 3, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 3, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "MIH-3")
    }

    @Test func gate_mih4() async throws {
        let (mih, brute) = mihAndBrute(bandCount: .m4)
        try await mih.add(key: key("id-1"), vector: payload(b0: 0))
        try await brute.add(key: key("id-1"), vector: payload(b0: 0))
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "MIH-4")
    }

    @Test func gate_mih5() async throws {
        let (mih, brute) = mihAndBrute(bandCount: .m4)
        let records: [(String, VectorPayload)] = [
            ("id-1", payload(b0: 0)),
            ("id-2", payload(b0: 7)),
            ("id-3", payload(b0: 0xFF)),
            ("id-4", payload(b0: 0, b1: 0, b2: 0, b3: 0x8000_0000_0000_0000)),
        ]
        for (id, p) in records {
            try await mih.add(key: key(id), vector: p)
            try await brute.add(key: key(id), vector: p)
        }
        try await mih.remove(key: key("id-4"))
        try await brute.remove(key: key("id-4"))
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "MIH-5")
    }
}
