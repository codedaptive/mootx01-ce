// RecallNeeds.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// The needs table of one technique, or the union of several: rows are
/// signals, the two uses are PROPOSE (the lane runs and supplies candidates,
/// to `depth`) and FILL (the column is measured for every pool row).
struct RecallNeeds: Equatable, Sendable {
    /// Lanes that run and propose candidates.
    var propose: Set<RecallSignal>
    /// Proposal depth per proposing lane: the lane's rank bound for the
    /// proposal membership (bm25 `RecallFetchPlan.Inputs.lexicalDepth`, the
    /// graph expansion's total cap, frontierK for the others).
    var depth: [RecallSignal: Int]
    /// Columns filled for every pool row. `locus` here is the frame scan
    /// run for a named scope under a question (it proposes nothing).
    var fill: Set<RecallSignal>
    /// How much of the pool the cross column scores.
    var crossScope: RecallCrossScope
    /// Which rows need their body read.
    var bodies: RecallBodyRows
    /// Whether the developer signal log is armed.
    var log: Bool

    /// No cell on.
    static let empty = RecallNeeds(propose: [], depth: [:], fill: [], crossScope: .off, bodies: [], log: false)

    /// The union of two tables: set union per use, the larger depth per
    /// lane, the wider cross scope, either log.
    func union(_ other: RecallNeeds) -> RecallNeeds {
        var depth = self.depth
        for (signal, d) in other.depth { depth[signal] = max(depth[signal] ?? 0, d) }
        return RecallNeeds(
            propose: propose.union(other.propose), depth: depth, fill: fill.union(other.fill),
            crossScope: max(crossScope, other.crossScope), bodies: bodies.union(other.bodies),
            log: log || other.log)
    }

    /// The cells this table needs that `cached` does not hold: the lanes and
    /// columns it lacks, a depth deeper than the cached one, a wider cross
    /// scope, body rows it lacks. Empty when `cached` covers this table.
    func minus(_ cached: RecallNeeds) -> RecallNeeds {
        var depth: [RecallSignal: Int] = [:]
        for (signal, d) in self.depth where d > (cached.depth[signal] ?? 0) { depth[signal] = d }
        return RecallNeeds(
            propose: propose.subtracting(cached.propose), depth: depth, fill: fill.subtracting(cached.fill),
            crossScope: crossScope > cached.crossScope ? crossScope : .off,
            bodies: bodies.subtracting(cached.bodies), log: log && !cached.log)
    }

    /// Whether this table needs nothing beyond `RecallNeeds.empty`.
    var isEmpty: Bool { self == .empty }
}
