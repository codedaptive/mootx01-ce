// GeniusLocusKit+applyRevisions.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Mark explicit revisions on `units` (see
    /// `ComposedRecallOperators.applyRevisions(_:supersedes:drawers:)` for
    /// the two rules). Reads: one batched active `supersedes` read with the
    /// members as targets, and one structured by-id load of the members for
    /// their lineage and lifecycle state (no body). A tombstoned member
    /// takes no part.
    func applyRevisions(_ handle: EstateHandle, units: [ComposedUnit]) async throws -> [ComposedUnit] {
        _ = try estate(for: handle)
        try requireMountedForRead(handle)
        let ids = Self.memberIDs(units)
        guard !ids.isEmpty else {
            return ComposedRecallOperators.applyRevisions(units, supersedes: [], drawers: [])
        }
        let tunnels = try await activeTunnels(in: handle, kinds: [.supersedes], touching: ids, direction: .incoming)
        let drawers = try await getDrawers(in: handle, ids: ids, hydrationLevel: .structured)
        let rows = drawers.filter { $0.tombstonedAt == nil }.map {
            ComposedRevisionRow(id: $0.id, lineage: $0.lineageID.uuidString.lowercased(), stateRaw: $0.state.rawValue)
        }
        return ComposedRecallOperators.applyRevisions(units, supersedes: tunnels, drawers: rows)
    }
}
