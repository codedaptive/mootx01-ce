// Over 150 lines: recallUnionBest(...) is one function; splitting its body would be a logic change.
import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - unionBest: plan, fetch, compute, select

    /// The union-best recall (RECALL-PLAN-01): PLAN the needs of the
    /// request's technique (`RecallFetchPlan`), FETCH every read they name
    /// once (`recallFetch`, or the per-handle cache when a call with the same
    /// fetch key ran within the window and nothing was written since), COMPUTE
    /// the columns from the fetched record, and SELECT with the Ranker and the
    /// greedy MMR.
    ///
    /// Compute, in order:
    /// 5.6 matrix columns (fieldFit, coOccurrence, temporal) against the
    ///     browse slice's first row, under `.matrixAware` with bitmap
    ///     predicates and no question;
    /// 5.7 graph and preference columns from the registered caches;
    /// 5.8 the sub-span dense refinement (when the request turns it on);
    /// 5.85 the back-fill of the bm25, Hamming and dense columns for every row
    ///     a lane did not list, from the fetched plan-depth lexical read, the
    ///     batched engrams and the batched dense payloads;
    /// 5.9 the span column (every row when a reader needs the whole column;
    ///     otherwise the returned rows alone, after selection);
    /// 5.95 the cross column (a directive of `apply`, the developer log, or a
    ///     formula that reads it);
    /// 6–8.5 normalisation, the union profile, the adaptive weights, the
    ///     per-column budget;
    /// 9 the Ranker formula and its context (ratings for `weighted` and under
    ///     the log); 9.5 the MMR's body view and chest diversity; 10 the
    ///     Ranker with the greedy MMR and the 2N/4N tie window as selector;
    /// 10.5 the returned rows' bodies; 11 the hits and their explanations.
    internal func recallUnionBest(
        estate: LocusKit.Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        handle: EstateHandle,
        crossLimits: CrossEncoderLimits? = nil,
        recallSettings: RecallSettings,
        now: Date
    ) async throws -> GLKRecallResult {
        // PLAN and FETCH. A cached record serves the call when its key
        // matches and the generation is unchanged; the call then fetches only
        // the cells the record lacks (`fetchDelta`). An armed test seam fires
        // inside a read, so such a call neither reads from nor writes to the
        // cache.
        let weights = await unionBestLaneWeights(estate: estate, request: request)
        let laneWeight = weights.resolve
        // The BM25 list cap follows the recall effort level (frontierK at low).
        let bm25ListCap = RecallSettings.bm25ListCap(effort: recallSettings.effectiveEffort, frontierK: plan.frontierK)
        let key = unionBestFetchKey(handle: handle, request: request, frontierK: plan.frontierK,
                                    bm25ListCap: bm25ListCap, laneWeights: weights.table)
        let generation = recallGenerations[handle, default: 0]
        let cacheable = !recallSeamArmed
        let fetchPlan: RecallFetchPlan
        var f: RecallFetched
        var storable = false
        if cacheable, let cached = recallFetchCaches[handle]?.lookup(key, generation: generation, now: now) {
            f = cached
            f.reads = RecallReadCounts()
            fetchPlan = await planUnionBest(handle: handle, estate: estate, request: request, frontierK: plan.frontierK,
                                            sketch: f.sketch, laneWeight: laneWeight, key: key)
            try await fetchDelta(fetchPlan.needs, request: request, sketch: f.sketch, estate: estate,
                                 handle: handle, laneWeight: laneWeight, into: &f)
            storable = true
        } else {
            // A record is kept only when the corpus encode drain was idle at
            // fetch time: a job already queued lands its vectors without a
            // write verb, and a later call must see them.
            if cacheable, let corpus = corpusKits[handle] {
                let depth = try? await corpus.ingestQueueDepth()
                storable = depth.map { $0.pending == 0 && $0.inFlight == 0 } ?? false
            } else {
                storable = cacheable
            }
            (fetchPlan, f) = try await planAndFetchUnionBest(
                handle, request, frontierK: plan.frontierK, bm25ListCap: bm25ListCap, now: now)
        }

        var degradedStages: [String] = fetchPlan.degradedStages + f.degradedStages
        // The candidates step 5.8's sub-span window budget left unscored: their
        // dense column is the stored signal alone and the explainer says so.
        var subSpanUnscoredIDs: Set<String> = []
        let sketch = f.sketch
        let hasQueryIntent = f.hasQueryIntent
        let locusSlice = f.locusSlice
        let drawerIndex = f.drawerIndex
        let poolLoadedIDs = f.poolLoadedIDs
        let poolLoadSucceeded = f.poolLoadSucceeded
        var buffer = f.merged
        var denseCosineBySignalByID = f.denseCosineBySignalByID
        var spanHitsByID: [String: SpanRerankHit] = [:]
        let logPath = developerLogPath(for: handle, door: request.door)

        // The dense signals that were dark for this question, counted on
        // every call (a cached record's included).
        for dark in f.denseDarkSignals {
            glkEmit(name: GLKMetricName.denseLaneDark, value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString, "reason": dark.reason, "model_id": dark.modelID],
                    now: now)
        }

        // The lanes that supplied candidates, for the agreement normaliser
        // over the five supply lanes. The locus lane counts only without a
        // question (under one it supplies nothing, ruling 2026-09-28).
        var primarySourceCount = hasQueryIntent ? 0 : 1
        if !f.graphHits.isEmpty { primarySourceCount += 1 }
        if !f.bm25Hits.isEmpty { primarySourceCount += 1 }
        if !f.vectorHits.isEmpty { primarySourceCount += 1 }
        if !f.denseHits.isEmpty { primarySourceCount += 1 }

        // The selected technique's formula and parameters (the Shape's, else
        // the door's by-door nibble, else the manifest's, else the scoring
        // strategy's default; `RecallFetchPlan.make`).
        let resolvedFormula = fetchPlan.selectedTechnique.formula
        let formulaParameters = fetchPlan.selectedTechnique.parameters

        // Step 5.6 — matrix columns, per candidate, against the anchor: the
        // browse slice's first row. The anchor is a query signature only when
        // the frame carries bitmap predicates (the first row then satisfies
        // the query's own field values) and there is no question (under one
        // the slice is empty: the newest row is never a reference, ruling
        // 2026-09-28). With no anchor the columns stay 0 and step 8.5
        // excludes them as empty.
        if request.scoring == .matrixAware, let matrix = matrixTiers[handle], !sketch.bitmapPredicates.isEmpty {
            let scorer = RecallMatrixScorer()
            let queryCoords: [MatrixValueCoord] = locusSlice.first.map { matrixCoordsFor(drawer: $0) } ?? []
            // "decayed" reads the §8.13 exp-decayed projections; anything else
            // walks the canonical counts.
            let useDecayed = request.recallShape?.matrixWeighting == "decayed"
            for i in 0..<buffer.count {
                let candidateCoords = drawerIndex[buffer.ids[i]].map { matrixCoordsFor(drawer: $0) } ?? []
                buffer.fieldFit[i] = scorer.fieldFit(
                    queryCoords: queryCoords, candidateCoords: candidateCoords, matrix: matrix)
                buffer.coOccurrence[i] = useDecayed
                    ? scorer.coOccurrenceDecayed(queryCoords: queryCoords, candidateCoords: candidateCoords, matrix: matrix)
                    : scorer.coOccurrence(queryCoords: queryCoords, candidateCoords: candidateCoords, matrix: matrix)
                buffer.temporal[i] = useDecayed
                    ? scorer.temporalDecayed(queryCoords: queryCoords, candidateCoords: candidateCoords,
                                             activeLags: MatrixTier.lagBuckets, matrix: matrix)
                    : scorer.temporal(queryCoords: queryCoords, candidateCoords: candidateCoords,
                                      activeLags: MatrixTier.lagBuckets, matrix: matrix)
            }
        }

        // Step 5.7 — graph and preference columns from the caches the
        // dreaming and training cycles register (0 without a cache: no prior).
        if let graphCache = graphCaches[handle] {
            for i in 0..<buffer.count { buffer.graph[i] = graphCache.graphScore(for: buffer.ids[i]) }
        }
        if let prefStore = preferenceStores[handle] {
            for i in 0..<buffer.count { buffer.preference[i] = prefStore.preferenceScore(for: buffer.ids[i]) }
        }

        // Step 5.8 — sub-span dense refinement, off unless the request turns
        // it on (an additive-cost stage, ruling 2026-09-07), under
        // `.matrixAware`, with a corpus and query text. This coordinator's
        // `subSpanBudget` (the CorpusKit default unless a test lowered the
        // window count) bounds the work; candidates are served in priority
        // order (bm25 descending, then Hamming similarity descending, then id
        // ascending). Max-cosine blend: a sub-span can only
        // raise the dense column.
        if request.subSpanScoring == .on, request.scoring == .matrixAware, let corpus = corpusKits[handle],
           let text = sketch.queryText, !text.isEmpty, buffer.count > 0 {
            let priority = (0..<buffer.count).sorted { a, b in
                if buffer.bm25[a] != buffer.bm25[b] { return buffer.bm25[a] > buffer.bm25[b] }
                if buffer.vector[a] != buffer.vector[b] { return buffer.vector[a] > buffer.vector[b] }
                return buffer.ids[a] < buffer.ids[b]
            }
            let outcome = await corpus.scoreSubSpans(
                query: text, candidateIDs: priority.map { buffer.ids[$0] }, budget: subSpanBudget)
            for i in 0..<buffer.count {
                if let subSpan = outcome.scores[buffer.ids[i]] { buffer.dense[i] = max(buffer.dense[i], subSpan) }
            }
            if outcome.truncated {
                degradedStages.append("subSpan.budget")
                subSpanUnscoredIDs.formUnion(outcome.unscoredIDs)
            }
        }

        // Step 5.85 — BACK-FILL: every lane's value for every row (ruling
        // 2026-09-29). A row one lane proposed would carry 0 in the others'
        // columns, which reads as "low similarity" when it means "not
        // fetched", so each column is measured for every row the lane did not
        // list: `bm25` from the plan-depth lexical read; `vector` from the
        // row's stored engram (one batched read) with the Shape's binary
        // metric, the value the lane's own hits carry; `dense` from the
        // stored whole-record payloads (one batched read per signal) folded
        // as the lane folds its hits (forwarding signals only, max over
        // signals, `(cosine + 1) / 2`, 2 dp). `sourceMask` still records the
        // proposals.
        if buffer.count > 0 {
            for i in 0..<buffer.count where buffer.bm25[i] == 0 {
                if let score = f.lexicalScoreByID[buffer.ids[i]] { buffer.bm25[i] = score }
            }
            if let engram = sketch.queryEngram, vectorStores[handle] != nil, corpusKits[handle] != nil {
                let jaccard: Bool = { if case .binary(.jaccard) = binaryMetric(for: request.recallShape) { return true }; return false }()
                for i in 0..<buffer.count where buffer.hammingDistance[i] == RecallScoreVector.noHammingDistance {
                    guard let stored = f.engramByID[buffer.ids[i]] else { continue }
                    if jaccard {
                        // The lane's Jaccard hits carry `distance = round(jd × 256)`
                        // and `sim = 1 − jd`; the back-fill writes the same pair.
                        let similarity = Float(EngramLib.jaccardSimilarities(probe: engram, candidates: [stored])[0])
                        buffer.hammingDistance[i] = Int(((1 - Double(similarity)) * 256).rounded())
                        buffer.vector[i] = max(buffer.vector[i], similarity)
                    } else {
                        let distance = EngramLib.distance(engram, stored)
                        buffer.hammingDistance[i] = distance
                        buffer.vector[i] = max(buffer.vector[i], Float(256 - distance) / 256.0)
                    }
                }
            }
            if corpusKits[handle] != nil, let text = sketch.queryText, !text.isEmpty {
                // The rows still at 0 after the sub-span refinement; the
                // fetched payloads cover every row the dense lane left at 0.
                let unfilled = Set((0..<buffer.count).filter { buffer.dense[$0] == 0 }.map { buffer.ids[$0] })
                if !unfilled.isEmpty {
                    let antiSimilar = request.recallShape?.antiSimilarLanes ?? []
                    var bestByID: [String: Float] = [:]
                    for entry in f.denseFill {
                        let key = "dense:\(entry.modelID)"
                        // A forwarding signal raises the column; an excluded or
                        // suppressed one, or an anti-similar lane, never does.
                        guard laneWeight(key) > 0, !antiSimilar.contains(key) else { continue }
                        for (id, similarity) in entry.similarities where unfilled.contains(id) {
                            let normalised = max(0, min(1, (similarity + 1) / 2))
                            #if MOOTX01_DEVELOPER
                            denseCosineBySignalByID[id, default: [:]][entry.modelID] = normalised
                            #endif
                            bestByID[id] = max(bestByID[id] ?? 0, normalised)
                        }
                    }
                    for i in 0..<buffer.count where buffer.dense[i] == 0 {
                        if let best = bestByID[buffer.ids[i]] { buffer.dense[i] = (best * 100).rounded() / 100 }
                    }
                }
            }
        }

        // Step 5.9 — the SPAN column (Encoder Rerank Program, sheet §8, ruled
        // 2026-09-29): the registered span encoder's best span cosine, an
        // atomic column fused into no other lane, while an encoder is
        // registered, the query has text and `signal:encoder` is not 0. Every
        // row is scored when a reader needs the whole column (the plan's span
        // cell: the formula, the log, the `.matrixAware` budget or the cross
        // pool); otherwise only the returned rows are, after selection, for
        // their evidence (a row's best span does not depend on any other
        // row). A failed encode or row read records `spanRerank` and leaves
        // the column unscored (sheet §7).
        let spanStageRuns = spanRerankSources[handle] != nil && buffer.count > 0
            && sketch.queryText?.isEmpty == false && laneWeight(RecallShape.SignalKey.encoder) != 0
        let spanPoolWide = spanStageRuns && fetchPlan.needs.fill.contains(.span)
        if spanPoolWide {
            if f.spanFailed {
                degradedStages.append("spanRerank")
            } else {
                let inputs = (0..<buffer.count).map { i in
                    let rank = buffer.laneRank["bm25"]?[i] ?? 0
                    return SpanRerankInput(itemID: buffer.ids[i], bm25Rank: rank > 0 ? rank : Int.max / 2)
                }
                for hit in SpanRerankStage.score(head: inputs, queryVector: f.spanQueryVector ?? [], rows: f.spanRowsByID) {
                    guard let idx = buffer.idToIndex[hit.itemID] else { continue }
                    buffer.span[idx] = hit.cosine
                    spanHitsByID[hit.itemID] = hit
                }
                buffer.recordLaneOrder("span", scores: buffer.span)
            }
        }

        // Step 5.95 — the CROSS column: the pair classifier's best logit per
        // row, an atomic column. Scored under a directive of `apply`, under
        // the developer log, or when the selected formula reads it; otherwise
        // not scored (logged as null) and no scorer loads. The pool is the
        // frame-admissible rows in the server's candidate pick order
        // (`CrossEncoderStage.poolOrder`: raw score, or best lane rank under
        // `legacy`), cut at the limits' pool (the recall effort level's, or
        // the manifest `cross_encoder_pool`); the bodies are the `.full`
        // pool's, or one body read of the pool rows otherwise.
        var crossReport: CrossEncoderReport? = nil
        var crossEligible: Set<String>? = nil
        let crossApplied = request.rerankDirective?.action == .apply
        let crossWanted = crossApplied || logPath != nil || resolvedFormula.readsCross(parameters: formulaParameters)
        if let directive = request.rerankDirective ?? (crossWanted ? RerankDirective.apply(reason: "column") : nil) {
            if directive.action == .apply, buffer.count > 0, poolLoadSucceeded {
                let profile = Self.packagedCrossEncoderProfiles[directive.profileID]
                // A column scored for a formula (no caller directive, so
                // `crossLimits` is nil) takes the manifest's pool and head
                // like a routed apply does, so a deepening pass can widen the
                // formula's slice through `cross_encoder_pool` / `_head`
                // without a directive. The strict transcript
                // recipe keeps its frozen limits below.
                let provisionedLimits: CrossEncoderLimits? =
                    if let p = profile, crossLimits == nil, directive.requirement != .strictTranscript {
                        await provisionedCrossEncoderLimits(profile: p, effort: recallSettings.effectiveEffort, for: handle)
                    } else { nil }
                let limits: CrossEncoderLimits? = profile.map { p in
                    #if MOOTX01_DEVELOPER
                    // Developer mode with a log configured: the WHOLE pool is
                    // scored (bounded by the ceiling) so every logged row
                    // carries its cross logit for the formula research.
                    if logPath != nil {
                        let whole = min(buffer.count, CrossEncoderLimits.poolCeiling)
                        return CrossEncoderLimits(pool: whole, head: whole, spans: p.spans)
                    }
                    #endif
                    // Without director limits (the column wanted by the
                    // formula or the log, no apply directive) the stage runs
                    // the manifest's limits over the effort level's
                    // (`provisionedLimits`), else the effort level's own; low
                    // is the profile's.
                    return directive.requirement == .strictTranscript
                        ? CrossEncoderLimits(profile: .minilmL6)
                        : crossLimits ?? provisionedLimits ?? CrossEncoderLimits(effort: recallSettings.effectiveEffort)
                }
                // The rows the pool may take: frame-admissible, with every
                // lane's rank (span included; `bm25` is the plan-depth
                // lexical rank) and the raw score before normalisation.
                let poolRows = (0..<buffer.count).filter { drawerIndex[buffer.ids[$0]] != nil }.map { i in
                    CrossEncoderStage.PoolRow(
                        id: buffer.ids[i],
                        laneRanks: buffer.laneRank.compactMapValues { ranks in ranks[i] > 0 ? ranks[i] : nil },
                        raw: buffer.final[i])
                }
                let ordered = CrossEncoderStage.poolOrder(poolRows, pick: recallSettings.effectivePick)
                let poolIndices = ordered.prefix(limits?.pool ?? 0).compactMap { buffer.idToIndex[$0] }
                let poolIDs = poolIndices.map { buffer.ids[$0] }
                if request.frame.hydrationLevel != .full {
                    try? await fetchBodies(poolIDs, estate: estate, into: &f)
                }
                let candidates: [RecallHit] = poolIndices.map { i in
                    let id = buffer.ids[i]
                    let drawer = drawerIndex[id].map { withContent($0, f.bodyByID[id] ?? "") }
                    return RecallHit(id: id, drawer: drawer, sources: [], score: .locus(0), explanation: [])
                }
                // Whole-pool scoring for the developer signal log is a bulk lane
                // (`encoder.bulk_compute_unit`); the applied rerank is the recall lane.
                var crossLane = EncoderLane.recall
                #if MOOTX01_DEVELOPER
                if logPath != nil { crossLane = .bulk }
                #endif
                let stage = await scoreCrossColumn(
                    handle: handle, request: request, directive: directive,
                    profile: profile, limits: limits, candidates: candidates, now: now, lane: crossLane)
                for (id, logit) in stage.logits {
                    if let idx = buffer.idToIndex[id] { buffer.cross[idx] = logit }
                }
                buffer.recordLaneOrder("cross", scores: buffer.cross)
                crossReport = stage.report
                crossEligible = stage.eligible
                if stage.degraded { degradedStages.append(CrossEncoderStage.degradedStage) }
            } else if directive.action != .apply {
                crossReport = .bypassed(directive)
            }
        }

        // Step 6 — normalise score columns to [0, 1].
        buffer.normalizeFinals()

        // Step 7 — the union profile.
        let profile = RecallUnionProfile.compute(from: buffer, primarySourceCount: max(primarySourceCount, 1))

        // Step 8 — adaptive weights from the query and the profile (the MMR's
        // λ reads their diversity for every scoring strategy).
        let weightsAdaptive = RecallWeights.adaptive(for: sketch, profile: profile)

        // Step 8.5 — the per-column budget (COL-1): a `signal:*` key at 0
        // excludes a column and an empty column store is excluded
        // automatically; the excluded budget is redistributed over the rest.
        let budget = RecallSignalBudget.resolve(
            weights: weightsAdaptive,
            signalWeight: laneWeight,
            absentColumns: absentSignalColumns(
                in: buffer, hasMatrix: matrixTiers[handle] != nil,
                hasQueryText: sketch.queryText?.isEmpty == false))
        if !budget.excluded.isEmpty {
            GLKLog.kit.debug(
                "RecallDirector unionBest: excluded scoring columns \(budget.excluded.map(\.rawValue).sorted(), privacy: .public)")
        }

        // Step 9 — the Ranker formula and its context. `.rrf` has no distinct
        // fusion on unionBest and falls back to the selected formula
        // (`unionBest.rrf`). A directive of `apply` whose stage scored lets
        // the cross column decide (`crossRerank`).
        if request.scoring == .rrf {
            GLKLog.kit.debug(
                "RecallDirector unionBest: rrf requested but no distinct RRF fusion in this lane — degraded to raw (buffer.final)")
            glkEmit(name: GLKMetricName.unionBestRRFFallback, value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString], now: now)
            degradedStages.append("unionBest.rrf")
        }
        let formula: RecallFormula = (crossApplied && crossReport?.status == .applied) ? .crossRerank : resolvedFormula
        // The tournament ratings and the isPinned flag (feature-flag bit 16):
        // the `weighted` formula's inputs, and under the developer log every
        // row's, so the log's `weighted` score is the live one.
        var ratings = [Float](repeating: 0, count: buffer.count)
        var pinned = [Bool](repeating: false, count: buffer.count)
        if formula == .weighted || logPath != nil {
            for i in 0..<buffer.count {
                ratings[i] = f.ratingByID[buffer.ids[i]] ?? 0
                pinned[i] = drawerIndex[buffer.ids[i]]?.hasFeatureFlag(.isPinned) == true
            }
        }
        // The `rrf` formula fuses every lane the rows carry a rank for.
        let rankContext = RecallRankContext(
            formula: formula, parameters: formulaParameters, scoring: request.scoring,
            query: request.queryText ?? "", budget: budget, laneWeight: laneWeight,
            denseDiscriminationFactor: f.denseDiscriminationFactor, pinned: pinned, rating: ratings,
            rrfLanes: RecallCandidateBuffer.laneRankKeys, logPath: logPath,
            logRunID: developerLogRunID(for: handle), denseSignals: denseCosineBySignalByID)

        // Step 9.5 — the MMR's body view. Under a `.full` frame the pool's
        // bodies (the shingle similarity reads them); every other level runs
        // the MMR on the source-mask Jaccard proxy. Frame-excluded rows never
        // enter the view (RD-01 §F1).
        var mmrContentByID: [String: String] = [:]
        if case .full = request.frame.hydrationLevel {
            let forcedMMRError = _testForceMMRHydrationError
            _testForceMMRHydrationError = nil
            if let forcedError = forcedMMRError {
                GLKLog.kit.error(
                    "RecallDirector unionBest: pool.hydrateBodies.mmr degraded: \(forcedError, privacy: .public)")
                glkEmit(name: GLKMetricName.poolHydrateBodiesMMRDegraded, value: 1.0,
                        tags: ["estate_id": handle.estateUUID.uuidString], now: now)
                degradedStages.append("pool.hydrateBodies.mmr")
            } else {
                for id in drawerIndex.keys { if let body = f.bodyByID[id] { mmrContentByID[id] = body } }
            }
        }

        // Shingle each body ONCE under the budget (`unionBestMMRShingles`);
        // an empty body builds no set and the MMR reads a missing set as
        // "content unavailable → sourceMask Jaccard". Chest-aware diversity
        // (ADR-027 D3): two candidates in one container score 1.0 when the
        // request or the estate preference `chest_recall_diversity` says so.
        let chestDiversity = request.chestDiversity ?? (f.chestDiversityPreference == EstatePreferenceValue.on.rawValue)
        let mmrContainerByID: [String: String] = chestDiversity
            ? Dictionary(uniqueKeysWithValues: drawerIndex.map { ($0.key, $0.value.parentNodeId.lowercased()) })
            : [:]
        var mmrShinglesByID: [String: Set<String>] = [:]
        if !mmrContentByID.isEmpty {
            let view = Self.unionBestMMRShingles(bodies: (0..<buffer.count).map { mmrContentByID[buffer.ids[$0]] })
            mmrShinglesByID.reserveCapacity(mmrContentByID.count)
            for i in 0..<buffer.count { if let set = view.sets[i] { mmrShinglesByID[buffer.ids[i]] = set } }
            if view.truncated { degradedStages.append("unionBest.mmrBudget") }
        }

        // Step 10 — the Ranker: the formula scores every slot, the greedy MMR
        // with the windowed tie resolution selects, and the signal log (when
        // configured) is written with every technique's score and rank.
        // The selector reads immutable views: the late span step below
        // writes the returned rows' span column on `buffer` afterwards.
        let rows = buffer
        let contentView = mmrContentByID
        let (scores, rankedRows) = RecallRanker.rank(
            rows: rows, context: rankContext, techniques: fetchPlan.techniques
        ) { scores in
            // λ = clamp(0.7 − (diversity − 0.1) × 0.5, 0.5, 0.9). The similarity
            // term is scaled by ρ (the budget's redistribution under
            // `.matrixAware`, 1.0 otherwise) so the admission decision is
            // invariant under column exclusion (COL-2).
            let lambda: Float = min(0.9, max(0.5, 0.7 - (weightsAdaptive.diversity - 0.1) * 0.5))
            let similarityScale: Float = request.scoring == .matrixAware ? budget.redistribution : 1.0
            var maxSim = [Float](repeating: 0, count: rows.count)
            var selected: [Int] = []
            // Frame-admissible rows only; on a failed pool load every row.
            var unselected: Set<Int> = poolLoadSucceeded
                ? Set(rows.ids.indices.filter { drawerIndex[rows.ids[$0]] != nil })
                : Set(0..<rows.count)
            // A strict transcript directive returns eligible transcript rows only.
            if let crossEligible { unselected = unselected.filter { crossEligible.contains(rows.ids[$0]) } }
            // One MMR pick: argmax of λ·score − (1−λ)·ρ·maxSim as a TOTAL order
            // (`unselected` iterates in hash order): ties go to the lower
            // content, else the lower id; then maxSim is updated from the pick.
            func pick() {
                var bestIdx = -1
                var bestMMR = -Float.greatestFiniteMagnitude
                for i in unselected {
                    let mmrScore = lambda * scores[i] - (1 - lambda) * similarityScale * maxSim[i]
                    if bestIdx == -1 || mmrScore > bestMMR
                        || (mmrScore == bestMMR
                            && (contentView[rows.ids[i]] ?? rows.ids[i])
                                < (contentView[rows.ids[bestIdx]] ?? rows.ids[bestIdx])) {
                        bestMMR = mmrScore
                        bestIdx = i
                    }
                }
                selected.append(bestIdx)
                unselected.remove(bestIdx)
                let shinglesBest = mmrShinglesByID[rows.ids[bestIdx]]
                for i in unselected {
                    let sim: Float
                    if chestDiversity, let cBest = mmrContainerByID[rows.ids[bestIdx]],
                       mmrContainerByID[rows.ids[i]] == cBest {
                        sim = 1.0
                    } else if let shinglesBest, let shinglesI = mmrShinglesByID[rows.ids[i]] {
                        sim = ShingleSimilarity.similarity(shinglesBest, shinglesI)
                    } else {
                        sim = glkSourceMaskJaccard(rows.sourceMask[bestIdx], rows.sourceMask[i])
                    }
                    if sim > maxSim[i] { maxSim[i] = sim }
                }
            }
            // WINDOWED TIE RESOLUTION (DECISION_SCORE_TRANSPARENT_ORDERING
            // 2026-08-24, ruling 1): fill the 2N working view; widen to 4N when
            // a tie straddles the presentation cut, continuing from the same
            // state.
            let workLimit2N = min(request.limit.saturatingMultiplied(by: 2), rows.count)
            while selected.count < workLimit2N, !unselected.isEmpty { pick() }
            // Presentation order: score DESC, subject ASC (nil subject as "").
            // Exact (score, subject) equals keep an unspecified mutual order
            // BY DESIGN (ruling 3).
            let presentationBefore: (Int, Int) -> Bool = { i, j in
                if scores[i] != scores[j] { return scores[i] > scores[j] }
                return (drawerIndex[rows.ids[i]]?.subject ?? "") < (drawerIndex[rows.ids[j]]?.subject ?? "")
            }
            let sorted2N = selected.sorted(by: presentationBefore)
            let presentationCut = min(request.limit, sorted2N.count)
            guard sorted2N.count > request.limit,
                  scores[sorted2N[presentationCut - 1]] == scores[sorted2N[presentationCut]] else {
                return Array(sorted2N[0..<presentationCut])
            }
            let workLimit4N = min(request.limit.saturatingMultiplied(by: 4), rows.count)
            while selected.count < workLimit4N, !unselected.isEmpty { pick() }
            let sorted4N = selected.sorted(by: presentationBefore)
            let tiedScore = scores[sorted2N[presentationCut - 1]]
            if let breakAt = sorted4N.firstIndex(where: { scores[$0] < tiedScore }) {
                // The tie group ends inside 4N: return the whole group.
                return Array(sorted4N[0..<breakAt])
            } else if unselected.isEmpty {
                // The pool is exhausted: every row is equally valid.
                return sorted4N
            }
            // The tie extends past 4N with rows left: return the determinate
            // prefix above the tie group and say so.
            degradedStages.append("tie.nonDeterminate")
            return Array(sorted4N[0..<(sorted4N.firstIndex(where: { scores[$0] == tiedScore }) ?? 0)])
        }
        let selected = rankedRows.map(\.index)
        let selectedIDs = selected.map { buffer.ids[$0] }

        // The span column for the returned rows, when no reader needed it for
        // every row: the returned hits carry their best span either way.
        if spanStageRuns && !spanPoolWide && !selectedIDs.isEmpty {
            await fetchSpanRows(ids: selectedIDs, sketch: sketch, handle: handle, laneWeight: laneWeight, into: &f)
            if f.spanFailed {
                degradedStages.append("spanRerank")
            } else {
                let inputs = selected.map { i -> SpanRerankInput in
                    let rank = buffer.laneRank["bm25"]?[i] ?? 0
                    return SpanRerankInput(itemID: buffer.ids[i], bm25Rank: rank > 0 ? rank : Int.max / 2)
                }
                for hit in SpanRerankStage.score(head: inputs, queryVector: f.spanQueryVector ?? [], rows: f.spanRowsByID) {
                    guard let idx = buffer.idToIndex[hit.itemID] else { continue }
                    buffer.span[idx] = hit.cosine
                    spanHitsByID[hit.itemID] = hit
                }
            }
        }

        // Step 10.5 — the returned rows' bodies: the `.full` view, one body
        // read for a `.structured` caller, none for `.bitmapOnly` (stripped).
        // A failed read leaves `.structured` hits with empty content.
        var returnedContentByID: [String: String] = [:]
        switch request.frame.hydrationLevel {
        case .full:
            returnedContentByID = mmrContentByID
        case .structured:
            let forcedReturnError = _testForceReturnHydrationError
            _testForceReturnHydrationError = nil
            do {
                if let forcedError = forcedReturnError { throw forcedError }
                try await fetchBodies(selectedIDs, estate: estate, into: &f)
                for id in selectedIDs { if let body = f.bodyByID[id] { returnedContentByID[id] = body } }
            } catch {
                GLKLog.kit.error(
                    "RecallDirector unionBest: pool.hydrateBodies.return degraded: \(error, privacy: .public)")
                glkEmit(name: GLKMetricName.poolHydrateBodiesReturnDegraded, value: 1.0,
                        tags: ["estate_id": handle.estateUUID.uuidString], now: now)
                degradedStages.append("pool.hydrateBodies.return")
                returnedContentByID = [:]
            }
        case .bitmapOnly:
            break
        }

        // Step 11 — the hits in presentation order with their explanations.
        let explainer = RecallExplainer()
        var hits: [RecallHit] = []
        hits.reserveCapacity(selected.count)
        for idx in selected {
            let id = buffer.ids[idx]
            // RECALL-HYGIENE: a row that loaded but failed the frame filter is
            // dropped; a row that did not load is a ghost when the pool load
            // succeeded (dropped) and survives when it failed (degraded path).
            if drawerIndex[id] == nil {
                let isFrameFiltered = poolLoadedIDs.contains(id)
                if isFrameFiltered || poolLoadSucceeded { continue }
            }
            // The late body on the pool drawer, then the caller's level.
            let drawer = drawerIndex[id].map {
                applyHydration(withContent($0, returnedContentByID[id] ?? ""), level: request.frame.hydrationLevel)
            }
            var sources: Set<RecallEvidencePath> = []
            let mask = buffer.sourceMask[idx]
            if mask & RecallCandidateBuffer.bitLocusBitmap  != 0 { sources.insert(.locusBitmap) }
            if mask & RecallCandidateBuffer.bitLocusGraph   != 0 { sources.insert(.locusGraph) }
            if mask & RecallCandidateBuffer.bitCorpusBM25   != 0 { sources.insert(.corpusBM25) }
            if mask & RecallCandidateBuffer.bitVectorHamming != 0 { sources.insert(.vectorHamming) }
            if mask & RecallCandidateBuffer.bitVectorDense  != 0 { sources.insert(.vectorDense) }
            if sources.isEmpty { sources.insert(.locusBitmap) }
            // Every column onto the score vector; `final` is the Ranker's score.
            let sv = RecallScoreVector(
                locus: buffer.locus[idx], bm25: buffer.bm25[idx], vector: buffer.vector[idx],
                fieldFit: buffer.fieldFit[idx], coOccurrence: buffer.coOccurrence[idx],
                temporal: buffer.temporal[idx], graph: buffer.graph[idx], preference: buffer.preference[idx],
                redundancyPenalty: 0, final: scores[idx], hammingDistance: buffer.hammingDistance[idx],
                dense: buffer.dense[idx], span: buffer.span[idx], cross: buffer.cross[idx])
            let spanHit = spanHitsByID[id]
            let bareHit = RecallHit(id: id, drawer: drawer, sources: sources, score: sv, explanation: [], spanHit: spanHit)
            // The agreement bonus only the `weighted` formula adds.
            let agreementEarned: Float = rankContext.formula == .weighted
                ? budget.agreement * RecallRanker.agreementBonus * Float(buffer.sourceMask[idx].nonzeroBitCount) / 5.0
                : 0
            var explanationLines = explainer.explain(hit: bareHit, sketch: sketch, plan: plan, scoring: request.scoring,
                                                     agreement: agreementEarned,
                                                     subSpanUnscored: subSpanUnscoredIDs.contains(id))
            // Per-signal dense provenance: the signals whose index ranked this row.
            if let voters = f.denseSignalsByID[id], !voters.isEmpty {
                explanationLines.append("denseSignals: " + voters.map { "vectorDense:\($0)" }.joined(separator: ", "))
            }
            hits.append(RecallHit(id: id, drawer: drawer, sources: sources, score: sv,
                                  explanation: explanationLines, spanHit: spanHit))
        }

        GLKLog.kit.debug(
            "RecallDirector unionBest: locus=\(locusSlice.count, privacy: .public) bm25=\(f.bm25Hits.count, privacy: .public) spanHits=\(spanHitsByID.count, privacy: .public) vector=\(f.vectorHits.count, privacy: .public) selected=\(hits.count, privacy: .public) denseLane=\(f.denseLaneExplainerTag ?? "active", privacy: .public) degraded=\(degradedStages, privacy: .public)")

        // Keep the record for a later call of the same key: never one a read
        // failed in, and only while no write landed since the fetch began.
        lastRecallReadCounts[handle] = f.reads
        if storable, !f.transientFailure, recallGenerations[handle, default: 0] == generation {
            recallFetchCaches[handle, default: RecallFetchCache()].store(key, f, generation: generation, now: now)
        }

        // The sensitivity-withheld count: the frame scan's when it ran (a
        // browse, or a named scope), else the question's candidates' (every
        // lane's uncut ids, each once, from the fetch's pool load; 0 when the
        // pool load failed).
        return GLKRecallResult(request: request, plan: plan, unionProfile: profile, hits: hits,
                               withheldBySensitivity: f.scanRan ? f.scanWithheld : f.poolWithheld,
                               denseLaneStatus: f.denseLaneExplainerTag, degradedStages: degradedStages,
                               laneRanks: f.laneRanks, queryLatticeAnchor: sketch.latticeAnchor,
                               crossEncoder: crossReport)
    }
}
