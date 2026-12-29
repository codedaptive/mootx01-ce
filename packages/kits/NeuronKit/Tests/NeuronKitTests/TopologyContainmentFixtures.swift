// TopologyContainmentFixtures.swift
//
// Tree nodes, drawers and the chest-split row type that TopologyContainmentTests builds its cases from.

import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

let containmentNow = Date(timeIntervalSince1970: 1_750_000_000)

func treeNode(_ id: String, parent: String, _ kind: EstateTreeNodeKind, live: Int = 0,
                      hidden: Bool = false, name: String? = nil) -> EstateTreeNode {
    let depth: Int = switch kind { case .wing: 1; case .room: 2; case .chest: 3 }
    return EstateTreeNode(id: id, parentId: parent, depth: depth, kind: kind, liveDrawerCount: live,
                          isHidden: hidden, displayName: name, directDrawers: nil)
}

func containmentDrawer(_ id: String, parent: String, tombstoned: Bool = false) -> Drawer {
    Drawer(id: id, content: id, parentNodeId: parent, addedBy: "test", filedAt: containmentNow,
           embeddingModelID: "none", adjectiveBitmap: tombstoned ? 33 : 0, udcCode: "000")
}

/// A chest of `first` drawers (inserted in descending id order) beside a chest of one drawer, both in room "r".
struct SplitRow: Sendable, CustomTestStringConvertible {
    let first: Int
    let groups: [TopologySnapshotChestGroup]
    var testDescription: String { "\(first) drawers" }
}
