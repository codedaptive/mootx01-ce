import Foundation
import GeniusLocusKit
import LocusKit

extension ComposedRecall {
    // MARK: - Gather

    /// One source's ids. A search runs the door as a GLK recall under the
    /// request's filter (plus `Filter.idIn(scope)` under feed) with a
    /// body-free frame, at `request.now` when it is set; a chain walk under
    /// feed keeps only the ids `scope` holds. Ids are kept once each (case-insensitively), in the order the
    /// verb returned them.
    static func gatherIDs(
        _ source: GatherSource, scope: [String]?, request: ComposedRecallRequest,
        estate: EstateHandle, kit: GeniusLocusKit
    ) async throws -> [String] {
        switch source {
        case .search(let door, let query, let limit):
            var chain: [LocusKit.Filter] = [request.filter]
            if let scope { chain.append(.idIn(Set(scope))) }
            let frame = LocusKit.RecallFrame(
                filterChain: chain, hydrationLevel: .bitmapOnly, limit: limit, ordering: .byEventTimeDesc)
            let recall = GLKRecallRequest(
                frame: frame, mode: .unionBest, scoring: .matrixAware, limit: limit,
                fallback: .allowDegraded, queryText: query ?? request.config.query, origin: .internal,
                door: door,
                subSpanScoring: .off)
            let result = try await kit.recall(estate, recall, now: request.now)
            return distinct(result.hits.map(\.id))
        case .chain(let anchorIDs, let kinds, let direction, let depth):
            let reached = try await kit.chainWalk(
                estate, anchors: anchorIDs, kinds: kinds, direction: direction, depth: depth)
            guard let scope else { return reached }
            return intersection(reached, scope)
        }
    }

    /// The tunnel kinds the sequence slot reads: a chain-position key's kind
    /// and a chain-break split's kind.
    static func sequenceTunnelKinds(_ sequence: ComposedSequence) -> Set<TunnelKind> {
        var kinds: Set<TunnelKind> = []
        if case .chainPosition(let kind) = sequence.key { kinds.insert(kind) }
        if case .chainBreak(let kind) = sequence.split { kinds.insert(kind) }
        return kinds
    }

    // MARK: - Set algebra on id lists

    /// `ids` with each id once (case-insensitively), at its first occurrence.
    static func distinct(_ ids: [String]) -> [String] {
        var seen: Set<String> = []
        return ids.filter { seen.insert($0.lowercased()).inserted }
    }

    /// `a` then the ids of `b` not in `a`, each once (case-insensitively).
    static func union(_ a: [String], _ b: [String]) -> [String] {
        distinct(a + b)
    }

    /// The ids of `a` that `b` holds (case-insensitively), in `a`'s order.
    static func intersection(_ a: [String], _ b: [String]) -> [String] {
        let held = Set(b.map { $0.lowercased() })
        return distinct(a).filter { held.contains($0.lowercased()) }
    }
}
