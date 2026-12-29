// WriteMirrorOrderTests+ChangeOfKind.swift
//
// WriteMirrorOrderTests gate 3: a change of kind retires the old kind. The suite:
// WriteMirrorOrderTests.swift; its helpers: WriteMirrorOrderTests+Fixtures.swift and +Seeding.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension WriteMirrorOrderTests {
    // MARK: - Gate 3: a change of kind retires the old kind

    @Test("Gate 3a: addPayload binary over float leaves the old float unserved and moves the epoch")
    func binaryOverFloatRetiresFloat() async throws {
        let (storage, store, vectors) = try await seedGraph()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addPayload(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(engram: Self.engram(3)),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        try await expectFloatRetired(store, old: vectors[Self.key]!, stamp: stamp, "gate 3a")
        await storage.close()
    }

    @Test("Gate 3b: addPayload float over binary leaves the old engram unserved and moves the epoch")
    func floatOverBinaryRetiresBinary() async throws {
        let (storage, store) = try await seedBinary()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addPayload(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: vectorA),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        try await expectBinaryRetired(store, stamp: stamp, "gate 3b")
        await storage.close()
    }

    @Test("Gate 3c: addPayloads binary over float leaves the old float unserved and moves the epoch")
    func batchBinaryOverFloatRetiresFloat() async throws {
        let (storage, store, vectors) = try await seedGraph()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addPayloads([VectorPayloadInput(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(engram: Self.engram(3)),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)])
        try await expectFloatRetired(store, old: vectors[Self.key]!, stamp: stamp, "gate 3c")
        await storage.close()
    }

    @Test("Gate 3d: addPayloads float over binary leaves the old engram unserved and moves the epoch")
    func batchFloatOverBinaryRetiresBinary() async throws {
        let (storage, store) = try await seedBinary()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addPayloads([VectorPayloadInput(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: vectorA),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)])
        try await expectBinaryRetired(store, stamp: stamp, "gate 3d")
        await storage.close()
    }

    @Test("Gate 3e: addVectors over float leaves the old float unserved and moves the epoch")
    func engramBatchOverFloatRetiresFloat() async throws {
        let (storage, store, vectors) = try await seedGraph()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addVectors(
            [(itemID: Self.key, engram: Self.engram(3))],
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        try await expectFloatRetired(store, old: vectors[Self.key]!, stamp: stamp, "gate 3e")
        await storage.close()
    }

    @Test("Gate 3f: addPayload binary over float below the HNSW threshold leaves the old float unserved by the exact index and moves the epoch")
    func binaryOverFloatRetiresFloatExactIndex() async throws {
        let (storage, store, vectors) = try await seedExact()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        try await store.addPayload(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(engram: Self.engram(3)),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        try await expectFloatRetired(store, old: vectors[Self.key]!, stamp: stamp, "gate 3f")
        #expect(await store.floatIndexResident(for: Self.modelID), "gate 3f: the exact index must answer the queries")
        #expect(!(await store.hnswIndexResident(for: Self.modelID)), "gate 3f: below the threshold no graph may answer")
        await storage.close()
    }

    @Test("Gate 3g: addPayload binary over float between a rebuild's table read and its install abandons the rebuild and leaves the old float unserved")
    func binaryOverFloatAbandonsInterleavedRebuild() async throws {
        let (storage, store, vectors) = try await seedGraph()
        let stamp = await store._hnswMembershipStamp(for: Self.modelID)
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        // The rebuild reads the table while the key still holds its float;
        // the binary write commits and mirrors before the rebuild installs.
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            try await s.addPayload(
                itemID: Self.key, vectorIndex: 0, payload: VectorPayload(engram: Self.engram(3)),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 3g: the rebuild that read the float before the binary write must abandon its install")
        #expect(!(await store.hnswIndexResident(for: Self.modelID)),
            "gate 3g: the abandoned rebuild must leave no graph resident")
        // The next queries: cosine loads the persisted topology, in which the
        // key's node has no serving float row, and L2 builds the exact index.
        try await expectFloatRetired(store, old: vectors[Self.key]!, stamp: stamp, "gate 3g")
        try await expectServedFromGraph(store, "gate 3g")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 3g: the graph that answered must come from a load, never a rebuild")
        await storage.close()
    }
}
