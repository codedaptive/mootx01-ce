// SummariesTests+ListRooms.swift
// Tests for DrawerStore.listRooms(in:): across all wings, and filtered by one wing.

import Foundation
import Testing
@testable import LocusKit

extension SummariesTests {

    @Test("listRooms(in: nil) returns rooms across all wings")
    func listRoomsAcrossAllWings() async throws {
        let fixture = try await makeFixture()

        let root  = try await fixture.nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await fixture.nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let wingB = try await fixture.nodeStore.createNode(displayName: "wing-b", parentId: root.id, now: t(2))
        let r1a   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingA.id, now: t(3))
        let r2a   = try await fixture.nodeStore.createNode(displayName: "r2", parentId: wingA.id, now: t(4))
        let r1b   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingB.id, now: t(5))

        try await fixture.drawerStore.addDrawer(d(id: "1", parentNodeId: r1a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "2", parentNodeId: r2a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "3", parentNodeId: r1b.id.uuidString), now: TestInstant.now)

        let rooms = try await fixture.drawerStore.listRooms(in: nil)
        #expect(rooms.count == 3)
        let pairs = Set(rooms.map { "\($0.wing)/\($0.name)" })
        #expect(pairs == ["wing-a/r1", "wing-a/r2", "wing-b/r1"])
    }

    @Test("listRooms(in: wing) filters by wing")
    func listRoomsFilteredByWing() async throws {
        let fixture = try await makeFixture()

        let root  = try await fixture.nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await fixture.nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let wingB = try await fixture.nodeStore.createNode(displayName: "wing-b", parentId: root.id, now: t(2))
        let r1a   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingA.id, now: t(3))
        let r2a   = try await fixture.nodeStore.createNode(displayName: "r2", parentId: wingA.id, now: t(4))
        let r1b   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingB.id, now: t(5))

        try await fixture.drawerStore.addDrawer(d(id: "1", parentNodeId: r1a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "2", parentNodeId: r2a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "3", parentNodeId: r1b.id.uuidString), now: TestInstant.now)

        let rooms = try await fixture.drawerStore.listRooms(in: "wing-a")
        #expect(rooms.count == 2)
        #expect(Set(rooms.map(\.name)) == ["r1", "r2"])
        #expect(rooms.allSatisfy { $0.wing == "wing-a" })
    }
}
