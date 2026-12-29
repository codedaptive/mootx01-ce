// SummariesTests+ListWings.swift
// Tests for DrawerStore.listWings(): empty store, per-wing counts, and tombstoned drawers left out.

import Foundation
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import LocusKit

extension SummariesTests {

    /// Tombstone a drawer directly via the underlying SQLite handle.
    /// `addDrawer` does not expose tombstoning at the store level, so
    /// the test fixture writes the tombstone column directly.
    private func tombstone(drawerId: String, in url: URL) throws {
        var handle: OpaquePointer?
        let flags = SQLITE_OPEN_READWRITE
        guard try SQLiteOpen.sqliteOpenV2(url.path, &handle, flags, nil) == SQLITE_OK,
              let opened = handle else {
            Issue.record("could not reopen SQLite for tombstone fixture")
            return
        }
        defer { sqlite3_close_v2(opened) }
        let sql = "UPDATE drawers SET tombstonedAt = '2026-01-01T00:00:00.000Z' WHERE id = ?"
        var stmt: OpaquePointer?
        sqlite3_prepare_v2(opened, sql, -1, &stmt, nil)
        defer { sqlite3_finalize(stmt) }
        let TRANSIENT = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        sqlite3_bind_text(stmt, 1, drawerId, -1, TRANSIENT)
        sqlite3_step(stmt)
    }

    @Test("listWings on an empty store returns an empty array")
    func listWingsEmpty() async throws {
        let fixture = try await makeFixture()
        #expect(try await fixture.drawerStore.listWings().isEmpty)
    }

    @Test("listWings counts drawers and distinct rooms per wing")
    func listWingsCounts() async throws {
        let fixture = try await makeFixture()

        // Build the node tree: root → wing-a / wing-b → rooms.
        let root  = try await fixture.nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await fixture.nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let wingB = try await fixture.nodeStore.createNode(displayName: "wing-b", parentId: root.id, now: t(2))
        let r1a   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingA.id, now: t(3))
        let r2a   = try await fixture.nodeStore.createNode(displayName: "r2", parentId: wingA.id, now: t(4))
        let r1b   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingB.id, now: t(5))

        try await fixture.drawerStore.addDrawer(d(id: "1", parentNodeId: r1a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "2", parentNodeId: r1a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "3", parentNodeId: r2a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "4", parentNodeId: r1b.id.uuidString), now: TestInstant.now)

        let wings = try await fixture.drawerStore.listWings()
        #expect(wings.count == 2)
        let a = wings.first { $0.name == "wing-a" }
        let b = wings.first { $0.name == "wing-b" }
        #expect(a?.drawerCount == 3)
        #expect(a?.roomCount == 2)
        #expect(b?.drawerCount == 1)
        #expect(b?.roomCount == 1)
    }

    @Test("listWings excludes tombstoned drawers")
    func listWingsExcludesTombstoned() async throws {
        let fixture = try await makeFixture()

        let root  = try await fixture.nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await fixture.nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let r1    = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingA.id, now: t(2))

        try await fixture.drawerStore.addDrawer(d(id: "1", parentNodeId: r1.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "2", parentNodeId: r1.id.uuidString), now: TestInstant.now)
        try tombstone(drawerId: TestStorage.tid("2"), in: fixture.url)

        let wings = try await fixture.drawerStore.listWings()
        #expect(wings.count == 1)
        #expect(wings.first?.drawerCount == 1)
    }
}
