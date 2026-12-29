import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    static func evaluate(
        chain: [Filter],
        frame: RecallFrame,
        drawers: [Drawer],
        store: DrawerStore,
        nodeNames: [String: (wing: String, room: String)],
        ordered: Bool = true
    ) async throws -> [Drawer] {

        // NOT and OR cannot turn an unevaluated tier into a Boolean constant.
        // Keep a mixed root intact until its row values are available. Simple
        // conjunctions and pure bitmap compositions retain the existing tiers.
        let completeRoots = chain.filter(requiresCompleteEvaluation)
        let tieredRoots = chain.filter { !requiresCompleteEvaluation($0) }

        // 1. Per-row bitmap evaluation, with historical reconstruction
        //    when `asOf` is set. Reconstruction touches the substrate;
        //    keeping it inside the loop means rows that fail an earlier
        //    bitmap predicate after reconstruction still pay only their
        //    own audit-row scan, not the entire corpus's.
        var candidates: [Drawer] = []
        candidates.reserveCapacity(drawers.count)
        for drawer in drawers {
            let (adj, op, prov): (Int64, Int64, Int64)
            if let asOf = frame.asOf {
                // Fold the row's audit log up to `asOf` (HLC) — one
                // projection returns all three column snapshots in a
                // single pass (single-maker HLC and event integrity: state evolves
                // in HLC order; wall-clock is not a fold axis).
                let projected = try await reconstructAt(
                    rowID: drawer.id, asOf: asOf, store: store)
                if let p = projected {
                    adj = p.adjectiveBitmap
                    op = p.operationalBitmap
                    prov = p.provenanceBitmap
                } else {
                    // No events at or before asOf — the row had no
                    // state yet; skip it from the historical view.
                    continue
                }
            } else {
                adj = drawer.adjectiveBitmap
                op = drawer.operationalBitmap
                prov = drawer.provenance
            }
            guard evaluateBitmapTier(chain: tieredRoots, adj: adj, op: op, prov: prov) else { continue }
            guard try completeRoots.allSatisfy({
                try evaluateComplete($0, drawer: drawer, adj: adj, op: op, prov: prov, nodeNames: nodeNames)
            }) else { continue }
            candidates.append(drawer)
        }

        // 2. Structured-tier filters (room/wing/time/lattice).
        candidates = candidates.filter {
            evaluateStructuredTier(chain: tieredRoots, drawer: $0, nodeNames: nodeNames)
        }

        // 3. Content-tier filters (substring match).
        candidates = try candidates.filter {
            try evaluateContentTier(chain: tieredRoots, drawer: $0)
        }

        // 4. Ordering. Admission counts need neither bodies nor a sorted result.
        guard ordered else { return candidates }
        return sort(
            candidates, ordering: frame.ordering, nodeNames: nodeNames,
            contentByID: try await tieBodies(candidates, ordering: frame.ordering, store: store)
        )
    }

    /// A non-bitmap NOT/OR must preserve its entire enclosing Boolean tree.
    /// Treating a deferred content leaf as `true` and negating it at the bitmap
    /// stage would exclude every row for NOT(contentMatches(...)).
    private static func requiresCompleteEvaluation(_ filter: Filter) -> Bool {
        switch filter {
        case .all(let children): return children.contains(where: requiresCompleteEvaluation)
        case .any, .not:
            return isStructuralFilter(filter) || isContentFilter(filter)
        default: return false
        }
    }

    /// Compose existing leaf predicates with their real Boolean meaning. The
    /// bitmap values are the same historical projection used by the fast tier.
    private static func evaluateComplete(
        _ filter: Filter, drawer: Drawer, adj: Int64, op: Int64, prov: Int64,
        nodeNames: [String: (wing: String, room: String)]
    ) throws -> Bool {
        switch filter {
        case .all(let children):
            return try children.allSatisfy {
                try evaluateComplete($0, drawer: drawer, adj: adj, op: op, prov: prov, nodeNames: nodeNames)
            }
        case .any(let children):
            return try children.contains {
                try evaluateComplete($0, drawer: drawer, adj: adj, op: op, prov: prov, nodeNames: nodeNames)
            }
        case .not(let child):
            return try !evaluateComplete(child, drawer: drawer, adj: adj, op: op, prov: prov, nodeNames: nodeNames)
        case .contentMatches:
            return try evaluateContent(filter, drawer: drawer)
        default:
            if isStructuralFilter(filter) {
                return evaluateStructured(filter, drawer: drawer, nodeNames: nodeNames)
            }
            return evaluateOne(filter, adj: adj, op: op, prov: prov)
        }
    }
}
