// RecallRoomDisplayNameTests+Fixture.swift
//
// The live estate for the RecallRoomDisplayName walk-only test: an open
// in-memory estate with corpus and vector lanes, and the helpers that capture,
// index, register and link its drawers.

import Foundation
import GeniusLocusKit
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

extension RecallRoomDisplayNameTests {

    // MARK: - Live estate (the walk-only product proof)

    /// An open in-memory estate with the corpus and vector lanes created but
    /// not yet registered. Registration happens after the anchors are indexed.
    struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let corpus: CorpusContentEngine
        let vectors: VectorStore
    }

    /// Opens a non-federating in-memory estate, which touches no identity key
    /// store.
    func openFixture() async throws -> Fixture {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "recall-room-display-name")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.seedTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.seedTime)
        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate), models: [.default])
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vsStorage)
        return Fixture(kit: kit, handle: handle, corpus: corpus, vectors: vectors)
    }

    /// Captures `content` into `room` of the test wing. A drawer captured here
    /// is not a recall candidate until `indexAnchor` puts it in the lanes.
    func captureDrawer(_ f: Fixture, room: String, _ content: String) async throws -> Drawer {
        try await f.kit.capture(f.handle, CaptureFrame(
            content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
            addedBy: "tester", embeddingModelID: "test-model-v1", wing: Self.wing), now: Self.seedTime)
    }

    /// Puts a drawer into the BM25 and vector lanes, which makes it a possible
    /// recall anchor.
    func indexAnchor(_ f: Fixture, _ drawer: Drawer) async throws {
        try await f.corpus.indexContent(id: drawer.id, now: Self.seedTime)
        let engram = try await f.corpus.embed(drawer.content)
        let modelID = await f.corpus.modelID
        try await f.vectors.addVector(
            itemID: drawer.id, engram: engram,
            modelID: modelID, modelVersion: "1.0", filedAt: Self.seedTime)
    }

    /// Registers both lanes on the handle. Call after every anchor is indexed.
    func registerLanes(_ f: Fixture) async throws {
        try await f.kit.registerCorpus(f.corpus, for: f.handle)
        await f.kit.registerVectorStore(f.vectors, for: f.handle)
    }

    /// Adds a tunnel between two drawers in the test wing.
    func link(_ f: Fixture, from source: Drawer, room sourceRoom: String,
              to target: Drawer, room targetRoom: String) async throws {
        _ = try await f.kit.captureTunnel(f.handle, TunnelCaptureFrame(
            sourceWing: Self.wing, sourceRoom: sourceRoom,
            targetWing: Self.wing, targetRoom: targetRoom,
            label: "relates", addedBy: "tester",
            sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references), now: Self.seedTime)
    }
}
