import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("Locus inventory snapshot interpreter", .scratchDirectory)
struct InventorySnapshotInterpreterTests {
    private let rootID = UUID(uuidString: "11111111-1111-4111-8111-111111111111")!
    private let wingID = UUID(uuidString: "22222222-2222-4222-8222-222222222222")!
    private let roomID = UUID(uuidString: "33333333-3333-4333-8333-333333333333")!
    private let drawerID = UUID(uuidString: "44444444-4444-4444-8444-444444444444")!

    @Test("strictly decodes complete rows and preserves root-to-room ancestry")
    func decodesValidInventory() throws {
        let snapshot = InventorySnapshot(
            drawers: [drawer(parent: roomID)],
            nodes: [
                node(id: rootID, parent: nil, name: "Estate", depth: 0),
                node(id: wingID, parent: rootID, name: "Memory", depth: 1),
                node(id: roomID, parent: wingID, name: "Inbox", depth: 2),
            ]
        )
        let decoded = try LocusInventorySnapshotInterpreter.decode(snapshot)
        #expect(decoded.drawers.count == 1)
        #expect(decoded.drawers[0].drawer.id == drawerID.uuidString.lowercased())
        #expect(decoded.drawers[0].ancestry.map(\.id) == [rootID, wingID, roomID])
    }

    @Test("an unset (empty) lineage decodes to the drawer's own row key on every snapshot")
    func emptyLineageDecodesToTheRowKey() throws {
        let snapshot = InventorySnapshot(
            drawers: [drawer(parent: roomID)],
            nodes: [
                node(id: rootID, parent: nil, name: "Estate", depth: 0),
                node(id: wingID, parent: rootID, name: "Memory", depth: 1),
                node(id: roomID, parent: wingID, name: "Inbox", depth: 2),
            ]
        )
        let first = try LocusInventorySnapshotInterpreter.decode(snapshot)
        let second = try LocusInventorySnapshotInterpreter.decode(snapshot)
        #expect(first.drawers[0].drawer.lineageID == drawerID, "the drawer's own id, a UUID, is its row key")
        #expect(first.drawers[0].drawer.lineageID == second.drawers[0].drawer.lineageID, "the same on every snapshot")
    }

    @Test("a drawer in a chest reports root, wing, room ancestry; chests stay internal (ADR-026)")
    func decodesChestParentToItsRoom() throws {
        let chestID = UUID(uuidString: "55555555-5555-4555-8555-555555555555")!
        let snapshot = InventorySnapshot(
            drawers: [drawer(parent: chestID)],
            nodes: [
                node(id: rootID, parent: nil, name: "Estate", depth: 0),
                node(id: wingID, parent: rootID, name: "Memory", depth: 1),
                node(id: roomID, parent: wingID, name: "Inbox", depth: 2),
                node(id: chestID, parent: roomID, name: String(repeating: "0", count: 128), depth: 3),
            ]
        )
        let decoded = try LocusInventorySnapshotInterpreter.decode(snapshot)
        #expect(decoded.drawers[0].ancestry.map(\.id) == [rootID, wingID, roomID])
    }

    @Test("decodes node UUID text returned by the SQLite inventory snapshot")
    func decodesSQLiteNodeUUIDText() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: LocusKitSchema.schema)
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: Date(timeIntervalSince1970: 1))
        let wing = try await nodes.createNode(displayName: "Memory", parentId: root.id, now: Date(timeIntervalSince1970: 2))
        _ = try await nodes.createNode(displayName: "Inbox", parentId: wing.id, now: Date(timeIntervalSince1970: 3))

        let snapshot = try await storage.captureInventorySnapshot()
        #expect(snapshot.nodes.count == 3)
        #expect(snapshot.nodes.allSatisfy {
            if case .text = $0["id"] { return true }
            return false
        })
        #expect(try LocusInventorySnapshotInterpreter.decode(snapshot).drawers.isEmpty)
        await storage.close()
    }

    @Test("rejects corrupt rows instead of omitting them")
    func rejectsCorruptDrawer() {
        var values = drawer(parent: roomID).values
        values["adjectiveBitmap"] = .int(0)
        let snapshot = InventorySnapshot(
            drawers: [.init(values: values)],
            nodes: validNodes()
        )
        #expect(throws: LocusInventorySnapshotError.self) {
            try LocusInventorySnapshotInterpreter.decode(snapshot)
        }
    }

    @Test("rejects reserved drawer state and sensitivity raws without a partial snapshot")
    func rejectsReservedDrawerAdjectiveBitmapValues() {
        for bitmap in [Int64(4), Int64(1) << 6] {
            var invalid = drawer(parent: roomID).values
            invalid["id"] = .text("55555555-5555-4555-8555-555555555555")
            invalid["adjectiveBitmap"] = .bitmap(bitmap)
            let snapshot = InventorySnapshot(
                drawers: [drawer(parent: roomID), .init(values: invalid)],
                nodes: validNodes()
            )
            #expect(throws: LocusInventorySnapshotError.self) {
                try LocusInventorySnapshotInterpreter.decode(snapshot)
            }
        }
    }

    @Test("rejects a drawer whose parent is not a room")
    func rejectsInvalidAncestry() {
        let snapshot = InventorySnapshot(drawers: [drawer(parent: wingID)], nodes: validNodes())
        #expect(throws: LocusInventorySnapshotError.self) {
            try LocusInventorySnapshotInterpreter.decode(snapshot)
        }
    }

    @Test("accepts omitted optional fields but rejects a present wrong optional type")
    func handlesSparseOptionalFieldsStrictly() throws {
        // eventTime is not optional: the schema makes it NOT NULL and the decoder requires it.
        let optionalDrawerColumns = [
            "sourceFile", "chunkIndex", "tombstonedAt", "removedByBatch",
            "udcFacets", "wikidataQID", "wikidataQidsSecondary", "ext", "keyID",
            "content_hash", "content_fingerprint", "ssc_facts", "subject",
            "subject_pipeline_version", "subject_at",
        ]
        let optionalNodeColumns = ["parent_id", "tombstoned_hlc", "tombstoned_at", "merkle_root", "ext"]
        let sparseNodes = validNodes().enumerated().map { index, row -> StorageRow in
            var values = row.values
            for column in optionalNodeColumns where index == 0 || column != "parent_id" {
                values.removeValue(forKey: column)
            }
            return .init(values: values)
        }
        var sparseDrawer = drawer(parent: roomID).values
        for column in optionalDrawerColumns { sparseDrawer.removeValue(forKey: column) }
        #expect(try LocusInventorySnapshotInterpreter.decode(
            .init(drawers: [.init(values: sparseDrawer)], nodes: sparseNodes)
        ).drawers.count == 1)

        var malformedNodes = sparseNodes
        var malformedRoot = malformedNodes[0].values
        malformedRoot["tombstoned_hlc"] = .text("not-an-hlc")
        malformedNodes[0] = .init(values: malformedRoot)
        #expect(throws: LocusInventorySnapshotError.self) {
            try LocusInventorySnapshotInterpreter.decode(
                .init(drawers: [.init(values: sparseDrawer)], nodes: malformedNodes)
            )
        }
    }

    @Test("snapshot required date cells")
    func requiredDateCells() {
        let date = Date(timeIntervalSince1970: 1_767_323_045.678)
        let rows: [(String, TypedValue?, Bool)] = [
            ("timestamp", .timestamp(date), true),
            ("iso", .text("2026-01-02T03:04:05.678Z"), true),
            ("empty", .text(""), false),
            ("nonIso", .text("not-a-date"), false),
            ("null", .null, false),
            ("absent", nil, false),
        ]
        for column in ["filedAt", "eventTime"] {
            for (name, cell, succeeds) in rows {
                var values = drawer(parent: roomID).values
                values[column] = cell
                let result = Result {
                    try LocusInventorySnapshotInterpreter.decode(.init(drawers: [.init(values: values)], nodes: validNodes()))
                }
                switch result {
                case .success(let snapshot):
                    let decoded = snapshot.drawers.first?.drawer
                    let value = column == "filedAt" ? decoded?.filedAt : decoded?.eventTime
                    #expect(succeeds && value.map { ($0.timeIntervalSince1970 * 1000).rounded() } == 1_767_323_045_678, "\(column) \(name)")
                case .failure(let error):
                    #expect(!succeeds && error is LocusInventorySnapshotError, "\(column) \(name): \(error)")
                }
            }
        }
    }

    @Test("snapshot optional date cells")
    func optionalDateCells() {
        let date = Date(timeIntervalSince1970: 1_767_323_045.678)
        let rows: [(String, TypedValue?, Double?)] = [
            ("absent", nil, nil),
            ("null", .null, nil),
            ("timestamp", .timestamp(date), 1_767_323_045_678),
            ("iso", .text("2026-01-02T03:04:05.678Z"), 1_767_323_045_678),
            ("empty", .text(""), nil),
            ("nonIso", .text("not-a-date"), nil),
        ]
        for column in ["tombstonedAt", "tombstoned_at"] {
            for (name, cell, expected) in rows {
                var drawerValues = drawer(parent: roomID).values
                var nodes = validNodes()
                if column == "tombstonedAt" {
                    drawerValues[column] = cell
                } else {
                    drawerValues["tombstonedAt"] = .timestamp(date)
                    var room = nodes[2].values
                    room[column] = cell
                    room["lifecycle"] = .int(expected == nil ? 0 : 1)
                    room["tombstoned_hlc"] = expected == nil ? .null : .hlc(.zero)
                    nodes[2] = .init(values: room)
                }
                let result = Result {
                    try LocusInventorySnapshotInterpreter.decode(.init(drawers: [.init(values: drawerValues)], nodes: nodes))
                }
                switch result {
                case .success(let snapshot):
                    guard let decoded = snapshot.drawers.first, decoded.ancestry.count == 3 else {
                        #expect(Bool(false), "\(column) \(name): missing drawer or ancestry")
                        continue
                    }
                    let value = column == "tombstonedAt" ? decoded.drawer.tombstonedAt : decoded.ancestry[2].tombstonedAt
                    #expect(value.map { ($0.timeIntervalSince1970 * 1000).rounded() } == expected, "\(column) \(name)")
                case .failure(let error):
                    #expect(Bool(false), "\(column) \(name): \(error)")
                }
            }
        }
    }

    private func validNodes() -> [StorageRow] {
        [
            node(id: rootID, parent: nil, name: "Estate", depth: 0),
            node(id: wingID, parent: rootID, name: "Memory", depth: 1),
            node(id: roomID, parent: wingID, name: "Inbox", depth: 2),
        ]
    }

    private func node(id: UUID, parent: UUID?, name: String, depth: Int) -> StorageRow {
        .init(values: [
            "id": .uuid(id),
            "parent_id": parent.map { .uuid($0) } ?? .null,
            "display_name": .text(name),
            "lookup_name": .text(Node.normalizeLookupName(name)),
            "depth": .int(Int64(depth)),
            "lifecycle": .int(0),
            "created_hlc": .hlc(.zero),
            "tombstoned_hlc": .null,
            "tombstoned_at": .null,
            "merkle_root": .null,
            "created_at": .timestamp(Date(timeIntervalSince1970: 1)),
            "updated_at": .timestamp(Date(timeIntervalSince1970: 1)),
            "ext": .null,
        ])
    }

    private func drawer(parent: UUID) -> StorageRow {
        .init(values: [
            "id": .text(drawerID.uuidString.lowercased()),
            "content": .text("record"),
            "parent_node_id": .text(parent.uuidString.lowercased()),
            "sourceFile": .null,
            "chunkIndex": .null,
            "addedBy": .text("test"),
            "filedAt": .timestamp(Date(timeIntervalSince1970: 1)),
            "eventTime": .timestamp(Date(timeIntervalSince1970: 1)),
            "embeddingModelID": .text("test-model"),
            "tombstonedAt": .null,
            "removedByBatch": .null,
            "provenance": .bitmap(0),
            "adjectiveBitmap": .bitmap(0),
            "operationalBitmap": .bitmap(0),
            "lineageID": .text(""),
            "udcCode": .text("004"),
            "udcFacets": .null,
            "wikidataQID": .null,
            "wikidataQidsSecondary": .null,
            "ext": .null,
            "keyID": .null,
            "content_hash": .null,
            "content_fingerprint": .null,
            "ssc_facts": .null,
            "subject": .null,
            "subject_pipeline_version": .null,
            "subject_at": .null,
        ])
    }
}
