// ComposedRecall.swift
//
// The composed-recall executor (`moot_recall_composed`,
// DECISION_REVISION_TRACE_RECALL_2026-10-10 § 4): one recipe whose configuration names
// the operators that fill each slot and how each works. No presets: the
// caller fills every slot.
//
//   GATHER    each source returns a set of memory ids: `search` runs an
//             existing recall door as a GLK recall; `chain` walks tunnels of
//             the named kinds out of anchor memories (`chainWalk`). The sets
//             combine by union, intersection, or feed (each source scoped to
//             the previous set through `Filter.idIn`). Gather never ranks.
//   BOUND     `boundRows`: the gathered ids the caller's filter admits
//             (lifecycle and the `as_of` bound), with time and placement.
//   SEQUENCE  `order` oldest first (by event time or chain position), `split`
//             into units, `orderUnits` by first or last time.
//   SELECT    one `scoreUnits*` read per requested signal (one column each,
//             never fused), `threshold` (membership only, order unchanged),
//             `applyRevisions` when asked, `pick`.
//   RETURN    `hydrateUnits`: the picked units' bodies, whole and in member
//             order, within the per-unit budget. The only body read.
//
// Layer discipline (COGNITIONKIT_SPEC § 7 B-1/B-2): this recipe sequences
// GeniusLocusKit verbs and the GLK pure operators and does set algebra on id
// lists (union, intersection, scoping). Every scoring, thresholding,
// ordering and picking computation is GLK's. Read-only (B-6). A configuration
// that names no gather source, a source with nothing to walk or search, a
// threshold on a column `select.score` does not request, or a non-positive
// count is refused with `RecipeError.invalidConfiguration` before any read,
// never defaulted.
//
// The configuration arrives as JSON (`ComposedRecallConfig`): the GLK parameter
// enums' Codable shape, a `TunnelKind` as its raw integer, and a
// `TunnelReadDirection` as its raw string. The caller (the ARIA door) builds the
// filter and the `as_of` instant and passes them beside it in
// `ComposedRecallRequest`.

import Foundation
import GeniusLocusKit
import LocusKit

// MARK: - Recipe

/// The composed-recall executor. See the file comment for the slots.
public struct ComposedRecall: Recipe {
    public typealias Input = ComposedRecallRequest
    public typealias Output = ComposedRecallResult

    public init() {}

    public let name = "recall_composed"
    public let version = "1.0.0"
    public let description =
        "Composed recall: gather memory sets (recall doors, tunnel chain walks), bound them by the filter, order and split them into units, score each unit per signal, keep units by threshold, apply explicit revisions, pick latest, trace or change, and return the picked units' bodies within a per-unit budget."

    /// Sequences GLK verbs only; no NeuronKit reasoning capability.
    public let requiredCapabilities: [NeuronKitCapability] = []

    /// Run one composed recall.
    ///
    /// - Throws: `RecipeError.invalidConfiguration` for a refused
    ///   configuration (before any read, or at the threshold when a requested
    ///   column's source is not registered); any GLK error unchanged.
    public func run(input: ComposedRecallRequest, estate: EstateHandle, kit: GeniusLocusKit)
        async throws -> ComposedRecallResult
    {
        let config = input.config
        try Self.validate(config, asOf: input.asOf)

        // GATHER: one id list per source, combined by set algebra only.
        var gathered: [String]? = nil
        for source in config.gather {
            let scope = config.combine == .feed ? gathered : nil
            let ids = try await Self.gatherIDs(source, scope: scope, request: input, estate: estate, kit: kit)
            guard let previous = gathered else {
                gathered = ids
                continue
            }
            switch config.combine {
            case .union: gathered = Self.union(previous, ids)
            case .intersect: gathered = Self.intersection(previous, ids)
            case .feed: gathered = ids
            }
        }
        let ids = gathered ?? []

        // BOUND and SEQUENCE.
        let rows = try await kit.boundRows(estate, ids: ids, filter: input.filter)
        let tunnelKinds = Self.sequenceTunnelKinds(config.sequence)
        let tunnels = tunnelKinds.isEmpty
            ? []
            : try await kit.tunnelsAmong(estate, ids: rows.map(\.id), kinds: tunnelKinds)
        let ordered = ComposedRecallOperators.order(
            rows, key: config.sequence.key, tunnels: tunnels, newestFirst: false)
        let split = ComposedRecallOperators.split(ordered, rule: config.sequence.split, tunnels: tunnels)
        var units = ComposedRecallOperators.orderUnits(
            split, by: config.sequence.unitOrder, newestFirst: config.sequence.newestFirst)

        // SELECT: one column per requested signal, then membership, revisions, pick.
        var absent: [ScoreSignal] = []
        for signal in config.select.score {
            let scored: [ComposedUnit]?
            switch signal {
            case .bm25:
                scored = try await kit.scoreUnitsBM25(
                    estate, units: units, query: config.query, aggregate: config.select.aggregate)
            case .span:
                scored = try await kit.scoreUnitsSpan(
                    estate, units: units, query: config.query, aggregate: config.select.aggregate)
            case .fact:
                scored = try await kit.scoreUnitsFact(
                    estate, units: units, query: config.query, aggregate: config.select.aggregate, now: input.now)
            }
            if let scored { units = scored } else { absent.append(signal) }
        }
        let kept: [ComposedUnit]
        do {
            kept = try ComposedRecallOperators.threshold(units, ops: config.select.thresholds, asOf: input.asOf)
        } catch let error as ComposedRecallError {
            throw Self.refusal(error)
        }
        let revised = config.select.revisions ? try await kit.applyRevisions(estate, units: kept) : kept
        let picked = ComposedRecallOperators.pick(revised, mode: config.select.pick, limit: config.limit)

        // RETURN: the only body read.
        let hydration = try await kit.hydrateUnits(
            estate, units: picked, frame: LocusKit.RecallFrame(filterChain: [input.filter]),
            budgetChars: config.unitBudgetChars)
        return ComposedRecallResult(
            units: hydration.units, withheld: hydration.withheld, absentSignals: absent,
            trace: ComposedRecallTrace(
                gathered: ids.count, bounded: rows.count, units: split.count,
                afterThreshold: kept.count, picked: picked.count))
    }
}
