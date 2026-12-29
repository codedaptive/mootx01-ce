// Over 150 lines: the file holds one static method, `run(reads:...)`, whose
// body alone is longer than that. The body is one sequential flow and is kept
// whole rather than split into helpers.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension ConnectedRecall {
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        query: String,
        wing: String,
        filter: LocusKit.Filter,
        limit: Int,
        seeds: Int = defaultSeeds,
        steps: Int = defaultSteps,
        restartProbability: Float32 = defaultRestart,
        now: Date
    ) async throws -> [ConnectedMatch] {
        let safeLimit = max(1, limit)
        let safeSeeds = max(1, seeds)
        let safeSteps = max(1, min(steps, maxWalkSteps))
        let safeRestart = max(Float32(0.0), min(restartProbability, Float32(0.999)))

        var frame = LocusKit.RecallFrame(filterChain: [filter])
        frame.hydrationLevel = .full
        frame.limit = max(safeLimit, 20)
        let request = GLKRecallRequest(
            frame: frame,
            mode: .unionBest,
            scoring: .raw,
            limit: max(safeLimit, 20),
            fallback: .allowDegraded,
            queryText: query,
            traceLimit: safeLimit,
            origin: .internal,
            door: "recall_connected",
            subSpanScoring: .off)
        let anchor = try await reads.recall(handle, request, now: now)
        // Shared hit → (id, room display name, content) projection with
        // PreciseRecall, so room resolution matches across the recall recipes.
        let anchorNodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: handle, parentNodeIds: anchor.hits.map { $0.drawer?.parentNodeId })
        let anchorRows = anchor.hits.enumerated().map { index, hit in
            NeuronKit.ReductionCandidate.from(hit: hit, coarseRank: index, nodeNames: anchorNodeNames)
        }
        let anchorIDs = anchorRows.map(\.id)
        let anchorSpanHits = RoomNameResolution.spanHitsByID(anchor.hits)

        // 2. GRAPH — tunnels (validated) ∪ associations (pending review),
        //    per the graph rule above. Edges are added in BOTH directions:
        //    tunnel rows canonicalize A→B and B→A into one row, and a
        //    diffusion that can only travel the stored direction would
        //    halve its reachability for no semantic reason. Drawer-less
        //    (room-level) edges are skipped, because the walk ranks drawers.
        var adjacency: [RowId: [RowId]] = [:]
        func addEdge(_ a: String?, _ b: String?) {
            guard let aStr = a, let bStr = b,
                  let aID = UUID(uuidString: aStr),
                  let bID = UUID(uuidString: bStr) else { return }
            adjacency[aID, default: []].append(bID)
            adjacency[bID, default: []].append(aID)
        }
        // includingRestricted false is the GLK verb's default read.
        for tunnel in try await reads.recallTunnels(handle, wing: wing, includingRestricted: false) {
            addEdge(tunnel.sourceDrawerId, tunnel.targetDrawerId)
        }
        for association in try await reads.recallAssociations(handle) {
            addEdge(association.sourceDrawerId, association.targetDrawerId)
        }

        // 3. DIFFUSION — one walk per anchor seed, visit counts summed.
        //    Seeds that are not in the graph contribute nothing (a seed
        //    with no edges cannot diffuse). If NO seed is connected the
        //    result is the anchor ranking unchanged: connected recall
        //    degrades to plain scored recall on a structureless estate,
        //    never below it.
        var visitTotals: [RowId: Int] = [:]
        for seedID in anchorIDs.prefix(safeSeeds) {
            guard let seedRow = UUID(uuidString: seedID),
                  adjacency[seedRow] != nil else { continue }
            let visits = RandomWalks.walkWithRestart(
                seed: seedRow,
                steps: safeSteps,
                restartProbability: safeRestart,
                rngSeed: FNV.hash64(seedID),
                adjacency: adjacency)
            for (row, count) in visits {
                visitTotals[row, default: 0] += count
            }
        }
        // Rank walk hits by summed visits, deterministic tie-break by id.
        let walkRanked: [String] = visitTotals
            .sorted { $0.value != $1.value ? $0.value > $1.value : $0.key.uuidString < $1.key.uuidString }
            .map { $0.key.uuidString }

        // 4. FUSION — RRF (k = 60, the spec constant) over the two ranked
        //    lists. Both lanes are relevance-bearing here (anchor = scored
        //    similarity, walk = structural reachability from those very
        //    anchors), so equal lane weights are the honest fusion.
        var score: [String: Double] = [:]
        for (rank, id) in anchorIDs.enumerated() { score[id, default: 0] += 1.0 / Double(60 + rank + 1) }
        for (rank, id) in walkRanked.enumerated() { score[id, default: 0] += 1.0 / Double(60 + rank + 1) }
        let fused = score.sorted { $0.value != $1.value ? $0.value > $1.value : $0.key < $1.key }
            .prefix(safeLimit).map(\.key)

        // 5. HYDRATE walk-only survivors (anchor rows carry bodies already)
        //    and assemble matches in fused order with lane provenance.
        //
        //    Walk hydration carries the CALLER's filter, exactly as anchor
        //    recall (step 1) does. Both paths gate identically: a query with
        //    filter:"exportable" must never surface a non-exportable drawer
        //    just because it is reachable from an exportable anchor through a
        //    tunnel or association. insertDefaults is per-axis and conditional
        //    on absence, so the caller filter rides ALONGSIDE the spec defaults,
        //    never instead of them.
        let anchorByID = Dictionary(uniqueKeysWithValues: anchorRows.map { ($0.id, $0) })
        let walkSet = Set(walkRanked)
        let needsHydration = fused.filter { anchorByID[$0] == nil }
        // Use the GATED overload so tombstoned rows (state=withdrawn/terminal)
        // and sensitivity-restricted rows (>elevated) are excluded: the frame
        // receives insertDefaults (currentlyBelieve + trustworthy +
        // sensitivityAtMost(.elevated)) plus the caller's filter. Graph edges
        // can outlive a drawer's visibility, so a stale edge must not disclose
        // a withdrawn, sensitive, or caller-filtered row. A failed hydration
        // (for example a storage refusal of an undeclared read) propagates
        // GLK's error unchanged, as the recall at the top of the recipe does;
        // it never becomes an empty walk.
        let hydratedDrawers: [String: Drawer]
        if needsHydration.isEmpty {
            hydratedDrawers = [:]
        } else {
            let drawers = try await reads.hydrate(
                handle,
                ids: Array(needsHydration),
                matchingFrame: RecallFrame(filterChain: [filter]),
                hydrationLevel: .full)
            hydratedDrawers = Dictionary(
                uniqueKeysWithValues: drawers.map { ($0.id, $0) })
        }
        // Walk-only rows take the room display name by the same rule as the
        // anchor rows' shared projection: the parent node's room name, `""`
        // when the node is unknown. A resolver failure propagates, as above.
        let walkNodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: handle, parentNodeIds: hydratedDrawers.values.map(\.parentNodeId))
        // compactMap: an ID whose hydration returned nil was excluded by the
        // caller's filter (e.g. not exportable, not confirmed, tombstoned). A
        // stale tunnel edge must not disclose a drawer the filter forbids. IDs
        // in the anchor set already passed the same filter at recall time, so
        // they are retained unconditionally; only walk-only IDs need the guard.
        return fused.compactMap { id in
            let inAnchor = anchorByID[id] != nil
            let inWalk = walkSet.contains(id)
            let source = inAnchor && inWalk ? "both" : (inAnchor ? "anchor" : "walk")
            if let row = anchorByID[id] {
                return ConnectedMatch(id: id, room: row.room, content: row.content, source: source,
                                      spanHit: anchorSpanHits[id])
            }
            // Walk-only result: must have passed hydration with the caller's
            // filter. It has no recall hit, so it carries no span hit.
            guard let drawer = hydratedDrawers[id] else { return nil }
            return ConnectedMatch(
                id: id,
                room: walkNodeNames[drawer.parentNodeId]?.room ?? "",
                content: drawer.content,
                source: source)
        }
    }
}
