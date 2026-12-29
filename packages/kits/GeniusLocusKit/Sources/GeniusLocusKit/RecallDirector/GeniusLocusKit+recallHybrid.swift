// Over 150 lines: recallHybrid(...) is one function; splitting its body would be a logic change.
import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - hybrid lane

    /// Execute a recall fusing LocusKit, BM25, and vector lanes via RRF.
    ///
    /// Flow:
    /// 1. Compile a `RecallQuerySketch`.
    /// 2. Locus lane: top-`frontierK` from LocusKit bitmap evaluator.
    /// 3. BM25 lane: top-`frontierK` from `Corpus.bm25TopKBySource`.
    /// 4. Vector lane: top-`frontierK` from `VectorStore.findNearest`.
    /// 5. RRF-fuse all three lists (`k=60`, content-derived stable key tie-break).
    /// 6. Hydrate top-`request.limit` hits from the estate.
    ///
    /// Every returned hit carries per-signal lane columns under every scoring
    /// (GENIUSLOCUSKIT_SPEC 3.5.0): `locus` is the locus ramp when the locus
    /// lane supplied the hit, `bm25` the BM25 score when the BM25 lane did,
    /// `vector` the Hamming similarity when the vector lane did, and 0 where a
    /// lane did not; `final` alone carries the fused or merged score. The lane
    /// roster is these three: the tunnel-expansion graph lane belongs to
    /// `recallUnionBest`, so a drawer only a tunnel would reach is never a
    /// hybrid candidate.
    internal func recallHybrid(
        estate: LocusKit.Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        handle: EstateHandle,
        now: Date
    ) async throws -> GLKRecallResult {
        // Accumulates recoverable stage failures for GLKRecallResult.degradedStages.
        var degradedStages: [String] = []

        // Locus lane — same drain as locusOnly.
        // B-10a: trace rows are written by the director's central writer in
        // `recall(_:_:now:)` after fusion, never by the inner locus frame — the
        // traced rows are the fused hits the caller receives, with
        // door/composition/laneRanks attribution.
        let stream = await estate.recall(request.frame, now: now)
        var locusRows: [LocusKit.Drawer] = []
        for await page in stream {
            locusRows.append(contentsOf: page.rows)
            // No early-break: stableLocusRankList sorts ALL candidates before
            // capping to frontierK. Breaking early would give the sort only the
            // rows the first pages delivered, a subset chosen by page order
            // rather than by the (eventTime DESC, content DESC) locus key.
        }
        // Surface LocusKit recall internal-read failures: a
        // failed locus read names a `locus.*` stage so the hybrid result can
        // tell a FAILED locus lane from a GENUINE-EMPTY one. Genuine-empty: none.
        degradedStages.append(contentsOf: stream.degradedStages)
        // Sort before rank assignment: (eventTime DESC, content DESC). Without a
        // stable tiebreak, equal-time drawers arrive in whatever order
        // BitmapEvaluator's sort leaves them — which varies between runs when the
        // underlying SQLite scan order differs (e.g. batch imports within the same
        // millisecond). Content is the verbatim text (fully deterministic fallback
        // for records sharing one event time, e.g. contradiction pairs). Drawer.id
        // is a UUID minted fresh on each import — NOT stable across runs and must
        // NOT be used as a tiebreak. Pass the full uncapped candidate set —
        // stableLocusRankList sorts first, then caps to frontierK.
        //
        // A request that carries a question (query text with a corpus to judge
        // it) gets no candidates from the locus lane: time is data on the row,
        // never a supply (ruling 2026-09-28), so hybrid .raw under a question is
        // the lexical order with the BM25 score as final. Without a question the
        // locus lane is the browse order, by event time.
        let hybridHasQuestion = corpusKits[handle] != nil && (request.queryText?.isEmpty == false)
        let locusList: [(id: String, score: Float)] = hybridHasQuestion ? [] : GeniusLocusKit.stableLocusRankList(
            rows: locusRows, frontierK: plan.frontierK)

        // Corpus and vector lanes — only if corpus is registered.
        var bm25List: [(id: String, score: Float)] = []
        // vectorList accumulates Lane A (RI binary) and Lane B (structural
        // fingerprint) hits with max-score deduplication per drawer id. Both
        // lanes read through `LiveContentFilter`, so a CorpusKit-tombstoned
        // drawer leaves before the cut and the read widens to fill frontierK.
        var vectorList: [(id: String, score: Float)] = []
        // Raw integer Hamming distance per drawer id (0…256) from Lane A,
        // preserved for the returned hit. Ranking still uses the normalized score.
        var hammingByID: [String: Int] = [:]
        // sketch is hoisted so Lane B can read queryFingerprint after the BM25/
        // Lane A block that already compiled it (avoids re-computing the fingerprint).
        var hybridSketch: RecallQuerySketch? = nil
        if let corpus = corpusKits[handle], let text = request.queryText, !text.isEmpty {
            let sketch = await compileSketch(
                from: request, corpus: corpus, handle: handle, now: now, degradedStages: &degradedStages)
            hybridSketch = sketch
            let bm25Hits = try await corpus.bm25TopKBySource(query: text, limit: plan.frontierK)
            bm25List = bm25Hits.map { (id: $0.sourceID, score: $0.score) }

            // Lane A — RI binary Hamming search.
            if let engram = sketch.queryEngram, let store = vectorStores[handle] {
                let modelID = await corpus.modelID
                // Consume the test seam (single-use).
                let forcedVectorError = _testForceVectorHammingError
                _testForceVectorHammingError = nil
                let matchResult: Result<[VectorMatch], Error>
                if let forcedError = forcedVectorError {
                    matchResult = .failure(forcedError)
                } else {
                    do {
                        matchResult = .success(try await liveContentFilter(for: handle).nearest(
                            in: store, probe: engram, modelID: modelID, limit: plan.frontierK,
                            metric: binaryMetric(for: request.recallShape)))
                    } catch {
                        matchResult = .failure(error)
                    }
                }
                switch matchResult {
                case .success(let matches):
                    for m in matches { hammingByID[m.itemID] = m.distance }
                    vectorList = matches.map { m in
                        (id: m.itemID, score: Float(256 - m.distance) / 256.0)
                    }
                case .failure(let error) where error is CorpusKitError:
                    // The CorpusKit tombstone read failed after the store returned its
                    // matches. The lane returns empty, so no unfiltered row is served, and
                    // the failure is named as the tombstone stage, not the vector stage.
                    // Deduplicated: the fingerprint lane below can name the same stage.
                    GLKLog.kit.warning(
                        "RecallDirector hybrid: corpus.tombstones read failed in the Hamming lane: \(error, privacy: .public)")
                    if !degradedStages.contains("corpus.tombstones") {
                        degradedStages.append("corpus.tombstones")
                    }
                    // vectorList stays []
                case .failure(let error):
                    // Lane A DEGRADED — query survives on locus + BM25.
                    // Lane B fingerprint may still contribute below.
                    GLKLog.kit.error(
                        "RecallDirector hybrid: vectorHamming.findNearest degraded: \(error, privacy: .public)")
                    glkEmit(
                        name: GLKMetricName.vectorHammingDegraded,
                        value: 1.0,
                        tags: ["estate_id": handle.estateUUID.uuidString, "lane": "hybrid"],
                        now: now
                    )
                    degradedStages.append("vectorHamming.findNearest")
                    // vectorList stays []
                }
            }
        }
        // Lane B — structural fingerprint ("distillation-features-v1").
        // Fires independently of Lane A and independently of the BM25/corpus block:
        // if a vector store is registered but no corpus is registered (or the query
        // is empty), hybridSketch will be nil and this block is skipped. When
        // hybridSketch is present, the fingerprint is merged into vectorList.
        if let sketch = hybridSketch,
           let fp = sketch.queryFingerprint,
           let store = vectorStores[handle] {
            do {
                let fpMatches = try await liveContentFilter(for: handle).nearest(
                    in: store, probe: fp, modelID: "distillation-features-v1", limit: plan.frontierK,
                    metric: binaryMetric(for: request.recallShape))
                var vectorByID: [String: Float] = [:]
                vectorByID.reserveCapacity(vectorList.count)
                for item in vectorList { vectorByID[item.id] = item.score }
                var merged = vectorList
                for m in fpMatches {
                    let score = Float(256 - m.distance) / 256.0
                    if let existing = vectorByID[m.itemID] {
                        if score > existing { vectorByID[m.itemID] = score }
                    } else {
                        vectorByID[m.itemID] = score
                        merged.append((id: m.itemID, score: score))
                    }
                }
                vectorList = merged.map { (id: $0.id, score: vectorByID[$0.id] ?? $0.score) }
            } catch let error as CorpusKitError {
                // The CorpusKit tombstone read failed in the fingerprint lane. Lane B
                // contributes nothing, so no unfiltered row is served, and the failure
                // is named as the tombstone stage. Deduplicated: the Hamming lane above
                // can name the same stage.
                GLKLog.kit.warning(
                    "RecallDirector hybrid: corpus.tombstones read failed in the fingerprint lane: \(error, privacy: .public)")
                if !degradedStages.contains("corpus.tombstones") {
                    degradedStages.append("corpus.tombstones")
                }
            } catch {
                // Lane B DEGRADED — a failure other than the tombstone read (handled
                // above). Expected before any drawer is encoded.
                GLKLog.kit.debug(
                    "RecallDirector hybrid: fingerprint lane dark (expected before any drawer is encoded): \(error, privacy: .public)")
            }
        }

        // Stable content-keyed tiebreak for equal-score items in bm25List and vectorList.
        // Drawer UUIDs are freshly minted on each estate import, so UUID-based tiebreaks
        // produce different rank assignments across replay runs for tied items, flipping
        // candidates across the K boundary. The locus lane's ranked rows key on the
        // content they carry; every other BM25/vector hit is loaded THROUGH the recall
        // frame at `.full` because a `.structured` or `.bitmapOnly` row carries no body
        // and an empty key would fall back to the id. Frame-excluded drawers fall back to
        // the id-keyed tiebreak. The same map is `fuseLaneLists`' content key.
        let locusListIDs = Set(locusList.map(\.id))
        var contentByID: [String: String] = Dictionary(
            uniqueKeysWithValues: locusRows.filter { locusListIDs.contains($0.id) }.map { ($0.id, $0.content) })
        let nonLocusHitIDs = Set(bm25List.map(\.id) + vectorList.map(\.id)).subtracting(locusListIDs)
        if !nonLocusHitIDs.isEmpty {
            if let filtered = try? await estate.getDrawers(
                ids: Array(nonLocusHitIDs), matchingFrame: request.frame,
                hydrationLevel: .full) {
                for d in filtered.admissible { contentByID[d.id] = d.content }
            }
        }
        bm25List.sort { x, y in
            if x.score != y.score { return x.score > y.score }
            return Self.tiebreakKey(contentByID[x.id], x.id) < Self.tiebreakKey(contentByID[y.id], y.id)
        }
        vectorList.sort { x, y in
            if x.score != y.score { return x.score > y.score }
            return Self.tiebreakKey(contentByID[x.id], x.id) < Self.tiebreakKey(contentByID[y.id], y.id)
        }

        // Build the candidate list through the Ranker (ruling 2026-09-29: no
        // recall path scores on its own). The formula is the Shape's, else the
        // manifest's (`recall_formula.<wing>`, then `recall_formula`), else the
        // scoring strategy's lane-list default:
        // .rrf  — the three-way reciprocal-rank fusion of locus, BM25 and vector.
        // .raw  — the ordered list merge (locus → BM25 → vector, dedup by id,
        //         each row's `final` the score of the list it entered from):
        //         the ordering reflects lane priority, not rank fusion.
        // .matrixAware — the hybrid lane has no matrix scoring pass (the matrix
        //         signals are defined for the unionBest weighted pipeline).
        //         matrixAware FALLS BACK to the rrf fusion, and that fallback
        //         is surfaced as the `hybrid.matrixAware` degraded stage so the
        //         caller knows the requested scoring was not the one applied.
        // .discriminative — the discrimination factor is not computed in this
        //         lane; falls back to rrf and records the fallback.
        let laneFormula = await resolveLaneListFormula(estate: estate, request: request)
        let fused: [(id: String, score: Float)]
        do {
            if request.scoring == .matrixAware {
                GLKLog.kit.debug(
                    "RecallDirector hybrid: matrixAware requested but no matrix pass in this lane — degraded to rrf")
                glkEmit(
                    name: GLKMetricName.hybridMatrixAwareFallback,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString],
                    now: now
                )
                degradedStages.append("hybrid.matrixAware")
            } else if request.scoring == .discriminative {
                GLKLog.kit.debug(
                    "RecallDirector hybrid: discriminative requested but discrimination factor not computed in this lane — degraded to rrf")
                glkEmit(
                    name: GLKMetricName.hybridDiscriminativeFallback,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString],
                    now: now
                )
                degradedStages.append("hybrid.discriminative")
            }
            // Signed-weight fusion through the Ranker. Lane order [locus,
            // bm25, hamming] is fixed; a key explicit in the shape wins, else
            // the provisioned estate default, else neutral 1.0.
            let provisioned = await provisionedLaneWeights(estate: estate)
            let shape = request.recallShape
            let laneWeight: (String) -> Float = { key in shape?.laneWeights[key] ?? provisioned[key] ?? 1.0 }
            fused = Self.fuseLaneLists(
                [(lane: "locus", items: locusList), (lane: "bm25", items: bm25List), (lane: "hamming", items: vectorList)],
                formula: laneFormula.formula, parameters: laneFormula.parameters,
                laneWeight: laneWeight, query: request.queryText ?? "", scoring: request.scoring,
                limit: request.limit, contentKeyMap: contentByID,
                logPath: developerLogPath(for: handle, door: request.door),
                logRunID: developerLogRunID(for: handle),
                manifestParameters: laneFormula.manifest, shapeParameters: request.recallShape?.formulaParameters ?? [:])
        }

        // Hydrate fused hits from the estate. Locus rows are already in memory
        // (they came from the frame-filtered `estate.recall`, so they are
        // frame-admissible by construction); supplement with a FRAME-AWARE
        // by-id load for any IDs that came only from BM25 or vector, so a
        // candidate the frame excludes (withdrawn under `.currentlyBelieve`,
        // tombstoned always) is absent from extraIndex and DROPPED — not surfaced
        // as a nil-drawer phantom — while the same candidate surfaces under a
        // `.usedToBelieve` frame.
        let locusIndex = Dictionary(uniqueKeysWithValues: locusRows.map { ($0.id, $0) })
        // Per-lane scores by id, read onto each hit's lane columns below: the
        // locus ramp, the BM25 score and the Hamming similarity. The locus rank
        // list is unique by construction; the BM25 and vector lists are keyed
        // by max score so a repeated id (a second stored vector for one drawer)
        // keeps its best lane score, the same rule the Lane B merge applies.
        let locusScoreByID = Dictionary(locusList.map { ($0.id, $0.score) }, uniquingKeysWith: { max($0, $1) })
        let bm25ByID = Dictionary(bm25List.map { ($0.id, $0.score) }, uniquingKeysWith: { max($0, $1) })
        let vectorByID = Dictionary(vectorList.map { ($0.id, $0.score) }, uniquingKeysWith: { max($0, $1) })
        let bm25IDs = Set(bm25ByID.keys)
        let vectorIDs = Set(vectorByID.keys)
        let extraIDs = (bm25IDs.union(vectorIDs)).subtracting(Set(locusIndex.keys))
        let extraIndex: [String: LocusKit.Drawer]
        // `extraLoadedIDs` records which extra ids physically loaded, so the drop
        // is gated on load success: an extra id that loaded but failed the frame
        // filter is dropped; one that did not load (transient/partial) is degraded.
        var extraLoadedIDs: Set<String> = []
        // Consume the test seam (single-use) unconditionally so the seam is
        // available even when extraIDs happens to be empty on a given query.
        // This allows tests to verify the failure path regardless of whether
        // all BM25/vector candidates were already in the locus index.
        let forcedHybridError = _testForceHybridGetDrawersError
        _testForceHybridGetDrawersError = nil
        if let forcedError = forcedHybridError {
            // Test seam active — DEGRADE regardless of extraIDs content.
            // The seam fires even when extraIDs is empty because the test is
            // verifying the degradation path, not a real query outcome.
            GLKLog.kit.error(
                "RecallDirector hybrid: hybrid.getDrawers degraded (forced): \(forcedError, privacy: .public)")
            glkEmit(
                name: GLKMetricName.hybridGetDrawersDegraded,
                value: 1.0,
                tags: ["estate_id": handle.estateUUID.uuidString],
                now: now
            )
            degradedStages.append("hybrid.getDrawers")
            extraIndex = [:]
        } else if !extraIDs.isEmpty {
            // Production path: frame-aware hydrate of frontier IDs from BM25/vector
            // not already in the locus index. O(candidates) by-id batch load.
            //
            // Failure DEGRADES (query survives on locus-indexed results only):
            // BM25/vector hits not in the locus index will be absent from the result.
            do {
                let filtered = try await estate.getDrawers(
                    ids: Array(extraIDs), matchingFrame: request.frame,
                    hydrationLevel: request.frame.hydrationLevel)
                extraIndex = Dictionary(uniqueKeysWithValues: filtered.admissible.map { ($0.id, $0) })
                extraLoadedIDs = filtered.loadedIDs
            } catch {
                // Frontier load DEGRADED — BM25/vector-only candidates absent from result.
                GLKLog.kit.error(
                    "RecallDirector hybrid: hybrid.getDrawers degraded: \(error, privacy: .public)")
                glkEmit(
                    name: GLKMetricName.hybridGetDrawersDegraded,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString],
                    now: now
                )
                degradedStages.append("hybrid.getDrawers")
                extraIndex = [:]
            }
        } else {
            extraIndex = [:]
        }
        var hits: [RecallHit] = []
        for (drawerID, rrfScore) in fused {
            // FRAME-FAITHFUL DROP, gated on load success: a non-locus candidate
            // that loaded but is absent from the frame-filtered extraIndex failed
            // the frame filter — drop it. Locus candidates are frame-admissible by
            // construction; a candidate that did not load (degraded) is kept.
            if locusIndex[drawerID] == nil
                && extraLoadedIDs.contains(drawerID) && extraIndex[drawerID] == nil { continue }
            let rawDrawer: LocusKit.Drawer? = locusIndex[drawerID] ?? extraIndex[drawerID]
            // Apply the caller-requested hydration level so BM25/vector-path drawers
            // honour the same bitmapOnly stripping that RecallStream applies on the
            // locus page-emission path.
            let drawer = rawDrawer.map { applyHydration($0, level: request.frame.hydrationLevel) }
            var sources: Set<RecallEvidencePath> = []
            // The locus lane is a source only when it supplied the hit: under a
            // question the locus list is empty, and a frame-admissible row that
            // entered from BM25 or the vector lane is not a locus candidate.
            if locusScoreByID[drawerID] != nil { sources.insert(.locusBitmap) }
            if bm25IDs.contains(drawerID) { sources.insert(.corpusBM25) }
            if vectorIDs.contains(drawerID) { sources.insert(.vectorHamming) }
            if sources.isEmpty { sources.insert(.locusBitmap) }

            // Per-signal lane columns: each lane's own score where that lane
            // supplied the hit, 0 where it did not. The fused `rrfScore` (or the
            // `.raw` entering-list score) lives in `final` alone and is the only
            // ranking signal; the columns are evidence for the explainer, the
            // optimizer and the reduction recipes.
            // A locus-supplied hit's ramp is `(frontierK - rank) /
            // frontierK` from `stableLocusRankList`.
            let bm25Score: Float = bm25ByID[drawerID] ?? 0
            let vectorScore: Float = vectorByID[drawerID] ?? 0
            let locusScore: Float = locusScoreByID[drawerID] ?? 0
            // Raw Hamming distance for vector-lane hits (sentinel otherwise),
            // preserved from the vector lane; the dense distance is additive
            // enrichment beside the `vector` similarity column.
            let hamming = hammingByID[drawerID] ?? RecallScoreVector.noHammingDistance
            let scoreVec = RecallScoreVector(
                locus: locusScore, bm25: bm25Score, vector: vectorScore,
                fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: rrfScore, hammingDistance: hamming
            )
            hits.append(RecallHit(id: drawerID, drawer: drawer, sources: sources,
                                  score: scoreVec, explanation: sources.map(\.rawValue).sorted()))
        }

        GLKLog.kit.debug(
            "RecallDirector hybrid: locus=\(locusList.count, privacy: .public) bm25=\(bm25List.count, privacy: .public) vector=\(vectorList.count, privacy: .public) fused=\(hits.count, privacy: .public) degraded=\(degradedStages, privacy: .public)"
        )

        // Per-lane rank capture: positions in the three pre-fusion candidate
        // lists (locus stable rank list, bm25, hamming).
        var laneRanks: [String: [String: Int]] = [:]
        for (idx, entry) in locusList.enumerated() {
            laneRanks[entry.id, default: [:]]["locus"] = idx + 1
        }
        for (idx, entry) in bm25List.enumerated() {
            laneRanks[entry.id, default: [:]]["bm25"] = idx + 1
        }
        for (idx, entry) in vectorList.enumerated() {
            laneRanks[entry.id, default: [:]]["hamming"] = idx + 1
        }

        // hybrid is locus + BM25 + Hamming only.
        return GLKRecallResult(request: request, plan: plan, unionProfile: nil, hits: hits,
                               withheldBySensitivity: stream.withheldBySensitivity,
                               degradedStages: degradedStages,
                               laneRanks: laneRanks,
                               queryLatticeAnchor: hybridSketch?.latticeAnchor)
    }
}
