// IDBindingTests.swift
//
// LocusKit ids bind as the text their TEXT columns store, and an id lookup
// matches both stored spellings (LOCUSKIT_SPEC § ID binding). On SQLite the
// text bind writes the same bytes as a `.uuid` bind, so rows written through
// `.uuid` still read back through every NodeStore and DrawerStore lookup. A
// node tree with lowercase TEXT ids is found by every lookup and is not
// duplicated by a capture. The PostgreSQL side is PostgreSQLScopedReadTests.

import Foundation
import SQLite3
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

@Suite("LocusKit id binding", .serialized, .scratchDirectory)
struct IDBindingTests {

    @Test func idTextIsTheUppercaseUUIDString() {
        let id = UUID(uuidString: "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d")!
        #expect(TypedValue.idText(id) == .text("0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"))
        #expect(TypedValue.idText(id) == .text(id.uuidString))
    }

    /// A node row written through the `.uuid` bind: `id` and `parent_id` are
    /// UUID values.
    private func insertUUIDBoundNode(
        _ storage: any Storage, id: UUID, parent: UUID, name: String, depth: Int64, at second: Double
    ) async throws {
        let now = Date(timeIntervalSince1970: second)
        var clock = HLCGenerator(nodeID: 0)
        let created = try clock.send(now: EpochMillis.from(now))
        _ = try await storage.rowStore.insert(table: "nodes", values: [
            "id": .uuid(id),
            "parent_id": .uuid(parent),
            "display_name": .text(name),
            "lookup_name": .text(Node.normalizeLookupName(name)),
            "depth": .int(depth),
            "lifecycle": .int(0),
            "created_hlc": .hlc(created),
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now),
        ])
    }

    /// `(id, parent_id, typeof(id), typeof(parent_id))` for every node row,
    /// read with raw SQLite so the stored bytes, not a decoded value, are
    /// compared.
    private func rawNodes(_ url: URL) -> [String: (String, String, String, String)] {
        var db: OpaquePointer?
        let rc: Int32
        do {
            rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        } catch {
            Issue.record(error)
            return [:]
        }
        guard rc == SQLITE_OK else {
            Issue.record("SQLiteOpen.sqliteOpenV2 open failed")
            return [:]
        }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        let sql = "SELECT id, coalesce(parent_id, ''), typeof(id), typeof(parent_id), display_name FROM nodes"
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
            Issue.record("prepare failed")
            return [:]
        }
        defer { sqlite3_finalize(stmt) }
        var out: [String: (String, String, String, String)] = [:]
        while sqlite3_step(stmt) == SQLITE_ROW {
            func col(_ i: Int32) -> String { String(cString: sqlite3_column_text(stmt, i)) }
            out[col(4)] = (col(0), col(1), col(2), col(3))
        }
        return out
    }

    @Test func sqliteNodeRowsWrittenAsUUIDReadAndNewRowsMatchTheirBytes() async throws {
        let url = TestStorage.tempURL()
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: LocusKitSchema.schema)
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: Date(timeIntervalSince1970: 1000))

        // A wing and room written through the `.uuid` bind.
        let oldWing = UUID(), oldRoom = UUID()
        try await insertUUIDBoundNode(storage, id: oldWing, parent: root.id, name: "Old Wing", depth: 1, at: 1001)
        try await insertUUIDBoundNode(storage, id: oldRoom, parent: oldWing, name: "Old Room", depth: 2, at: 1002)

        // A wing and room written through the text bind.
        let newWing = try await nodes.createNode(displayName: "New Wing", parentId: root.id, now: Date(timeIntervalSince1970: 1003))
        let newRoom = try await nodes.createNode(displayName: "New Room", parentId: newWing.id, now: Date(timeIntervalSince1970: 1004))

        // Same storage class and the same bytes: the uppercase text.
        let raw = rawNodes(url)
        for (name, id, parent) in [("Old Wing", oldWing, root.id), ("Old Room", oldRoom, oldWing),
                                   ("New Wing", newWing.id, root.id), ("New Room", newRoom.id, newWing.id)] {
            let row = try #require(raw[name])
            #expect(row.0 == id.uuidString, "\(name) id bytes")
            #expect(row.1 == parent.uuidString, "\(name) parent_id bytes")
            #expect(row.2 == "text" && row.3 == "text", "\(name) storage class")
        }
        #expect(raw["Estate"]?.0 == root.id.uuidString && raw["Estate"]?.2 == "text")

        // The `.uuid`-bound rows read through every id lookup.
        #expect(try await nodes.getNode(id: oldRoom)?.parentId == oldWing)
        #expect(try await nodes.childNodes(parentId: oldWing).map(\.id) == [oldRoom])
        // Resolution finds the existing room rather than creating a twin.
        let resolved = try await nodes.createNode(displayName: "old room", parentId: oldWing, now: Date(timeIntervalSince1970: 1005))
        #expect(resolved.id == oldRoom)
        #expect(try await nodes.childNodes(parentId: oldWing).count == 1)

        // DrawerStore's node-name resolution reads both generations.
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let names = try await store.resolveNodeNames(parentNodeIds: [oldRoom.uuidString, newRoom.id.uuidString])
        #expect(names[oldRoom.uuidString]?.wing == "Old Wing")
        #expect(names[oldRoom.uuidString]?.room == "Old Room")
        #expect(names[newRoom.id.uuidString]?.wing == "New Wing")
        #expect(names[newRoom.id.uuidString]?.room == "New Room")
    }

    @Test func lookupHelpersAskForEverySpelling() {
        let lower = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
        let upper = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"
        let id = UUID(uuidString: lower)!
        #expect(LocusID.spellings(id) == [upper, lower])
        #expect(LocusID.spellings(lower) == [lower, upper])
        #expect(LocusID.spellings(upper) == [upper, lower])
        let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"
        #expect(LocusID.spellings(mixed) == [mixed, upper, lower])
        #expect(LocusID.spellings("Room-A") == ["Room-A"])
        #expect(LocusID.spellings("0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d") == ["0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d"])
        // A UUID followed by a NUL is not an id, though `UUID(uuidString:)`
        // alone accepts it.
        for tail in ["\u{0}", "\u{0}junk"] {
            let text = lower + tail
            #expect(LocusID.spellings(text) == [text])
            #expect(LocusID.key(text) == text)
        }
        let digits = UUID(uuidString: "00000000-0000-4000-8000-000000000001")!
        #expect(LocusID.spellings(digits) == ["00000000-0000-4000-8000-000000000001"])
        #expect(LocusID.spellings([lower, upper, "x"]) == [lower, upper, "x"])
        #expect(LocusID.key(lower) == upper && LocusID.key("Room-A") == "Room-A")
        let col = Column(table: "nodes", name: "id")
        let both: [TypedValue] = [.text(upper), .text(lower)]
        guard case .in(let c1, let v1) = StoragePredicate.idEq(col, id),
              case .in(_, let v2) = StoragePredicate.idEq(col, upper),
              case .in(_, let v3) = StoragePredicate.idIn(col, [id]) else {
            Issue.record("idEq / idIn are not text in-lists")
            return
        }
        #expect(c1.name == "id" && v1 == both && v2 == both && v3 == both)
    }

    @Test func aRustSpelledNodeTreeIsFoundBySwiftLookupsOnSQLite() async throws {
        let url = TestStorage.tempURL()
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }
        let storage = TestStorage.sqlite(url)
        try await RustSpelledTree.verify(storage)
    }
}
