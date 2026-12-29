// codechi:test zit
// NodeTestSkeletonTests.swift
// The tests of the NodeTestSkeleton helper (NodeTestSkeleton.swift).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

/// Verify the skeleton helper itself works and produces valid nodes.
@Suite(.scratchDirectory)
struct NodeTestSkeletonTests {

    @Test func skeletonProducesValidThreeNodeTree() async throws {
        let skel = try await NodeTestSkeleton.make()
        #expect(skel.root.depth == 0)
        #expect(skel.root.parentId == nil)
        #expect(skel.root.isActive)

        #expect(skel.wing.depth == 1)
        #expect(skel.wing.parentId == skel.root.id)
        #expect(skel.wing.lookupName == "default wing")
        #expect(skel.wing.isActive)

        #expect(skel.room.depth == 2)
        #expect(skel.room.parentId == skel.wing.id)
        #expect(skel.room.lookupName == "default room")
        #expect(skel.room.isActive)
    }

    @Test func skeletonCustomNames() async throws {
        let skel = try await NodeTestSkeleton.make(
            wingName: "Science", roomName: "Lab A")
        #expect(skel.wing.displayName == "Science")
        #expect(skel.room.displayName == "Lab A")
    }

    @Test func skeletonChildNodesCorrect() async throws {
        let skel = try await NodeTestSkeleton.make()
        let wings = try await skel.store.childNodes(parentId: skel.root.id)
        #expect(wings.count == 1)
        #expect(wings[0].id == skel.wing.id)

        let rooms = try await skel.store.childNodes(parentId: skel.wing.id)
        #expect(rooms.count == 1)
        #expect(rooms[0].id == skel.room.id)
    }
}
