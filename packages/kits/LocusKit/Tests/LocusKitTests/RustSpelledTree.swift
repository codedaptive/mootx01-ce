// RustSpelledTree.swift
// The lowercase-id node tree fixture shared by IDBindingTests (SQLite) and
// PostgreSQLScopedReadTests (live PostgreSQL).

import Foundation
import SQLite3
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

/// A node tree with lowercase TEXT ids and parent references, inserted through
/// the row store with exactly those bytes. Lowercase is the departure from
/// `uuidString`'s uppercase that keeps the rows matching the other port's
/// stored bytes. Shared by the SQLite case and the live PostgreSQL case. Every
/// id and name is fresh per run and every count is taken inside the tree's own
/// wing and room: the live case runs on a database earlier runs also wrote.
enum RustSpelledTree {
    /// A node row with lowercase `id` and `parent_id` text.
    static func insertNode(
        _ storage: any Storage, id: UUID, parent: UUID, name: String, depth: Int64, at second: Double
    ) async throws {
        let now = Date(timeIntervalSince1970: second)
        var clock = HLCGenerator(nodeID: 0)
        _ = try await storage.rowStore.insert(table: "nodes", values: [
            "id": .text(id.uuidString.lowercased()),
            "parent_id": .text(parent.uuidString.lowercased()),
            "display_name": .text(name),
            "lookup_name": .text(Node.normalizeLookupName(name)),
            "depth": .int(depth),
            "lifecycle": .int(0),
            "created_hlc": .hlc(try clock.send(now: EpochMillis.from(now))),
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now),
        ])
    }

    private static func frame(_ content: String, wing: String, room: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room,
                     latticeAnchor: LatticeAnchor(udcCode: "0"), addedBy: "test-agent",
                     embeddingModelID: "test-embed-v1", wing: wing)
    }

    /// Builds the tree on `storage` (opened by `Estate.create`) and checks
    /// every Swift lookup over it.
    static func verify(_ storage: any Storage) async throws {
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"),
            now: TestInstant.now)
        let nodes = NodeStore(storage: storage)
        let root = try #require(try await nodes.rootNode())
        let (wing, room, chest) = (UUID(), UUID(), UUID())
        let run = UUID().uuidString
        let wingName = "Rust Wing \(run)", roomName = "Rust Room \(run)"
        // The root's id as a lowercase parent reference.
        try await insertNode(storage, id: wing, parent: root.id, name: wingName, depth: 1, at: 1001)
        try await insertNode(storage, id: room, parent: wing, name: roomName, depth: 2, at: 1002)

        // NodeStore id lookups.
        #expect(try await nodes.getNode(id: wing)?.parentId == root.id, "getNode")
        #expect(try await nodes.childNodes(parentId: root.id).map(\.id).contains(wing), "childNodes of root")
        #expect(try await nodes.childNodes(parentId: wing).map(\.id) == [room], "childNodes of wing")
        #expect(try await nodes.findNode(displayName: roomName.lowercased(), parentId: wing)?.id == room, "findNode")

        // A capture into the fixture's wing and room files there: no twin wing
        // or room is created, and the drawer's parent is the room.
        // The root's children counted by this run's wing name only: other
        // runs' wings sit under the shared root on PostgreSQL.
        func tree() async throws -> [Int] {
            [try await nodes.childNodes(parentId: root.id).filter { $0.displayName == wingName }.count,
             try await nodes.childNodes(parentId: wing).count,
             try await nodes.childNodes(parentId: room).count]
        }
        let before = try await tree()
        let first = try await estate.capture(frame("rust spelled first", wing: wingName, room: roomName), now: Date(timeIntervalSince1970: 1_700_000_000))
        let second = try await estate.capture(frame("rust spelled second", wing: wingName, room: roomName), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await tree() == before, "no twin node")
        #expect(UUID(uuidString: first.parentNodeId) == room, "filed under the Rust room")
        // An empty chest under the room, inserted after the captures so they
        // file on the room itself.
        try await insertNode(storage, id: chest, parent: room, name: String(repeating: "f", count: 128),
                             depth: Int64(NodeStore.chestDepth), at: 1003)
        #expect(try await nodes.activeChests(roomId: room).map(\.id) == [chest], "activeChests")
        // The second drawer's parent reference, in lowercase.
        let lowerRoom = room.uuidString.lowercased()
        _ = try await storage.rowStore.update(table: "drawers", values: ["parent_node_id": .text(lowerRoom)],
                                              where: .eq(Column(table: "drawers", name: "id"), .text(second.id)))

        // DrawerStore and Estate scoped reads over both drawers.
        #expect(try await estate.drawersIn(wing: wingName).count == 2, "drawersIn(wing:)")
        #expect(try await estate.drawersIn(wing: wingName, room: roomName).count == 2, "drawersIn(wing:room:)")
        #expect(try await estate.store.drawersIn(parentNodeId: room.uuidString).count == 2, "drawersIn(parentNodeId:) upper")
        #expect(try await estate.store.drawersIn(parentNodeId: lowerRoom).count == 2, "drawersIn(parentNodeId:) lower")
        let wings = try await estate.store.listWings().filter { $0.name == wingName }
        #expect(wings.map(\.drawerCount) == [2] && wings.map(\.roomCount) == [1], "listWings")
        #expect(try await estate.listRooms(in: wingName).map(\.drawerCount) == [2], "listRooms")
        #expect(try await estate.containers(in: wingName, room: roomName).first?.count == 2, "containers")

        // Name resolution answers under each spelling the caller supplied.
        let names = try await estate.resolveNodeNames(parentNodeIds: [lowerRoom, room.uuidString, chest.uuidString.lowercased()])
        #expect(names[lowerRoom]?.wing == wingName && names[lowerRoom]?.room == roomName, "lower key")
        #expect(names[room.uuidString]?.room == roomName, "upper key")
        #expect(names[chest.uuidString.lowercased()]?.room == roomName, "chest resolves to its room")

        // One lineage held in both spellings: the first row's uppercase, the
        // second's lowercase.
        let lineage = UUID()
        for (drawer, spelling) in [(first, lineage.uuidString), (second, lineage.uuidString.lowercased())] {
            _ = try await storage.rowStore.update(
                table: "drawers", values: ["lineageID": .text(spelling)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
        }
        #expect(try await estate.store.livingSuccessorInLineage(lineageID: lineage, excludingID: first.id) == second.id,
                "livingSuccessorInLineage")
        #expect(Set(try await estate.store.lineageChain(for: first.id)) == [first.id, second.id], "lineageChain")
        // The excluded row is excluded in every spelling: alone in its lineage,
        // a row named by the lowercase spelling of its id has no successor.
        let alone = UUID()
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["lineageID": .text(alone.uuidString)],
            where: .eq(Column(table: "drawers", name: "id"), .text(first.id)))
        #expect(try await estate.store.livingSuccessorInLineage(
            lineageID: alone, excludingID: first.id.lowercased()) == nil, "exclusion in every spelling")
    }
}
