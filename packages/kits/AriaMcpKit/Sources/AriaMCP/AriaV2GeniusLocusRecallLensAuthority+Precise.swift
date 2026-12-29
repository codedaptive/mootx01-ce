// AriaV2GeniusLocusRecallLensAuthority+Precise.swift — moot_recall_precise.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusRecallLensAuthority {
    func precise(_ request: AriaV2RecallLensRequest) async throws -> AriaV2RecallLensOutcome {
        let args = request.arguments
        let query = args["query"]!.stringValue!
        let limit = Int(args["limit"]?.integerValue ?? 20)
        let pool = min(Int(args["pool"]?.integerValue ?? Int64(PreciseRecall.defaultPool)), 500)
        let requested = try await filter(args["filter"]?.stringValue)
        let base = authorizationFilter.map { LocusKit.Filter.all([requested, $0]) } ?? requested
        let scoped: LocusKit.Filter
        if let wing = args["wing"]?.stringValue { scoped = .all([base, .inWing(wing)]) } else { scoped = base }
        let composition = args["composition"]?.stringValue
        if let composition, !NeuronKit.CompositionGrid.names.contains(composition) {
            throw AriaV2InvalidArgument(
                path: "composition",
                message: "unknown composition '\(AriaV2InvalidArgument.echo(composition))'; valid names: "
                    + NeuronKit.CompositionGrid.names.sorted().joined(separator: ", "),
                allowed: NeuronKit.CompositionGrid.names).jsonRPCError
        }
        let matches = try await PreciseRecall.run(kit: kit, handle: handle, query: query, filter: scoped, limit: limit, pool: pool, composition: composition, now: now)
        try await AriaV2Withheld.recall(kit: kit, handle: handle, frame: .init(
            filterChain: [scoped], hydrationLevel: .bitmapOnly,
            limit: max(pool, limit), ordering: .byEventTimeDesc), now: now)
        return try await projectedResult(
            matches.map { .init(id: $0.id, score: $0.score, spanHit: $0.spanHit) },
            control: discrimination(matches.map(\.score)), label: "precise recall")
    }
}
