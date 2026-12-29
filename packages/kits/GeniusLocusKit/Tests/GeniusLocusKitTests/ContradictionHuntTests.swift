// ContradictionHuntTests.swift
//
// The contradiction hunter's core pass (Brain/GeniusLocusKit+huntContradictions.swift):
// kNN candidate mining over the estate's VectorStore, ConflictCue
// screening, proposed-tunnel emission, durable dedup against settled
// pairs, and the borderline agent-adjudication feed.

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import CorpusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("ContradictionHunt")
struct ContradictionHuntTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    static let modelID = "minilm-v6"

    func makeKit() async throws -> (GeniusLocusKit, EstateHandle, VectorStore) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hunt-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)

        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit, handle, vectorStore)
    }

    func captureFrame(
        content: String,
        room: String,
        sensitivity: AdjectiveSensitivity = .normal
    ) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "hunt-tests",
            embeddingModelID: Self.modelID,
            sensitivity: sensitivity
        )
    }

    /// Capture a drawer and file a vector for it. `engram` controls the
    /// kNN neighbourhood: identical engrams are distance-0 pairs.
    @discardableResult
    func plant(
        _ content: String,
        engram: Fingerprint256,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        vectorStore: VectorStore
    ) async throws -> Drawer {
        let drawer = try await kit.capture(handle, captureFrame(content: content, room: "study"), now: Self.t0)
        try await vectorStore.addVector(
            itemID: drawer.id, engram: engram, modelID: Self.modelID,
            modelVersion: "1.0", filedAt: Self.t0)
        return drawer
    }

    /// Near engram pair (distance 0) plus a far filler engram.
    let near = Fingerprint256(block0: 0xAAAA, block1: 0xBBBB, block2: 0xCCCC, block3: 0xDDDD)
    let far = Fingerprint256(
        block0: 0xFFFF_FFFF_FFFF_FFFF, block1: 0xFFFF_FFFF_FFFF_FFFF,
        block2: 0x1234_5678_9ABC_DEF0, block3: 0x0FED_CBA9_8765_4321)
}
