// BundleStoreTests: merkle root tests. The suite and its traits are declared in BundleStoreTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import SubstrateTypes
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import PersistenceKitSQLite
import SQLite3

extension BundleStoreTests {
    // MARK: - Content-addressed id (cross-language vectors)
    @Test func deriveIDMatchesCrossLanguageGroundTruth() {
        // Expected values are RFC 4122 v5 UUIDs from the reference (Python
        // uuid5, Rust Uuid::new_v5). The same literals are asserted in the
        // Rust parity test, so both ports stay byte-identical.
        #expect(
            Chunk.deriveID(sourceID: "doc-A", startOffset: 0, text: "hello world").uuidString.lowercased()
            == "e12ecb90-0ba9-588d-8d83-c0266f6aa2d5")
        #expect(
            Chunk.deriveID(sourceID: "doc-A", startOffset: 800, text: "second").uuidString.lowercased()
            == "6f3a935a-cd10-5083-b143-f330be4d81da")
        #expect(
            Chunk.deriveID(sourceID: "src-E", startOffset: 0, text: "original").uuidString.lowercased()
            == "dc121d31-5fec-5404-9208-01a11d044191")
    }

    @Test func deriveIDIsContentSensitive() {
        // Different offset or different text yields a different id.
        #expect(
            Chunk.deriveID(sourceID: "doc-A", startOffset: 0, text: "x")
            != Chunk.deriveID(sourceID: "doc-A", startOffset: 1, text: "x"))
        #expect(
            Chunk.deriveID(sourceID: "doc-A", startOffset: 0, text: "x")
            != Chunk.deriveID(sourceID: "doc-A", startOffset: 0, text: "y"))
    }

    // MARK: - Per-corpus Merkle root
    @Test func corpusMerkleRootEmptyBeforeInsert() async throws {
        let store = try await makeStore()
        let root = try await store.corpusMerkleRoot(for: "nonexistent")
        #expect(root == MerkleRoot.empty)
    }

    @Test func corpusMerkleRootUpdatesAfterInsert() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let c1 = Chunk(
                sourceID: "src-merkle", startOffset: 0, length: 5, text: "alpha",
                hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            try await store.insert([c1], now: Self.storeRowsNow)
            let root1 = try await store.corpusMerkleRoot(for: "src-merkle")
            #expect(root1 != MerkleRoot.empty)

            let c2 = Chunk(
                sourceID: "src-merkle", startOffset: 10, length: 4, text: "beta",
                hlc: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1))
            try await store.insert([c2], now: Self.storeRowsNow)
            let root2 = try await store.corpusMerkleRoot(for: "src-merkle")
            #expect(root2 != MerkleRoot.empty)
            #expect(root2 != root1, "root must change when a chunk is added")
        }
    }

    @Test func corpusMerkleRootDiffersPerSource() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let c1 = Chunk(
                sourceID: "src-X", startOffset: 0, length: 5, text: "hello",
                hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            let c2 = Chunk(
                sourceID: "src-Y", startOffset: 0, length: 5, text: "world",
                hlc: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1))
            try await store.insert([c1, c2], now: Self.storeRowsNow)
            let rootX = try await store.corpusMerkleRoot(for: "src-X")
            let rootY = try await store.corpusMerkleRoot(for: "src-Y")
            #expect(rootX != MerkleRoot.empty)
            #expect(rootY != MerkleRoot.empty)
            #expect(rootX != rootY, "different corpora must have different roots")
        }
    }

    @Test func globalCorpusMerkleRootReflectsAllCorpora() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let emptyGlobal = try await store.globalCorpusMerkleRoot()
            #expect(emptyGlobal == MerkleRoot.empty)

            let c1 = Chunk(
                sourceID: "src-G1", startOffset: 0, length: 4, text: "data",
                hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            try await store.insert([c1], now: Self.storeRowsNow)
            let global1 = try await store.globalCorpusMerkleRoot()
            #expect(global1 != MerkleRoot.empty)

            let c2 = Chunk(
                sourceID: "src-G2", startOffset: 0, length: 4, text: "more",
                hlc: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1))
            try await store.insert([c2], now: Self.storeRowsNow)
            let global2 = try await store.globalCorpusMerkleRoot()
            #expect(global2 != global1, "global root must change when a new corpus is added")
        }
    }

    // MARK: - Content-addressed id
    @Test func reingestionIsIdempotent() async throws {
        // Re-chunking the same source text and re-inserting must not
        // grow the store: content-addressed ids make the second pass a
        // batch of duplicate-key no-ops. This is the guarantee the
        // sync layer's .appendOnly conflict policy depends on.
        try await GlobalTestLock.shared.withSharedLock {
            let store = try await makeStore()
            let c = Chunk(
                sourceID: "doc-Z", startOffset: 0, length: 5, text: "hello",
                hlc: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1))
            try await store.insert([c], now: Self.storeRowsNow)

            // A fresh Chunk built from identical content gets the same id,
            // even with a different HLC tag (hlc is not part of identity).
            let again = Chunk(
                sourceID: "doc-Z", startOffset: 0, length: 5, text: "hello",
                hlc: HLC(physicalTime: 999, logicalCount: 0, nodeID: 2))
            #expect(c.id == again.id)
            try await store.insert([again], now: Self.storeRowsNow)

            let n = try await store.count()
            #expect(n == 1)
        }
    }
}
