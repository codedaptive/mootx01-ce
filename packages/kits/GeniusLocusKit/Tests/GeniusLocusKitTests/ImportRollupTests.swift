// ImportRollupTests.swift
//
// An import tail (`reindexMissing(among:)`, the scoped sweep each JSON import
// call runs over its own drawers) ends with a Merkle rollup of the rooms and
// wings those drawers live in plus the estate root, not a full recompute of
// every root in the estate. Pinned: a room no call touched keeps the stamp of
// the last full recompute, and the roots after several calls are the ones a
// full recompute computes. Twin of Rust VaultKit
// `import_calls_roll_up_only_their_rooms_and_match_the_full_recompute`.

import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Import closing rollup")
struct ImportRollupTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_699_000_000)

    /// Every node's (lookup name, depth, stored root, updatedAt), walked from the estate root.
    private func tree(_ estate: Estate) async throws -> [UUID: (name: String, depth: Int, root: String, updatedAt: Date)] {
        var out: [UUID: (name: String, depth: Int, root: String, updatedAt: Date)] = [:]
        var pending = [try #require(try await estate.nodeStore.rootNode())]
        while let node = pending.popLast() {
            out[node.id] = (node.lookupName, node.depth, node.merkleRoot.map { "\($0)" } ?? "nil", node.updatedAt)
            pending += try await estate.nodeStore.childNodes(parentId: node.id)
        }
        return out
    }

    @Test("an import tail rolls up only its own rooms, and the roots are the full recompute's")
    func importTailsRollUpOnlyTheirRooms() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "import-rollup-tests"),
            params: EstateProvisionParams(estateName: "Import Rollup Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Self.captureNow)
        defer { Task { try? await kit.close(handle) } }
        func frames(_ room: String, _ count: Int) -> [CaptureFrame] {
            (0..<count).map { i in
                CaptureFrame(content: "\(room) record \(i) about quince marmalade and copper kettles", channel: .typed,
                    room: room, latticeAnchor: .udc("000"), addedBy: "import-rollup", embeddingModelID: "deterministic")
            }
        }
        _ = try await kit.captureBatch(handle, frames("untouched", 1), now: Self.captureNow)
        let estate = try await kit.estate(for: handle)
        let baseline = Date(timeIntervalSince1970: 1_700_000_000)
        try await estate.recomputeAllMerkleRoots(now: baseline)

        for (i, room) in ["room-a", "room-b", "room-c"].enumerated() {
            let ids = try await kit.captureBatch(handle, frames(room, 40), now: baseline.addingTimeInterval(TimeInterval(i + 1))).map(\.id)
            let enqueued = try await kit.reindexMissing(handle: handle, now: Date(), retrainTail: false, among: Set(ids))
            #expect(enqueued == 40)
        }
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))

        let after = try await tree(estate)
        let untouched = try #require(after.values.first { $0.name == "untouched" && $0.depth == 2 })
        #expect(untouched.updatedAt == baseline, "no import tail rolled up a room it did not touch")
        for room in ["room-a", "room-b", "room-c"] {
            #expect(after.values.contains { $0.name == room && $0.root != "nil" }, "\(room) carries a root")
        }
        try await estate.recomputeAllMerkleRoots(now: Date())
        let recomputed = try await tree(estate)
        #expect(after.mapValues { $0.root } == recomputed.mapValues { $0.root }, "the roots are the full recompute's")
    }

}

