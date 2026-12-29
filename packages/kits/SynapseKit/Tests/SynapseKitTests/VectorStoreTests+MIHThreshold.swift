// VectorStoreTests+MIHThreshold.swift
//
// VectorStoreTests: findNearest is identical across the MIH threshold and after demotion below it. The
// suite: VectorStoreTests.swift; its helpers: VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    // MARK: - MIH wiring — threshold policy and index-selection identity

    /// MIH threshold crossing — identical results.
    ///
    /// Loads `threshold` binary vectors into a store whose MIH threshold is
    /// set to that same count, so the (threshold)th insert crosses into MIH
    /// territory. Then asserts that `findNearest` returns IDENTICAL results
    /// to a brute-force-only store (threshold set to UInt32.max) over the
    /// same corpus and probe.
    ///
    /// This is the VectorStore-level gate that complements the bit-for-bit lane
    /// conformance gates MIHBruteForceGateCanonical and MIHFuzzGate. It verifies the threshold routing
    /// logic itself produces no result divergence.
    @Test func findNearestIsIdenticalAcrossMIHThreshold() async throws {
        // Use threshold=20 so we can cross it with a small corpus.
        let threshold: UInt32 = 20
        let storeWithMIH = try await makeStore(mihThreshold: threshold)
        let storeAlwaysBF = try await makeStore(mihThreshold: UInt32.max)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let n = Int(threshold) + 10  // 30 vectors — 10 above threshold

        // Use a deterministic pseudo-random corpus (same seed for both stores).
        // LCG constants from Knuth §3.3.4 (64-bit); wrapping arithmetic produces
        // a full-period sequence. UInt64 avoids signed-overflow UB.
        for i in 0..<n {
            // Spread bits across all four blocks for realistic MIH probing.
            let b0: UInt64 = UInt64(bitPattern: Int64(bitPattern: UInt64(i)))
                &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            let b1 = b0 &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            let b2 = b1 &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            let b3 = b2 &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            let engram = Engram(blocks: b0, b1, b2, b3)
            let itemID = "item-\(String(format: "%04d", i))"
            try await storeWithMIH.addVector(
                itemID: itemID, engram: engram,
                modelID: "minilm", modelVersion: "1.0", filedAt: now
            )
            try await storeAlwaysBF.addVector(
                itemID: itemID, engram: engram,
                modelID: "minilm", modelVersion: "1.0", filedAt: now
            )
        }

        // The store with MIH should now be using MIHIndex (count > threshold).
        let probe = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE,
                           0x0123_4567_89AB_CDEF,
                           0xFFFF_0000_FFFF_0000,
                           0x0000_FFFF_0000_FFFF)
        let k = 10

        let mihMatches = try await storeWithMIH.findNearest(
            probe: probe, modelID: "minilm", limit: k)
        let bfMatches = try await storeAlwaysBF.findNearest(
            probe: probe, modelID: "minilm", limit: k)

        // Exact identity: same count, same itemIDs, same distances, same order.
        #expect(mihMatches.count == bfMatches.count,
                "result count diverged: MIH=\(mihMatches.count) BF=\(bfMatches.count)")
        for (m, b) in zip(mihMatches, bfMatches) {
            #expect(m.itemID == b.itemID,
                    "itemID diverged: MIH=\(m.itemID) BF=\(b.itemID)")
            #expect(m.distance == b.distance,
                    "distance diverged for \(m.itemID): MIH=\(m.distance) BF=\(b.distance)")
        }

        // Sanity: distances are monotone non-decreasing. Within a tied
        // distance the order is (vecHash, itemID) — SPEC B-6 — which
        // the exact cross-engine identity above already pins; the itemID
        // alone is not an ordering claim.
        for i in 1..<mihMatches.count {
            #expect(
                mihMatches[i - 1].distance <= mihMatches[i].distance,
                "MIH result ordering violated at index \(i)"
            )
        }
    }

    /// MIH wiring — threshold demotion.
    ///
    /// Loads past the threshold, then deletes enough vectors to drop back
    /// below. Verifies that `findNearest` still returns correct results
    /// (brute-force takes over) and matches a brute-force-only store.
    @Test func findNearestCorrectAfterDemotionBelowThreshold() async throws {
        let threshold: UInt32 = 5
        let storeWithPolicy = try await makeStore(mihThreshold: threshold)
        let storeAlwaysBF   = try await makeStore(mihThreshold: UInt32.max)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // Load 8 vectors (above threshold=5).
        for i in 0..<8 {
            let engram = Engram(blocks: UInt64(i + 1), 0, 0, 0)
            let itemID = "item-\(i)"
            try await storeWithPolicy.addVector(
                itemID: itemID, engram: engram,
                modelID: "m", modelVersion: "1", filedAt: now
            )
            try await storeAlwaysBF.addVector(
                itemID: itemID, engram: engram,
                modelID: "m", modelVersion: "1", filedAt: now
            )
        }

        // Delete 4 — drops count to 4, below threshold=5 (demote to BF).
        for i in 0..<4 {
            try await storeWithPolicy.deleteVector(itemID: "item-\(i)", modelID: "m")
            try await storeAlwaysBF.deleteVector(itemID: "item-\(i)", modelID: "m")
        }

        let probe = Engram(blocks: 0, 0, 0, 0)
        let policyMatches = try await storeWithPolicy.findNearest(
            probe: probe, modelID: "m", limit: 10)
        let bfMatches = try await storeAlwaysBF.findNearest(
            probe: probe, modelID: "m", limit: 10)

        #expect(policyMatches.map(\.itemID) == bfMatches.map(\.itemID))
        #expect(policyMatches.map(\.distance) == bfMatches.map(\.distance))
    }
}
