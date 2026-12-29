// Over 150 lines: the file holds one static method, `run(reads:...)`, whose
// body alone is longer than that. The body is one sequential flow and is kept
// whole rather than split into helpers.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension TemporalRecall {
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        pool: Int = defaultPool,
        mode: TemporalWindowMode = .loose,
        from: String? = nil,
        to: String? = nil,
        grab: TemporalGrab = .pool,
        now: Date
    ) async throws -> TemporalRecallOutcome {
        let poolSize = max(pool, limit)

        let frame = LocusKit.RecallFrame(
            filterChain: [filter],
            hydrationLevel: .bitmapOnly,
            limit: poolSize,
            ordering: .byEventTimeDesc)
        let request = GLKRecallRequest(
            frame: frame,
            mode: .unionBest,
            scoring: .raw,
            limit: poolSize,
            fallback: .allowDegraded,
            queryText: query,
            traceLimit: limit,
            origin: .internal,
            door: "recall_temporal",
            subSpanScoring: .off)
        let result = try await reads.recall(handle, request, now: now)
        let nodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: handle, parentNodeIds: result.hits.map { $0.drawer?.parentNodeId })
        let candidates = result.hits.enumerated().map { index, hit in
            NeuronKit.ReductionCandidate.from(hit: hit, coarseRank: index, nodeNames: nodeNames)
        }
        var spanHits = RoomNameResolution.spanHitsByID(result.hits)

        var windows: [QueryDateWindow] = []
        var source = "none"
        if from != nil || to != nil {
            let start = try from.map { try explicitBound($0, isFrom: true) }
                ?? "0000-01-01T00:00:00Z"
            let end = try to.map { try explicitBound($0, isFrom: false) }
                ?? "9999-12-31T23:59:59Z"
            windows = [QueryDateWindow(start: start, end: end, matchedText: "explicit")]
            source = "explicit"
        } else {
            switch parseQueryDateExpression(query) {
            case .anchored(let w):
                windows = w
                source = "parsed"
            case .monthOnly(let month, let text):
                let years = candidates.compactMap { $0.eventTime }.map {
                    Int(isoString($0).prefix(4))!
                }
                if let lo = years.min(), let hi = years.max() {
                    windows = expandMonthOnly(month: month, matchedText: text,
                                              years: lo...hi)
                    source = "parsed"
                }
            case .none:
                break
            }
        }
        if windows.isEmpty && mode == .tight {
            throw TemporalRecallError.tightModeRequiresWindow
        }
        let dateSeeking = windows.isEmpty && isDateSeekingQuery(query)
        if dateSeeking { source = "date-seeking" }

        var candidatePool = candidates
        if grab == .dated && !windows.isEmpty {
            let windowFilters: [LocusKit.Filter] = windows.compactMap { w in
                let padded = paddedWindow(w, days: maxPadDays)
                guard let s = isoDate(padded.start), let e = isoDate(padded.end) else {
                    return nil
                }
                return .all([.eventAfter(s), .eventBefore(e)])
            }
            if !windowFilters.isEmpty {
                let datedFrame = LocusKit.RecallFrame(
                    filterChain: [LocusKit.Filter.all([filter, .any(windowFilters)])],
                    hydrationLevel: .bitmapOnly,
                    limit: poolSize,
                    ordering: .byEventTimeDesc)
                let datedRequest = GLKRecallRequest(
                    frame: datedFrame,
                    mode: .unionBest,
                    scoring: .raw,
                    limit: poolSize,
                    fallback: .allowDegraded,
                    queryText: query,
                    traceLimit: limit,
                    origin: .internal,
                    door: "recall_temporal",
                    subSpanScoring: .off)
                let datedResult = try await reads.recall(handle, datedRequest, now: now)
                // The dated hits' parent nodes, resolved the same way as the pool's.
                let datedNodeNames = try await RoomNameResolution.resolve(
                    kit: reads, handle: handle,
                    parentNodeIds: datedResult.hits.map { $0.drawer?.parentNodeId })
                spanHits.merge(RoomNameResolution.spanHitsByID(datedResult.hits)) { first, _ in first }
                var seen = Set(candidatePool.map(\.id))
                for (index, hit) in datedResult.hits.enumerated() where !seen.contains(hit.id) {
                    seen.insert(hit.id)
                    // Dated-only candidates take coarse ranks past the pool's tail.
                    // The affinity fold, not arrival order, decides their place.
                    candidatePool.append(NeuronKit.ReductionCandidate.from(
                        hit: hit, coarseRank: candidatePool.count + index,
                        nodeNames: datedNodeNames))
                }
            }
        }

        // c. WINDOW APPLICATION with SLIDING EXPANSION (ruling Q2) —
        //    padDays(c) = the smallest pad in 0...maxPadDays at which the
        //    candidate's event time falls inside some window; nil = outside
        //    even the widest. The applied pad is the smallest one whose
        //    member count reaches `limit` (or the cap if none does).
        func padDays(_ c: NeuronKit.ReductionCandidate) -> Int? {
            guard let et = c.eventTime, !windows.isEmpty else { return nil }
            let iso = isoString(et)
            for pad in 0...maxPadDays {
                if windows.contains(where: {
                    windowContains(paddedWindow($0, days: pad), eventTime: iso)
                }) {
                    return pad
                }
            }
            return nil
        }
        // Date-seeking membership: a candidate is a "member" when it carries
        // a REAL event date (eventTime present and != filedAt); pad 0. The
        // ordinary path computes sliding-window pads.
        let flagged: [(candidate: NeuronKit.ReductionCandidate, pad: Int?)] =
            dateSeeking
            ? candidatePool.map { c in
                let real = c.eventTime != nil && c.filedAt != nil && c.eventTime != c.filedAt
                return (c, real ? 0 : nil)
            }
            : candidatePool.map { ($0, padDays($0)) }
        var appliedPad = 0
        if !windows.isEmpty {
            while appliedPad < maxPadDays,
                  flagged.count(where: { ($0.pad ?? .max) <= appliedPad }) < limit {
                appliedPad += 1
            }
        }
        let members = flagged.filter { ($0.pad ?? .max) <= appliedPad }
        let outsiders = flagged.filter { ($0.pad ?? .max) > appliedPad }

        // c''. WITHIN-WINDOW RE-RANK (ruling Q3, deterministic): the members
        //     are affinity-folded with the same composition machinery
        //     PreciseRecall uses, then ordered pad-first (date proximity is
        //     the primary key, affinity the secondary). The fold is bounded
        //     by `rerankCap`; members beyond the cap keep coarse order after
        //     the folded block. Pre-selection into the cap is (pad, coarse).
        let preselected = members.sorted {
            ($0.pad ?? .max, $0.candidate.coarseRank)
                < ($1.pad ?? .max, $1.candidate.coarseRank)
        }
        let foldSet = Array(preselected.prefix(rerankCap))
        let overflow = Array(preselected.dropFirst(rerankCap))
        let padByID = Dictionary(uniqueKeysWithValues: foldSet.map { ($0.candidate.id, $0.pad ?? 0) })
        // Query-side GENIUSLOCUS_ENGINEERING_COOKBOOK § 8.3 (lattice distance) anchor. The default text composition never
        // reads it; lattice-bearing compositions can. RecallDirector derives it
        // once, inside compileSketch, and this recipe reads the result from
        // result.queryLatticeAnchor (single-derivation doctrine).
        let temporalReductionQuery = NeuronKit.ReductionQuery(
            text: query,
            udcCode: result.queryLatticeAnchor?.udcCode ?? "",
            qid: result.queryLatticeAnchor?.qid ?? "")
        let folded = try await NeuronKit.reduceLate(
            composition: NeuronKit.CompositionGrid.named(nil),
            query: temporalReductionQuery,
            candidates: foldSet.map(\.candidate),
            limit: foldSet.count,
            hydrate: { ids in try await reads.hydrate(handle, ids: ids) })
        // Pad-first over the affinity order. Sort on (pad, affinityIndex) so the order is stable.
        let rankedMembers: [(NeuronKit.ReductionCandidate, Int)] = folded.enumerated()
            .map { (index, c) in (c, index) }
            .sorted { (padByID[$0.0.id] ?? 0, $0.1) < (padByID[$1.0.id] ?? 0, $1.1) }
            .map { ($0.0, padByID[$0.0.id] ?? 0) }
            + overflow.map { ($0.candidate, $0.pad ?? 0) }

        // Final ordering. Loose keeps everything: members first, then outsiders
        // in coarse order. Tight returns members only.
        let survivorsWithPad: [(NeuronKit.ReductionCandidate, Int?)]
        switch mode {
        case .loose:
            survivorsWithPad = Array((rankedMembers.map { ($0.0, Int?($0.1)) }
                + outsiders.map { ($0.candidate, $0.pad) }).prefix(limit))
        case .tight:
            survivorsWithPad = Array(rankedMembers.map { ($0.0, Int?($0.1)) }.prefix(limit))
        }

        // d. LATE HYDRATION for any survivor the fold did not hydrate (loose
        //    outsiders and overflow members). A hydrate failure is a failed
        //    recall, not an empty one — the error propagates.
        let unhydrated = survivorsWithPad.filter { $0.0.content.isEmpty }.map { $0.0.id }
        let bodies = unhydrated.isEmpty
            ? [:] : try await reads.hydrate(handle, ids: unhydrated)
        let matches = survivorsWithPad.map { candidate, pad in
            TemporalMatch(
                id: candidate.id,
                room: candidate.room,
                content: candidate.content.isEmpty
                    ? (bodies[candidate.id] ?? "") : candidate.content,
                eventTime: candidate.eventTime.map(isoString),
                inWindow: pad != nil,
                padDays: pad,
                spanHit: spanHits[candidate.id])
        }
        return TemporalRecallOutcome(
            matches: matches, windows: windows, windowSource: source, mode: mode,
            grab: grab, appliedPad: windows.isEmpty ? 0 : appliedPad)
    }
}
