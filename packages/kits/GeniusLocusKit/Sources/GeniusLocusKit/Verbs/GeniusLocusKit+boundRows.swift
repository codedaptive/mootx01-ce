// GeniusLocusKit+boundRows.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// The rows of `ids` the filter admits, as `ComposedRow`s, in the order
    /// of `ids` (a repeated id is read once). One frame-aware by-id load at
    /// `.structured` (`getDrawers(in:ids:matchingFrame:hydrationLevel:)`,
    /// no body read) with the frame `[filter]`, so the evaluator's defaults
    /// apply as on every recall (currently-believed rows, the default
    /// sensitivity ceiling); then one node-name read for the rows' wings and
    /// rooms. An `as_of` bound arrives as `Filter.eventBefore` inside
    /// `filter`. For any `ids`, empty included, a handle not in the registry
    /// throws `estateNotOpen` and a quiesced or draining estate throws
    /// `estateQuiesced`, before anything is read.
    func boundRows(_ handle: EstateHandle, ids: [String], filter: Filter) async throws -> [ComposedRow] {
        _ = try estate(for: handle)
        try requireMountedForRead(handle)
        var seen: Set<String> = []
        let ids = ids.filter { seen.insert($0.lowercased()).inserted }
        guard !ids.isEmpty else { return [] }
        // CorpusKit tombstones drop here, before the row load: a chain walk can
        // reach a tombstoned drawer, and every ComposedRecall column scores these rows.
        let live = try await liveContentFilter(for: handle).live(ids)
        guard !live.isEmpty else { return [] }
        let loaded = try await getDrawers(
            in: handle, ids: live,
            matchingFrame: RecallFrame(filterChain: [filter], hydrationLevel: .structured),
            hydrationLevel: .structured)
        let parents = Array(Set(loaded.admissible.map(\.parentNodeId))).sorted()
        let names = parents.isEmpty ? [:] : try await resolveNodeNames(handle, parentNodeIds: parents)
        var byID: [String: Drawer] = [:]
        for drawer in loaded.admissible { byID[drawer.id.lowercased()] = drawer }
        return live.compactMap { id in
            guard let drawer = byID[id.lowercased()] else { return nil }
            let placement = names[drawer.parentNodeId] ?? (wing: "", room: "")
            return ComposedRow(id: drawer.id, eventTime: drawer.eventTime,
                               wing: placement.wing, room: placement.room)
        }
    }
}
