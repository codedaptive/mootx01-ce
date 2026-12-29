// Over 150 lines: recallFetch(...) is one function; splitting its body would be a logic change.
// GeniusLocusKit+recallFetch.swift — GeniusLocusKit
//
// The FETCH stage of the union-best recall: every read the
// plan's cells name, made once, into one `RecallFetched`. The compute stage
// (`recallUnionBest` in GeniusLocusKit+recallUnionBest.swift) builds the columns from it and
// makes no read of its own except the two that depend on the selection: the
// cross rows' bodies under a non-`.full` frame (`fetchBodies`) and the
// returned rows' bodies and span rows.
//
// What the fetch reads, in order, and once:
//   1. the frame scan, when the plan proposes from it (no question) or a
//      named scope needs it (the lexical lane's scope under a question);
//   2. the lexical lane at the plan's bm25 depth (the coordinator's
//      `lexicalDepth`);
//   3. the Hamming lane and the structural fingerprint lane (4× frontierK),
//      merged by id at the higher score;
//   4. the tunnel expansion (one batched tunnel read, one neighbour load);
//   5. the query embedded once per dense signal, the dense nearest lane with
//      those embeddings, the farthest lane for anti-similar signals;
//      under a named scope lanes 2, 3 and 5 rank only the scope's rows;
//   6. the pool, once: every lane's distinct proposals before the caps
//      (GENIUSLOCUSKIT_SPEC "Pool ceiling"), loaded through the frame at the
//      frame's hydration (`.full` carries the bodies the cross column, the
//      MMR and the returned rows read); the load decides admissibility
//      before the lanes are ranked;
//   7. the content of TIED rows only (the content tie-break orders score
//      ties; no other row needs a body to sort), then the caps;
//   8. the merge of the pool into the candidate buffer;
//   9. the fills: every unfilled row's engram in one batched read, every
//      unfilled row's dense payload in one batched read per signal, the span
//      rows of every pool row in one read, the ratings, the chest-diversity
//      preference.
//
// The lane arithmetic that decides the candidate set (the dense consensus
// fold, the admissibility filter, the content tie-break sort, the caps, the
// merge order) runs in this stage (here and in GeniusLocusKit+fetchDenseLane.swift)
// because the pool read depends on it. Every count of `RecallReadCounts` is
// recorded at its read site.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {
    /// Run every read the plan names, once. Lanes,
    /// tie-break, caps, merge, pool, fills; see the file header for the
    /// order. `laneWeight` is the request's resolved lane weights (the dense
    /// consensus fold reads the `dense:<modelID>` keys, which the fetch key
    /// carries).
    func recallFetch(
        plan: RecallFetchPlan,
        request: GLKRecallRequest,
        sketch: RecallQuerySketch,
        estate: LocusKit.Estate,
        handle: EstateHandle,
        laneWeight: (String) -> Float,
        now: Date
    ) async throws -> RecallFetched {
        let hasQueryIntent = corpusKits[handle] != nil
            && ((sketch.queryText?.isEmpty == false) || sketch.queryEngram != nil)
        var f = RecallFetched(needs: plan.needs, sketch: sketch, hasQueryIntent: hasQueryIntent)
        let frontierK = plan.frontierK

        // 1. The frame scan. Without a question its rows are the locus
        //    lane's proposals; under one it runs only for a named scope
        //    (the lexical lane ranks the scope's own rows) and proposes
        //    nothing: time never supplies a candidate to a question.
        var scopeIDs: Set<String> = []
        if plan.needs.propose.contains(.locus) || plan.needs.fill.contains(.locus) {
            let stream = await estate.recall(request.frame, now: now)
            f.reads.frameScans += 1
            var rows: [LocusKit.Drawer] = []
            for await page in stream { rows.append(contentsOf: page.rows) }
            f.degradedStages.append(contentsOf: stream.degradedStages)
            if !stream.degradedStages.isEmpty { f.transientFailure = true }
            f.scanRan = true
            f.scanWithheld = stream.withheldBySensitivity
            // CorpusKit tombstones leave the scan before the browse cut (frontierK)
            // and before the named scope the semantic lanes rank. A failed tombstone
            // read empties the scan: no row is served with an unknown tombstone state,
            // `corpus.tombstones` is named degraded, and the fetch is a transient
            // failure. The recall does not throw for it.
            do {
                let tombstoned = try await liveContentFilter(for: handle).removed(among: Set(rows.map(\.id)))
                if !tombstoned.isEmpty { rows.removeAll { tombstoned.contains($0.id) } }
            } catch {
                GLKLog.kit.warning(
                    "RecallDirector unionBest: tombstone read for the frame scan degraded: \(error, privacy: .public)")
                f.noteTombstoneFailure()
                rows = []
            }
            scopeIDs = Set(rows.map(\.id))
            if !hasQueryIntent {
                // Event time is the only clock; content is
                // the tie key. Sort before the cap.
                f.locusSlice = Array(rows.sorted {
                    if $0.eventTime != $1.eventTime { return $0.eventTime > $1.eventTime }
                    return $0.content > $1.content
                }.prefix(frontierK))
            }
        }
        // The named scope the semantic lanes rank (lanes 3 and 5): the frame
        // scan's admitted rows under an `inWing` or `idIn` scope, nil
        // without one. The scope applies BEFORE each lane's top-k, never after
        // it: an estate-wide top-k filtered to the scope leaves few or no
        // semantic candidates, because the estate-wide head of a generic question
        // lies in other wings.
        let semanticScope: Set<String>? =
            f.scanRan && namesWingScope(request.frame.filterChain) ? scopeIDs : nil

        // 2. The lexical lane, at the plan's bm25 depth: every buffer row's `bm25`
        //    column and lexical rank are read from this list, so it is the
        //    true lexical order of the admissible rows to that depth; the
        //    frame's admissibility (step 6), the content tie-break and the cut
        //    to the BM25 list cap (the recall effort level's, frontierK at
        //    low) happen below. Scope-first under a wing.
        var bm25Hits: [RecallHit] = []
        if let corpus = corpusKits[handle], let text = sketch.queryText, !text.isEmpty,
           let depth = plan.needs.depth[.bm25] {
            let results: [(sourceID: String, score: Float)]
            if namesWingScope(request.frame.filterChain) {
                results = try await corpus.bm25TopKBySource(
                    query: text, limit: depth, within: scopeIDs)
            } else {
                results = try await corpus.bm25TopKBySource(query: text, limit: depth)
            }
            f.reads.lexicalReads += 1
            bm25Hits = results.map { r in
                RecallHit(id: r.sourceID, drawer: nil, sources: [.corpusBM25],
                          score: RecallScoreVector(locus: 0, bm25: r.score, vector: 0,
                                                   fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                                                   redundancyPenalty: 0, final: r.score),
                          explanation: ["corpusBM25"])
            }
        }

        // 3. The Hamming lane (Lane A) over-fetched 4× (the brute-force
        //    index's UUID tie-break at its K-boundary is not stable across
        //    imports; the content sort and the cap below decide), with the
        //    Shape's binary metric; then the structural fingerprint lane
        //    (Lane B) merged into the same list by id at the higher score: a row
        //    both lanes list takes one place. The
        //    higher-scored hit is kept whole, so its distance travels with its
        //    score. Lane A's order comes first and Lane B-only rows follow; the
        //    score sort below decides the list's order. Under a named scope
        //    both read only the scope's engrams (`binaryLaneNearest`). Both
        //    lanes drop CorpusKit-tombstoned content before the cut.
        var vectorHits: [RecallHit] = []
        if let engram = sketch.queryEngram, let store = vectorStores[handle], let corpus = corpusKits[handle] {
            let modelID = await corpus.modelID
            let forcedVectorError = _testForceVectorHammingError
            _testForceVectorHammingError = nil
            let matchResult: Result<[VectorMatch], Error>
            if let forcedError = forcedVectorError {
                matchResult = .failure(forcedError)
            } else {
                do {
                    matchResult = .success(try await binaryLaneNearest(
                        store: store, handle: handle, probe: engram, modelID: modelID, limit: frontierK * 4,
                        metric: binaryMetric(for: request.recallShape), scope: semanticScope))
                    f.reads.binaryNearestReads += 1
                } catch {
                    matchResult = .failure(error)
                }
            }
            switch matchResult {
            case .success(let matches):
                vectorHits = matches.map { m in
                    // Hamming similarity `1 − d/256`; a Jaccard match carries
                    // its exact similarity in `score`.
                    let sim = m.score.map { Float($0) } ?? Float(256 - min(max(m.distance, 0), 256)) / 256.0
                    return RecallHit(id: m.itemID, drawer: nil, sources: [.vectorHamming],
                                     score: RecallScoreVector(locus: 0, bm25: 0, vector: sim,
                                                              fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0,
                                                              preference: 0, redundancyPenalty: 0, final: sim,
                                                              hammingDistance: m.distance),
                                     explanation: ["vectorHamming"])
                }
            case .failure(let error) where error is CorpusKitError:
                // The tombstone read failed, so the lane's candidates could not be
                // filtered: the lane is empty and the stage names the tombstone
                // read, not the vector store (`LiveContentFilter.removed(among:)`).
                GLKLog.kit.warning(
                    "RecallDirector unionBest: tombstone read for the Hamming lane degraded: \(error, privacy: .public)")
                f.noteTombstoneFailure()
            case .failure(let error):
                GLKLog.kit.error(
                    "RecallDirector unionBest: vectorHamming.findNearest degraded: \(error, privacy: .public)")
                glkEmit(name: GLKMetricName.vectorHammingDegraded, value: 1.0,
                        tags: ["estate_id": handle.estateUUID.uuidString, "lane": "unionBest"], now: now)
                f.degradedStages.append("vectorHamming.findNearest")
                f.transientFailure = true
            }
        }
        if let fp = sketch.queryFingerprint, let store = vectorStores[handle] {
            do {
                let fpMatches = try await binaryLaneNearest(
                    store: store, handle: handle, probe: fp, modelID: "distillation-features-v1", limit: frontierK * 4,
                    metric: binaryMetric(for: request.recallShape), scope: semanticScope)
                f.reads.binaryNearestReads += 1
                // The first entry of an id wins the index (a store lists an
                // item once; `uniquingKeysWith` keeps a repeat from trapping).
                var indexByID = Dictionary(vectorHits.enumerated().map { ($0.element.id, $0.offset) },
                                           uniquingKeysWith: { first, _ in first })
                for m in fpMatches {
                    // `1 − d/256` from the distance clamped to 0…256 (a Jaccard
                    // match carries `distance = round((1 − s) × 256)`).
                    let sim = Float(256 - min(max(m.distance, 0), 256)) / 256.0
                    let hit = RecallHit(id: m.itemID, drawer: nil, sources: [.vectorHamming],
                                        score: RecallScoreVector(locus: 0, bm25: 0, vector: sim,
                                                                 fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0,
                                                                 preference: 0, redundancyPenalty: 0, final: sim,
                                                                 hammingDistance: m.distance),
                                        explanation: ["vectorHamming"])
                    if let index = indexByID[m.itemID] {
                        if sim > vectorHits[index].score.final { vectorHits[index] = hit }
                    } else {
                        indexByID[m.itemID] = vectorHits.count
                        vectorHits.append(hit)
                    }
                }
            } catch let error as CorpusKitError {
                // A failed tombstone read is named and the lane is empty. Any other
                // failure reaches the catch below, which logs at debug and names nothing.
                GLKLog.kit.warning(
                    "RecallDirector unionBest: tombstone read for the fingerprint lane degraded: \(error, privacy: .public)")
                f.noteTombstoneFailure()
            } catch {
                // Lane B dark: expected before any drawer is encoded.
                GLKLog.kit.debug(
                    "RecallDirector unionBest: fingerprint lane dark (expected before any drawer is encoded): \(error, privacy: .public)")
            }
        }

        // 4. The tunnel expansion: from the lexical head under a question,
        //    from the browse slice without one; all anchors in one batched
        //    read; bounded per anchor and in total; the neighbours loaded
        //    through the frame in one read.
        let anchors: [String] = hasQueryIntent ? bm25Hits.map(\.id) : f.locusSlice.map(\.id)
        var tunnelsBySource: [String: [LocusKit.Tunnel]] = [:]
        if !anchors.isEmpty {
            do {
                tunnelsBySource = try await estate.activeTunnelsFrom(drawerIds: anchors)
                f.reads.tunnelReads += 1
            } catch {
                GLKLog.kit.warning(
                    "RecallDirector unionBest: activeTunnelsFrom(\(anchors.count, privacy: .public) anchors) degraded: \(error, privacy: .public)")
                f.degradedStages.append("graph.activeTunnelsFrom")
                f.transientFailure = true
            }
        }
        // CorpusKit tombstones are read for every tunnel target before the per-source
        // and total caps, so a tombstoned neighbour takes no slot. A failed read drops
        // the graph lane's neighbours: an unknown tombstone state is not served.
        if !tunnelsBySource.isEmpty {
            do {
                let targets = Set(tunnelsBySource.values.joined().compactMap(\.targetDrawerId))
                let tombstoned = try await liveContentFilter(for: handle).removed(among: targets)
                if !tombstoned.isEmpty {
                    tunnelsBySource = tunnelsBySource.mapValues { tunnels in
                        tunnels.filter { !tombstoned.contains($0.targetDrawerId ?? "") }
                    }
                }
            } catch {
                GLKLog.kit.warning(
                    "RecallDirector unionBest: tombstone read for graph neighbours degraded: \(error, privacy: .public)")
                f.noteTombstoneFailure()
                tunnelsBySource = [:]
            }
        }
        var neighbourIDs: [String] = []
        var seen: Set<String> = []
        for anchor in anchors {
            if neighbourIDs.count >= Self.graphExpansionTotalCap { break }
            var taken = 0
            // Each anchor's tunnels in filed order, ties by tunnel id: the read
            // sorts by filed time alone, and two tunnels filed in one instant
            // would otherwise come back in storage order, which decides the
            // caps and the graph ranks.
            let tunnels = (tunnelsBySource[anchor] ?? []).sorted {
                $0.filedAt != $1.filedAt ? $0.filedAt < $1.filedAt : $0.id < $1.id
            }
            for tunnel in tunnels {
                guard taken < Self.graphExpansionPerSourceCap,
                      neighbourIDs.count < Self.graphExpansionTotalCap else { break }
                guard let tid = tunnel.targetDrawerId, !seen.contains(tid) else { continue }
                seen.insert(tid)
                neighbourIDs.append(tid)
                taken += 1
            }
        }
        if !neighbourIDs.isEmpty {
            do {
                let filtered = try await estate.getDrawers(
                    ids: neighbourIDs, matchingFrame: request.frame, hydrationLevel: .structured)
                f.reads.graphNeighbourLoads += 1
                f.reads.rowsLoaded += neighbourIDs.count
                // The admitted neighbours in discovery order (the anchors in
                // order, each anchor's tunnels in filed order). The load's own order is
                // the frame's sort over a Set, which is undefined under `byRoomAsc`
                // without a name filter, so it cannot set the ranks.
                // A frame-excluded neighbour holds no rank.
                var admittedByID: [String: LocusKit.Drawer] = [:]
                for d in filtered.admissible { admittedByID[d.id] = d }
                for id in neighbourIDs {
                    guard let d = admittedByID[id] else { continue }
                    // A fixed locus score of 0.5: proximity through a known
                    // edge, weaker than a direct bitmap hit.
                    f.graphHits.append(RecallHit(
                        id: d.id, drawer: d, sources: [.locusGraph],
                        score: RecallScoreVector(locus: 0.5, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0,
                                                 temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0, final: 0.5),
                        explanation: ["locusGraph"]))
                }
            } catch {
                GLKLog.kit.warning(
                    "RecallDirector unionBest: graph expansion getDrawers degraded: \(error, privacy: .public)")
                f.degradedStages.append("graph.getDrawers")
                f.transientFailure = true
            }
        }

        // 5. The dense lane, per signal, with the query embedded once.
        var denseHits: [RecallHit] = []
        if let corpus = corpusKits[handle], let text = sketch.queryText, !text.isEmpty {
            f.queryEmbeddings = await corpus.embedQueryPerSignal(text)
            f.reads.queryEmbeddings += 1
            denseHits = await fetchDenseLane(
                corpus: corpus, text: text, request: request, frontierK: frontierK,
                scope: semanticScope, laneWeight: laneWeight, into: &f)
        } else if corpusKits[handle] == nil {
            f.denseLaneExplainerTag = "dark:noCorpus"
        } else {
            f.denseLaneExplainerTag = "dark:emptyQuery"
        }

        // 6. The pool (GENIUSLOCUSKIT_SPEC "Pool ceiling"): every
        //    distinct proposal of every lane before the presentation caps
        //    (the locus slice, the graph neighbours, the lexical list to its
        //    depth, the Hamming list over-fetched 4x, the dense lane), bounded
        //    only by `recallPoolCeiling`, a denial-of-service guard that never
        //    binds in normal use; a drop at it is deterministic
        //    (`RecallPoolAdmission`) and logged, never silent. One load through
        //    the frame decides admissibility before the lanes are ranked: a
        //    frame-excluded row leaves the lexical and Hamming lists, so it
        //    takes no lane rank and no cap slot. A failed load leaves
        //    admissibility unknown: no list is filtered and no row is dropped
        //    for it.
        let scoredList: ([RecallHit]) -> [(id: String, score: Float)] = { hits in
            hits.map { (id: $0.id, score: $0.score.final) }
        }
        let proposedBM25 = bm25Hits
        let proposedVector = vectorHits
        let admission = RecallPoolAdmission.admit(
            locus: f.locusSlice.map(\.id), graph: f.graphHits.map(\.id),
            bm25: scoredList(bm25Hits), hamming: scoredList(vectorHits), dense: scoredList(denseHits),
            ceiling: Self.recallPoolCeiling)
        if let line = admission.logLine {
            GLKLog.kit.error("RecallDirector unionBest: \(line, privacy: .public)")
            f.poolCeilingDropped = admission.dropped.count
        }
        var admittedIDs: [String] = []
        var admittedSeen: Set<String> = []
        for id in f.locusSlice.map(\.id) + f.graphHits.map(\.id) + (bm25Hits + vectorHits + denseHits).map(\.id)
        where admission.admits(id) && admittedSeen.insert(id).inserted {
            admittedIDs.append(id)
        }
        let forcedPoolError = _testForcePoolGetDrawersError
        _testForcePoolGetDrawersError = nil
        let poolIDs = admittedIDs
        let poolLevel: LocusKit.HydrationLevel = request.frame.hydrationLevel == .full ? .full : .structured
        let poolResult: Result<LocusKit.FrameFilteredDrawers, Error>
        if let forcedError = forcedPoolError {
            poolResult = .failure(forcedError)
        } else {
            do {
                poolResult = .success(try await estate.getDrawers(
                    ids: poolIDs, matchingFrame: request.frame, hydrationLevel: poolLevel))
                f.reads.poolLoads += 1
                f.reads.rowsLoaded += poolIDs.count
            } catch {
                poolResult = .failure(error)
            }
        }
        switch poolResult {
        case .success(let filtered):
            f.poolLoadSucceeded = true
            f.drawerIndex = Dictionary(uniqueKeysWithValues: filtered.admissible.map { ($0.id, $0) })
            f.poolLoadedIDs = filtered.loadedIDs
            f.poolWithheld = filtered.withheldBySensitivity
            if poolLevel == .full {
                // The `.full` pool IS the body read of every admissible row:
                // the cross column, the MMR and the returned rows read it.
                for d in filtered.admissible { f.bodyByID[d.id] = d.content }
            }
        case .failure(let error):
            // The query continues on the lane signals alone; nothing is
            // dropped as a ghost because nothing loaded.
            GLKLog.kit.error("RecallDirector unionBest: pool.getDrawers degraded: \(error, privacy: .public)")
            glkEmit(name: GLKMetricName.poolGetDrawersDegraded, value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString], now: now)
            f.degradedStages.append("pool.getDrawers")
            f.transientFailure = true
        }
        if f.poolLoadSucceeded {
            bm25Hits = bm25Hits.filter { f.drawerIndex[$0.id] != nil }
            vectorHits = vectorHits.filter { f.drawerIndex[$0.id] != nil }
        }

        // 7. The content tie-break, tied rows only. Each lane list is sorted
        //    by score, ties by content (the brute-force indexes' UUID
        //    tie-break is not stable across imports); a row needs its content
        //    only when its score equals another row's in the same list. The
        //    browse slice's own content serves its rows without a question.
        let locusIDs = Set(f.locusSlice.map(\.id))
        var tieContent: [String: String] = Dictionary(
            uniqueKeysWithValues: f.locusSlice.map { ($0.id, $0.content) })
        var tied: Set<String> = []
        for list in [bm25Hits, vectorHits, denseHits] {
            var idsByScore: [Float: Set<String>] = [:]
            var entriesByScore: [Float: Int] = [:]
            for hit in list {
                idsByScore[hit.score.final, default: []].insert(hit.id)
                entriesByScore[hit.score.final, default: 0] += 1
            }
            for (score, ids) in idsByScore where (entriesByScore[score] ?? 0) > 1 {
                tied.formUnion(ids)
            }
        }
        tied.subtract(locusIDs)
        if !tied.isEmpty {
            // A failed read leaves the tied rows keyed by id, the rule for a
            // row whose content is unknown.
            if let filtered = try? await estate.getDrawers(
                ids: tied.sorted(), matchingFrame: request.frame, hydrationLevel: .full) {
                f.reads.tieContentLoads += 1
                f.reads.rowsLoaded += tied.count
                for d in filtered.admissible { tieContent[d.id] = d.content }
            }
        }
        f.tieContentByID = tieContent
        let byScoreThenContent: (RecallHit, RecallHit) -> Bool = { x, y in
            if x.score.final != y.score.final { return x.score.final > y.score.final }
            return (tieContent[x.id] ?? x.id) < (tieContent[y.id] ?? y.id)
        }
        bm25Hits.sort(by: byScoreThenContent)
        for (index, hit) in bm25Hits.enumerated() where f.lexicalScoreByID[hit.id] == nil {
            f.lexicalScoreByID[hit.id] = hit.score.bm25
            f.lexicalRankByID[hit.id] = index + 1
        }
        // The BM25 list is cut at the recall effort level's cap (frontierK at
        // low, the cap before the setting); the other lanes at frontierK.
        let bm25ListCap = plan.fetchKey.bm25ListCap
        f.bm25Hits = Array(bm25Hits.prefix(bm25ListCap))
        vectorHits.sort(by: byScoreThenContent)
        f.vectorHits = Array(vectorHits.prefix(frontierK))
        denseHits.sort(by: byScoreThenContent)
        f.denseHits = denseHits

        // Each lane's 1-based position in its final list. The locus lane
        // ranks only without a question: under one it supplies nothing and
        // casts no vote, so it records no rank either.
        for (idx, drawer) in f.locusSlice.enumerated() { f.laneRanks[drawer.id, default: [:]]["locus"] = idx + 1 }
        for (idx, hit) in f.graphHits.enumerated() { f.laneRanks[hit.id, default: [:]]["graph"] = idx + 1 }
        for (idx, hit) in f.bm25Hits.enumerated() { f.laneRanks[hit.id, default: [:]]["bm25"] = idx + 1 }
        for (idx, hit) in f.vectorHits.enumerated() { f.laneRanks[hit.id, default: [:]]["hamming"] = idx + 1 }
        for (idx, hit) in f.denseHits.enumerated() { f.laneRanks[hit.id, default: [:]]["dense"] = idx + 1 }

        // 8. The merge: the buffer holds one slot per pool row (step 6), the
        //    capped lists' hits with their lanes' source bits and the rows a
        //    cap cut with none (GENIUSLOCUSKIT_SPEC § The Ranker, Rows).
        let built = Self.buildRecallPool(
            locusSlice: f.locusSlice, graphHits: f.graphHits, bm25Hits: f.bm25Hits,
            vectorHits: f.vectorHits, denseHits: f.denseHits,
            proposedBM25: proposedBM25, proposedVector: proposedVector, frontierK: frontierK,
            ceiling: Self.recallPoolCeiling)
        var buffer = built.pool
        buffer.recordLaneRanks(f.laneRanks)
        // The lexical rank is the row's position in the plan-depth read, so a
        // row another lane proposed still carries where the keywords put it.
        buffer.laneRank["bm25"] = (0..<buffer.count).map { f.lexicalRankByID[buffer.ids[$0]] ?? 0 }

        // 9. The fills.
        if buffer.count > 0 {
            // The engrams of the rows the Hamming lane did not list, in one
            // batched read (the compute stage measures them with the Shape's
            // binary metric).
            if sketch.queryEngram != nil, let store = vectorStores[handle], let corpus = corpusKits[handle] {
                // unfilled comes from buffer.ids, which the tombstone-filtered lanes built;
                // no tombstone read is needed here.
                let unfilled = (0..<buffer.count)
                    .filter { buffer.hammingDistance[$0] == RecallScoreVector.noHammingDistance }
                    .map { buffer.ids[$0] }
                if !unfilled.isEmpty {
                    let modelID = await corpus.modelID
                    if let payloads = try? await store.vectors(forItemIDs: unfilled, modelID: modelID, vectorIndex: 0) {
                        for (id, payload) in payloads {
                            if let engram = try? payload.asEngram() { f.engramByID[id] = engram }
                        }
                    }
                    f.reads.engramBatchReads += 1
                }
            }
            // The stored dense payloads of the rows the dense lane left at 0,
            // one batched read per signal, against the embeddings made above.
            if let corpus = corpusKits[handle], let text = sketch.queryText, !text.isEmpty {
                // contentIDs are buffer.ids, built from the tombstone-filtered lanes, so
                // the dense fill scores no tombstoned id.
                let unfilled = (0..<buffer.count).filter { buffer.dense[$0] == 0 }.map { buffer.ids[$0] }
                if !unfilled.isEmpty {
                    f.denseFill = await corpus.floatSimilarityPerSignal(
                        queryVectors: f.queryEmbeddings, contentIDs: unfilled,
                        metric: floatMetric(for: request.recallShape))
                    f.reads.denseFillCalls += 1
                    f.reads.denseFillSignalBatches += f.denseFill.filter { f.queryEmbeddings[$0.modelID] != nil }.count
                }
            }
        }
        f.merged = buffer
        try await fetchDelta(plan.needs, request: request, sketch: sketch, estate: estate,
                             handle: handle, laneWeight: laneWeight, into: &f)
        return f
    }
}
