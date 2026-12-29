import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - reanchor

    /// Move a drawer's lattice anchor or its room within the estate
    /// addressed by `handle`. At least one of `toRoom` or `toLattice`
    /// must be present; an empty reanchor raises `VerbError.emptyReanchor`
    /// at the GLK boundary before dispatch.
    ///
    /// Per §11.18, when the move changes room membership (`toRoom` and/or
    /// `toWing` supplied), both the container the drawer LEAVES and the one
    /// it JOINS are marked dirty for the incremental anomaly sweep
    /// (ADR-026: the unit is the container, a chest or the room itself).
    /// This is the only point the outgoing container is knowable at all —
    /// the audit trail records no history of a drawer's prior parent — so a
    /// container whose cohesion peer set just shrank would otherwise never
    /// be rescored.
    ///
    /// - Parameter now: the caller's instant (SPEC I-8). The move's audit
    ///   row, its derived-source fold and both sweep markers carry it.
    func reanchor(_ handle: EstateHandle, _ frame: ReanchorFrame, now: Date) async throws {
        try requireMounted(handle, verb: "reanchor")
        guard frame.toRoom != nil || frame.toWing != nil || frame.toLattice != nil else {
            throw VerbError.emptyReanchor(rowID: frame.rowID)
        }
        let estate = try estate(for: handle)
        let movesRoom = frame.toRoom != nil || frame.toWing != nil
        let previous = try await estate.drawerById(rowID: frame.rowID)
        // Captured before the move: the only moment the drawer's OUTGOING
        // container is readable, since the row itself keeps no prior value.
        var priorContainer: AnomalyContainer?
        if movesRoom, let drawer = try? await estate.getDrawers(ids: [frame.rowID]).first,
           let name = try? await resolveNodeNames(
               handle, parentNodeIds: [drawer.parentNodeId])[drawer.parentNodeId] {
            priorContainer = AnomalyContainer(nodeId: drawer.parentNodeId, wing: name.wing, room: name.room)
        }
        do {
            try await estate.reanchor(
                rowID: frame.rowID,
                toRoom: frame.toRoom,
                toWing: frame.toWing,
                toLattice: frame.toLattice,
                now: now
            )
        } catch {
            throw remap(verb: "reanchor", estateID: handle.estateUUID.uuidString, error: error)
        }
        let current = try await estate.drawerById(rowID: frame.rowID)
        try await foldDerivedSourceMutation(handle, previous: previous, current: current, now: now)
        guard movesRoom else { return }
        // Best-effort: a checkpoint-write failure must never fail the move
        // that already committed — the container is simply picked up on the
        // next audit-fold pass (a rescore skipped a cycle late, not skipped
        // forever) rather than the reanchor itself throwing after the fact.
        // The unit is the container the drawer left and the one it joined
        // (ADR-026): its peers in both changed.
        if let drawer = try? await estate.getDrawers(ids: [frame.rowID]).first,
           let newName = try? await resolveNodeNames(
               handle, parentNodeIds: [drawer.parentNodeId])[drawer.parentNodeId] {
            try? await markAnomalySweepContainerDirty(
                AnomalyContainer(nodeId: drawer.parentNodeId, wing: newName.wing, room: newName.room),
                for: handle, now: now)
        }
        if let priorContainer {
            try? await markAnomalySweepContainerDirty(priorContainer, for: handle, now: now)
        }
    }
}
