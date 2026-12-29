// RecallRoomDisplayNameTests+ScriptedEstate.swift
//
// The scripted estate for the RecallRoomDisplayName recipe tests: its drawers,
// the rooms its nodes resolve to, the orphans' unknown node, and the scripted
// GeniusLocusKit reads (RecipeEstateReadsFake) over them.

import Foundation
import GeniusLocusKit
@testable import CognitionKit
import CognitionKitTestSupport

extension RecallRoomDisplayNameTests {

    // MARK: - Scripted estate

    /// The rooms the scripted estate's nodes resolve to. The orphans' node is
    /// absent.
    private static let rooms = ["node-ledger": "ledger", "node-hall": "hall"]

    /// A parent node id no node carries.
    private static let orphanNodeID = "00000000-0000-4000-8000-0000000000FF"

    private static let orphanContent = "Detached note with no filed location."

    /// Drawer ids are uppercase UUID text: ConnectedRecall's walk keys rows by
    /// `UUID`, and fixed ids keep the walk's FNV seeds fixed.
    static let anchor = makeTestDrawer(
        id: "00000000-0000-4000-8000-00000000000A", content: anchorContent,
        parentNodeId: "node-ledger", filedAt: seedTime)
    static let bridge = makeTestDrawer(
        id: "00000000-0000-4000-8000-00000000000B", content: bridgeContent,
        parentNodeId: "node-hall", filedAt: seedTime.addingTimeInterval(1))
    static let orphan = makeTestDrawer(
        id: "00000000-0000-4000-8000-00000000000D", content: orphanContent,
        parentNodeId: orphanNodeID, filedAt: seedTime.addingTimeInterval(2))

    private static let orphanHitContent =
        "Detached quarterly reconciliation ledger note with no filed location."

    /// An indexed drawer whose parent node is unknown. It matches the query,
    /// so it is a recall hit beside the anchor.
    static let orphanHit = makeTestDrawer(
        id: "00000000-0000-4000-8000-00000000000E", content: orphanHitContent,
        parentNodeId: orphanNodeID, filedAt: seedTime.addingTimeInterval(1))

    /// Reads for an estate holding `rows` indexed in BM25 and vectors: GLK's
    /// scored recall is `fakeUnionBestResult`, the estate holds no provisioned
    /// tuning, `hydrate` returns the bodies of the ids asked, and room names
    /// resolve through `rooms`.
    func estateReads(_ rows: [Drawer]) async -> RecipeEstateReadsFake {
        let reads = RecipeEstateReadsFake()
        await reads.scriptRecallRequest { _, request in
            fakeUnionBestResult(rows, request, scoring: .indexed)
        }
        await reads.scriptProvisionedRecallTuning { _ in .default }
        await reads.scriptHydrate { _, ids in
            Dictionary(uniqueKeysWithValues: rows.filter { ids.contains($0.id) }.map { ($0.id, $0.content) })
        }
        await scriptRoomNames(reads, rooms: Self.rooms, wing: Self.wing)
        return reads
    }
}
