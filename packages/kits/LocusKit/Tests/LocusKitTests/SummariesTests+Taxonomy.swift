// SummariesTests+Taxonomy.swift
// Tests for DrawerStore.taxonomy(): it mirrors listWings().

import Foundation
import Testing
@testable import LocusKit

extension SummariesTests {

    @Test("taxonomy mirrors listWings output")
    func taxonomyMirrorsListWings() async throws {
        let fixture = try await makeFixture()

        let root  = try await fixture.nodeStore.createRoot(displayName: "Estate", now: t(0))
        let wingA = try await fixture.nodeStore.createNode(displayName: "wing-a", parentId: root.id, now: t(1))
        let wingB = try await fixture.nodeStore.createNode(displayName: "wing-b", parentId: root.id, now: t(2))
        let r1a   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingA.id, now: t(3))
        let r1b   = try await fixture.nodeStore.createNode(displayName: "r1", parentId: wingB.id, now: t(4))

        try await fixture.drawerStore.addDrawer(d(id: "1", parentNodeId: r1a.id.uuidString), now: TestInstant.now)
        try await fixture.drawerStore.addDrawer(d(id: "2", parentNodeId: r1b.id.uuidString), now: TestInstant.now)

        let taxonomy = try await fixture.drawerStore.taxonomy()
        let wings = try await fixture.drawerStore.listWings()
        #expect(taxonomy == wings)
    }
}
