// AriaV2ComposedRecall.swift
//
// `moot_recall_composed`, the ARIA door over CognitionKit `ComposedRecall`
// (ARIA_MCP_SPEC § 4.3, COGNITIONKIT_SPEC § 4.9). Two parts, the grammar in
// `AriaV2ComposedRecallArguments.swift` (and its `+` files) and the run here:
//
//   AriaV2ComposedRecallArguments  the door's snake_case argument grammar,
//                                  decoded to the recipe's
//                                  `ComposedRecallConfig`. Every refusal names
//                                  the argument path it refuses
//                                  (`gather[0].chain.kinds`,
//                                  `select.thresholds[1].top_n.n`, ...).
//   AriaV2ComposedRecall           the run: the recipe over the door
//                                  filter, and the result rows and meta.
//                                  Chain anchors go as given; the tunnel
//                                  read matches either UUID spelling.
//
// No presets (ARIA_MCP_SPEC § 4.3): `gather`, `sequence.key` and
// `select.pick` have no default and their absence is refused. Every other
// parameter has the default documented on
// `AriaV2ComposedRecallArguments.Defaults`.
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

/// The `moot_recall_composed` run over one estate.
enum AriaV2ComposedRecall {
    /// Run the recipe for a decoded request and project its result.
    ///
    /// `filter` is the recall filter the door built (lifecycle default and
    /// the call's `start_date` / `end_date` window, narrowed to `wing`);
    /// `asOf` is `end_date`, the instant a `time_window` threshold measures
    /// from; `now` is the request instant the recipe's GLK reads and fact
    /// score run at. Rows: one per returned member body, in unit order then member
    /// order, each with its unit index, `retrievalSource` `composed`, the
    /// unit's score columns and the unit's `replacedBy`. Meta (`composed`):
    /// the per-stage counts, the requested signals whose column could not be
    /// read, and each unit's cut member.
    ///
    /// - Throws: a JSON-RPC invalid-params error for a refused configuration
    ///   (decode-time grammar or the recipe's own refusal); any other error
    ///   unchanged, which the service reports as `recall_unavailable`.
    static func run(
        kit: GeniusLocusKit, handle: EstateHandle, arguments: [String: JSONValue],
        filter: LocusKit.Filter, asOf: Date?, now: Date
    ) async throws -> AriaV2RecallLensOutcome {
        let decoded = try AriaV2ComposedRecallArguments.config(arguments)
        for op in decoded.select.thresholds {
            if case .timeWindow = op, asOf == nil {
                throw AriaV2InvalidArgument(
                    path: "select.thresholds",
                    message: "Argument 'select.thresholds' holds a time_window threshold, which measures from end_date; pass end_date.").jsonRPCError
            }
        }
        let result: ComposedRecallResult
        do {
            result = try await ComposedRecall().run(
                input: ComposedRecallRequest(config: decoded, filter: filter, asOf: asOf, now: now), estate: handle, kit: kit)
        } catch RecipeError.invalidConfiguration(let parameter, let reason) {
            throw AriaV2InvalidArgument(path: parameter, message: reason).jsonRPCError
        }
        await AriaV2Withheld.record(result.withheld)

        // Row metadata from a body-free read under the same filter; the body
        // is the one the recipe hydrated, within the unit's budget.
        let memberIDs = result.units.flatMap { $0.bodies.map(\.id) }
        let drawers = try await RecipeTools.structuredDrawersByID(
            ids: memberIDs, kit: kit, handle: handle, filterChain: [filter], hydrationLevel: .structured)
        var rows: [JSONValue] = []
        var cut: [JSONValue] = []
        for (unitIndex, unitBody) in result.units.enumerated() {
            let unit = unitBody.unit
            let rooms = Dictionary(unit.members.map { ($0.id, $0.room) }, uniquingKeysWith: { first, _ in first })
            for body in unitBody.bodies {
                guard let drawer = drawers[body.id] else { continue }
                rows.append(row(drawer: drawer, body: body.content, room: rooms[body.id],
                                unitIndex: unitIndex, unit: unit))
            }
            if let cutID = unitBody.cutMemberID {
                cut.append(.object(["unit": .integer(Int64(unitIndex)), "id": .string(cutID)]))
            }
        }
        let trace = result.trace
        let meta: [String: JSONValue] = ["composed": .object([
            "gathered": .integer(Int64(trace.gathered)), "bounded": .integer(Int64(trace.bounded)),
            "units": .integer(Int64(trace.units)), "afterThreshold": .integer(Int64(trace.afterThreshold)),
            "picked": .integer(Int64(trace.picked)),
            "absentSignals": .array(result.absentSignals.map { .string($0.rawValue) }),
            "cut": .array(cut),
        ])]
        return AriaV2RecallLensOutcome(
            data: .object(["results": .array(rows)]),
            compactText: "Returned \(rows.count) composed recall result(s).",
            meta: meta)
    }

    /// One result row. The body is attached only when the drawer's raw
    /// provenance sensitivity admits it (`AriaV2RecallLensPrivacy`); a
    /// restricted or secret row carries its marker subject and no body.
    private static func row(drawer: Drawer, body: String, room: String?, unitIndex: Int, unit: ComposedUnit) -> JSONValue {
        let projection = AriaV2RecallLensPrivacy.project(
            drawer: drawer, subject: drawer.subject, bestSpan: nil, sscFacts: drawer.sscFacts,
            distilled: nil, representation: nil)
        let candidate = CandidateRowData(
            id: drawer.id, subject: projection.subject, bestSpan: nil, sscFacts: projection.sscFacts,
            eventTime: ResultComposer.iso8601(drawer.eventTime), score: nil, room: room,
            retrievalSource: "composed")
        var object = ResultComposer.structuredRowObject(candidate).objectValue ?? [:]
        if AriaV2RecallLensPrivacy.classify(drawer) == .admissible, !body.isEmpty {
            object["bestSpan"] = .string(body)
        }
        object["unit"] = .integer(Int64(unitIndex))
        object["scores"] = .object(unit.scores.mapValues { .double($0) })
        if let replacedBy = unit.replacedBy { object["replacedBy"] = .integer(Int64(replacedBy)) }
        return .object(object)
    }
}
