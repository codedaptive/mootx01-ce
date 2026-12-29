// HammingTopKBoundaryTiesConformanceTests.swift
//
// Shared conformance vector for the binary (Hamming) lane's top-K
// boundary: Tests/Conformance/hamming_topk_boundary_ties.json.
//
// The vector holds 300 fingerprints built around one probe so that a large
// tie group straddles the K-th position: K=10 cuts inside a 45-way tie at
// distance 2, K=80 cuts inside a 50-way tie at distance 4 (four byte-identical
// payload pairs inside that group exercise the itemID backstop). Insertion
// order is a deterministic shuffle, so an engine that keeps the first-arrived
// members of the tie group, or a heap that drops the secondary keys, returns a
// different subset than the expected list.
//
// Every engine in this port must return exactly the expected ordered list per
// SYNAPSEKIT_SPEC B-6 — distance ASC, vecHash ASC (FNV-1a 64 over the 32 wire
// bytes), then the full key ASC (itemID first):
//   • BruteForceIndex (the oracle),
//   • MIHIndex at m=16 and m=4,
//   • VectorStore.findNearest on the brute-force tier and on the MIH tier
//     (MIH forced active below the default threshold via mihThreshold: 1).
// The fixture is the reference.

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

// MARK: - Suite

@Suite("HammingTopKBoundaryTies conformance", .serialized, .scratchDirectory)
struct HammingTopKBoundaryTiesConformanceTests {
    /// The fixture's own consistency: every expected entry's vec_hash equals
    /// this port's FNV-1a 64 over the candidate's 32 wire bytes, every
    /// expected distance equals the kernel-gated Hamming distance to the
    /// probe, and each case's tie group is at least 40 wide at the boundary.
    /// A drift here means the two ports stop hashing the same bytes.
    @Test func fixtureHashesAndDistancesAreThisPortsValues() throws {
        let f = try BoundaryTiesFixture.load()
        #expect(f.candidates.count == 300)
        let byID = Dictionary(uniqueKeysWithValues: f.candidates.map { ($0.itemID, $0.engram) })
        for c in f.cases {
            #expect(c.tieGroupSize >= 40, "k=\(c.k): tie group at the boundary must be ≥40 wide")
            #expect(c.expected.count == c.k)
            #expect(c.expected.last?.distance == c.boundaryDistance)
            for e in c.expected {
                let engram = try #require(byID[e.itemID])
                #expect(fnv1a64(VectorPayload(engram: engram).bytes) == e.vecHash,
                        "k=\(c.k): vec_hash drift for \(e.itemID)")
                #expect(EngramLib.distance(f.probe, engram) == e.distance,
                        "k=\(c.k): distance drift for \(e.itemID)")
            }
        }
    }

    /// BruteForceIndex — the oracle — returns exactly the expected lists.
    @Test func bruteForceIndexReturnsExpectedOrderedTopK() async throws {
        let f = try BoundaryTiesFixture.load()
        let index = BruteForceIndex()
        for c in f.candidates {
            try await index.add(key: recordKey(c.itemID, fixture: f),
                                vector: VectorPayload(engram: c.engram))
        }
        for c in f.cases {
            let hits = try await index.search(probe: VectorPayload(engram: f.probe),
                                              metric: .hamming, k: c.k, filter: nil)
            expectOrderedList(hits.map { ($0.key.itemID, $0.hammingDistance) },
                              matches: c.expected, context: "BruteForceIndex k=\(c.k)")
        }
    }

    /// MIHIndex at m=16 (the production band count) and m=4 returns the
    /// same lists as the oracle — the progressive-radius heap must keep the
    /// (distance, vecHash, key) order at the K-th boundary.
    @Test(arguments: [MIHBandCount.m16, MIHBandCount.m4])
    func mihIndexReturnsExpectedOrderedTopK(bandCount: MIHBandCount) async throws {
        let f = try BoundaryTiesFixture.load()
        let index = MIHIndex(bandCount: bandCount)
        for c in f.candidates {
            try await index.add(key: recordKey(c.itemID, fixture: f),
                                vector: VectorPayload(engram: c.engram))
        }
        for c in f.cases {
            let hits = try await index.search(probe: VectorPayload(engram: f.probe),
                                              metric: .hamming, k: c.k, filter: nil)
            expectOrderedList(hits.map { ($0.key.itemID, $0.hammingDistance) },
                              matches: c.expected, context: "MIHIndex m=\(bandCount.rawValue) k=\(c.k)")
        }
    }

    /// VectorStore.findNearest on both index tiers: the brute-force tier
    /// (threshold above the corpus size) and the MIH tier (mihThreshold: 1
    /// promotes to MIH as soon as one live binary vector exists). Both must
    /// serve exactly the expected lists through the public seam.
    @Test(arguments: [UInt32(1_000_000), UInt32(1)])
    func vectorStoreFindNearestReturnsExpectedOrderedTopK(mihThreshold: UInt32) async throws {
        let f = try BoundaryTiesFixture.load()
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil, mihThreshold: mihThreshold)
        let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
        for c in f.candidates {
            try await store.addPayload(itemID: c.itemID, vectorIndex: 0,
                                       payload: VectorPayload(engram: c.engram),
                                       modelID: f.modelID, modelVersion: f.modelVersion,
                                       filedAt: filedAt)
        }
        for c in f.cases {
            let matches = try await store.findNearest(probe: f.probe, modelID: f.modelID, limit: c.k)
            expectOrderedList(matches.map { ($0.itemID, $0.distance) },
                              matches: c.expected,
                              context: "VectorStore(mihThreshold: \(mihThreshold)) k=\(c.k)")
        }
    }
}
