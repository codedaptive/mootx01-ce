import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - associate

    /// Create an association between two rows in the estate.
    ///
    /// Validates both endpoints, looks up both drawers, derives spatial
    /// coordinates and `latticeAnchor` from endpoint A (the source), sets
    /// state to `.active` (associations are born active, not pending), and
    /// calls `DrawerStore.addAssociation`. Per cookbook §10.8.
    ///
    /// - Parameters:
    ///   - frame: associate slots. `frame.a` and `frame.b` must be non-empty
    ///     and identify existing drawers; throws `LocusKitError.drawerNotFound`
    ///     on any missing endpoint.
    ///   - now: deterministic write timestamp.
    /// - Returns: the stored `Association` with its generated id and bitmaps set.
    func associate(_ frame: AssociateFrame, now: Date) async throws -> Association {
        guard !frame.a.isEmpty else {
            throw LocusKitError.invalidContent("associate endpoint a must not be empty")
        }
        guard !frame.b.isEmpty else {
            throw LocusKitError.invalidContent("associate endpoint b must not be empty")
        }
        guard let drawerA = try await store.getDrawer(id: frame.a) else {
            throw LocusKitError.drawerNotFound(id: frame.a)
        }
        guard let drawerB = try await store.getDrawer(id: frame.b) else {
            throw LocusKitError.drawerNotFound(id: frame.b)
        }

        // Resolve wing/room display names from the node tree for the association
        // endpoints. wing/room are stored as node display names; the drawer's
        // parentNodeId references the room node.
        let endpointNodeNames = try await store.resolveNodeNames(
            parentNodeIds: [drawerA.parentNodeId, drawerB.parentNodeId])
        let namesA = endpointNodeNames[drawerA.parentNodeId] ?? (wing: "", room: "")
        let namesB = endpointNodeNames[drawerB.parentNodeId] ?? (wing: "", room: "")

        // Association label derives from endpoint A's room and endpoint B's room —
        // a human-readable summary of what is being connected.
        let label = "\(namesA.room)→\(namesB.room)"

        // Adjective bitmap: state .active is the zero baseline (raw value 0),
        // so adjectiveBitmap = 0. Associations are born active, not pending.
        // (Cookbook §10.8: "associations are born active.")

        // LatticeAnchor derives from endpoint A (the source drawer), which is
        // the conventional anchor point for a directed association.
        let latticeAnchor = LatticeAnchor(
            udcCode: drawerA.udcCode,
            udcFacets: drawerA.udcFacets,
            wikidataQID: drawerA.wikidataQID,
            wikidataQidsSecondary: drawerA.wikidataQidsSecondary
        )

        let association = Association(
            id: UUID().uuidString,
            sourceWing: namesA.wing,
            sourceRoom: namesA.room,
            sourceDrawerId: drawerA.id,
            targetWing: namesB.wing,
            targetRoom: namesB.room,
            targetDrawerId: drawerB.id,
            label: label,
            latticeAnchor: latticeAnchor,
            addedBy: "associate",
            filedAt: now
        )
        try await store.addAssociation(association)
        return association
    }
}
