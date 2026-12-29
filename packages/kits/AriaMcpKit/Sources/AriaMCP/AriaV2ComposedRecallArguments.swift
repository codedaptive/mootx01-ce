// AriaV2ComposedRecallArguments.swift
//
// The `moot_recall_composed` argument grammar: the door's snake_case
// arguments decoded to CognitionKit's `ComposedRecallConfig`. Every refusal
// names the argument path it refuses (`gather[0].chain.kinds`,
// `select.thresholds[1].top_n.n`, ...). The slot decoders live in the
// `AriaV2ComposedRecallArguments+Gather`, `+Sequence`, `+Select` and
// `+Leaves` files.
//
// No presets (ARIA_MCP_SPEC § 4.3): `gather`, `sequence.key` and
// `select.pick` have no default and their absence is refused. Every other
// parameter has the default documented on `Defaults`.
//
// Both ports decode one argument object to the same configuration; the shared
// vectors are `Tests/Conformance/aria_v2_composed_recall_arguments.json`.
// Refusal paths are bare here (`gather[0]`), `$.`-prefixed in the Rust port.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// The `moot_recall_composed` argument grammar: the ARIA argument object to a
/// `ComposedRecallConfig`.
enum AriaV2ComposedRecallArguments {
    /// The values a parameter takes when the caller omits it. The three
    /// slot-defining parameters (`gather`, `sequence.key`, `select.pick`)
    /// have none.
    enum Defaults {
        /// `combine`: every source's ids, each once.
        static let combine: GatherCombine = .union
        /// `sequence.split`: one unit holding every row.
        static let split: SplitRule = .whole
        /// `sequence.unit_order`: units ordered by their latest member.
        static let unitOrder: UnitOrder = .lastTime
        /// `sequence.newest_first`: newest unit first, the order `pick` reads.
        static let newestFirst = true
        /// `select.aggregate`: a unit scores its best member.
        static let aggregate: ScoreAggregate = .max
        /// `select.revisions`: explicit revisions are not applied.
        static let revisions = false
        /// `limit`: one unit, the answer a `latest` pick gives.
        static let limit = 1
        /// `unit_budget_chars`: per-unit body budget in Unicode scalars, large
        /// enough for a whole multi-exchange session.
        static let unitBudgetChars = 10_000
    }

    /// The most hits one `search` source may ask its door for: the recall
    /// family's pool ceiling (`moot_recall_precise` and `moot_recall_temporal`
    /// cap `pool` at 500). A denial-of-service guard on one GLK recall.
    static let searchLimitCeiling = 500

    /// Top-level argument keys the door admits.
    static let keys: Set<String> = [
        "query", "gather", "combine", "sequence", "select", "limit", "unit_budget_chars", "wing", "estate_id",
    ]

    /// The tunnel kinds by their wire name, the snake_case relationship
    /// vocabulary `moot_link_memories` takes (one name per `TunnelKind`, no
    /// aliases).
    static let kindNames: [(name: String, kind: TunnelKind)] = [
        ("supersedes", .supersedes), ("references", .references), ("blocks", .blocks),
        ("validates", .validates), ("contradicts", .contradicts), ("derives_from", .derivesFrom),
        ("covers", .covers), ("elaborates", .elaborates), ("responds_to", .respondsTo), ("parent", .parent),
    ]

    /// Decode the argument object (already admitted by the request's key
    /// grammar) to the recipe configuration. Anchor ids come back canonical
    /// lowercase; the tunnel read matches them against either stored
    /// spelling (LocusKit B-11b).
    ///
    /// - Throws: a JSON-RPC invalid-params error naming the refused path.
    static func config(_ arguments: [String: JSONValue]) throws -> ComposedRecallConfig {
        guard let query = arguments["query"]?.stringValue else { throw refuse("query", "must be a string") }
        guard let gatherValue = arguments["gather"] else { throw refuse("gather", "is required") }
        guard let gatherItems = gatherValue.arrayValue else { throw refuse("gather", "must be an array") }
        guard !gatherItems.isEmpty else { throw refuse("gather", "names no source; at least one is required") }
        let gather = try gatherItems.enumerated().map { try source($0.element, path: "gather[\($0.offset)]") }
        let combine: GatherCombine
        switch try optionalString(arguments, "combine", path: "combine") {
        case nil: combine = Defaults.combine
        case "union": combine = .union
        case "intersect": combine = .intersect
        case "feed": combine = .feed
        case .some: throw refuse("combine", "must be one of: union, intersect, feed", allowed: ["union", "intersect", "feed"])
        }
        guard let sequenceValue = arguments["sequence"] else { throw refuse("sequence", "is required") }
        let sequence = try self.sequence(sequenceValue)
        guard let selectValue = arguments["select"] else { throw refuse("select", "is required") }
        let select = try self.select(selectValue)
        let limit = try optionalPositive(arguments, "limit", path: "limit") ?? Defaults.limit
        let budget = try optionalPositive(arguments, "unit_budget_chars", path: "unit_budget_chars")
            ?? Defaults.unitBudgetChars
        return ComposedRecallConfig(
            query: query, gather: gather, combine: combine, sequence: sequence, select: select,
            limit: limit, unitBudgetChars: budget)
    }
}
