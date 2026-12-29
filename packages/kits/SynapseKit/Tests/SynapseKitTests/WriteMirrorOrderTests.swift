// WriteMirrorOrderTests.swift
//
// SPEC B-13h mirror order and change of kind.
//
// Gates 1 and 2: two single-row float writes to one key can commit A
// then B and reach their mirrors B then A. The mirror follows the commit
// order: once both writes have returned, the resident float index, the HNSW
// graph and findNearestFloat answer B, the row the table holds. Gate 1 runs
// with a rebuilt graph resident, gate 2a with a graph loaded from its
// persisted topology, gate 2b below the HNSW threshold on the exact index.
//
// Gate 3: a write that changes the kind at a key leaves nothing of
// the old kind serving the key and moves the model's membership epoch, in
// both directions: addPayload (3a binary over float, 3b float over binary),
// addPayloads (3c, 3d) and addVectors (3e, binary over float). Gates 3a to 3e
// seed above the HNSW threshold with a graph resident. Gate 3f runs 3a below
// the threshold, where the exact float index answers every query. Gate 3g
// lands 3a's binary write between an HNSW rebuild's table read and its
// install: the rebuild abandons, and the next query serves nothing of the
// float the write replaced.
//
// Gate 4: a second write to the key that lands between the first
// write's float-index retire and its add leaves one live slot at the key and
// the live float count unchanged.
//
// The write interleaves are forced through the test-only seam
// `VectorStore._armWriteMirrorInterleave(at:_:)`, gate 3g's rebuild
// interleave through `VectorStore._armHNSWInstallInterleave(at:_:)`.
//
// Rust twin: rust/src/vector_store/write_mirror_tests.rs (same gates, same
// names). The Rust mirror retires and adds a float slot in one lock section,
// so its gate 4 interleaves at the commit instead.
//
// This file declares the suite, its constants and gates 1 and 2. Gate 3: +ChangeOfKind; gate 4:
// +OneLiveSlot. Helpers: +Fixtures and +Seeding; the second-write holder: +SecondWrite; the RNG:
// +SplitMix64WM.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

@Suite("Write mirror order and change of kind (B-13h, K-352, K-350)", .scratchDirectory)
struct WriteMirrorOrderTests {
    static let modelID = "write-mirror-model"

    static let dim = 8

    static let count = 20    // > threshold (10)

    static let threshold: UInt32 = 10

    /// An HNSW threshold no query reaches, so every query takes the exact index.
    static let exactThreshold: UInt32 = 1_000

    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    /// The key every gate writes to.
    static let key = "item-3"

    /// Binary rows seeded by the float-over-binary gates.
    static let binaryCount = 10

    // MARK: - Gates 1 and 2: the mirror follows the commit order

    @Test("Gate 1: interleaved writes A then B leave the graph, the exact index and the query answering B")
    func interleavedWritesMirrorCommitOrder() async throws {
        let (storage, store, _) = try await seedGraph()
        try await writeInterleaved(store)
        try await expectServesB(store, metric: .cosine, "gate 1 graph")
        try await expectServedFromGraph(store, "gate 1")
        try await expectServesB(store, metric: .l2, "gate 1 exact index")
        await storage.close()
    }

    @Test("Gate 2a: interleaved writes A then B leave a loaded graph answering B")
    func interleavedWritesMirrorCommitOrderLoadedGraph() async throws {
        let (storage, store, vectors) = try await seedGraph()
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        // Drop the resident graph; the next cosine query loads the persisted topology.
        await store.evictFloatIndices()
        _ = try await store.findNearestFloat(probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        try await expectServedFromGraph(store, "gate 2a setup")
        try await writeInterleaved(store)
        try await expectServesB(store, metric: .cosine, "gate 2a graph")
        try await expectServedFromGraph(store, "gate 2a")
        try await expectServesB(store, metric: .l2, "gate 2a exact index")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 2a: the graph must come from a load, never a rebuild")
        await storage.close()
    }

    @Test("Gate 2b: interleaved writes A then B leave the exact index answering B below the HNSW threshold")
    func interleavedWritesMirrorCommitOrderExactIndex() async throws {
        let (storage, store, _) = try await seedExact()
        try await writeInterleaved(store)
        try await expectServesB(store, metric: .cosine, "gate 2b cosine")
        try await expectServesB(store, metric: .l2, "gate 2b L2")
        #expect(await store.floatIndexResident(for: Self.modelID), "gate 2b: the exact index must stay resident")
        await storage.close()
    }
}
