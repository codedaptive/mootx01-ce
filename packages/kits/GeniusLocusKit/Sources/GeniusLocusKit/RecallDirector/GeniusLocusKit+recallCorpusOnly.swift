// Over 150 lines: recallCorpusOnly(...) is one function; splitting its body would be a logic change.
import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - corpusOnly lane

    /// Execute a recall through the BM25 keyword and Hamming vector lanes only.
    ///
    /// Flow:
    /// 1. Compile a `RecallQuerySketch` — embeds query text into `queryEngram`.
    /// 2. BM25 top-`frontierK` via `Corpus.bm25TopKBySource` (source-keyed).
    /// 3. Hamming top-`frontierK` via `VectorStore.findNearest`.
    /// 4. RRF-fuse both ranked lists (`k=60`, content-derived stable key tie-break).
    /// 5. Hydrate top-`request.limit` hits from the estate.
    ///
    /// When no corpus is registered:
    /// - `.failClosed` → throws `recallLaneUnavailable(.corpus)`.
    /// - `.allowDegraded` → degrades to `locusOnly` with updated plan mode,
    ///   recording `corpusOnly.degraded` and the scoring fallback under its
    ///   corpusOnly stage name.
    internal func recallCorpusOnly(
        estate: LocusKit.Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        handle: EstateHandle,
        now: Date
    ) async throws -> GLKRecallResult {
        guard let corpus = corpusKits[handle] else {
            if request.fallback == .allowDegraded {
                let degradedPlan = RecallPlan(
                    effectiveMode: .locusOnly,
                    frontierK: plan.frontierK,
                    weights: plan.weights
                )
                GLKLog.kit.debug("RecallDirector corpusOnly: no corpus registered — degrading to locusOnly")
                // Run the locusOnly delegate. Its result carries a
                // "locusOnly.matrixAware" or "locusOnly.discriminative" stage
                // when the request uses that scoring — but the caller asked for
                // corpusOnly, and the no-corpus path keeps the requested mode's
                // stage name (GENIUSLOCUSKIT_SPEC § FAIL_LOUD). The delegate's fallback
                // metric stays the locusOnly one, as in the Rust port.
                let inner = try await recallLocusOnly(
                    estate: estate, request: request, plan: degradedPlan, handle: handle, now: now)
                // Remap stage labels from the inner locusOnly call to their
                // corpusOnly equivalents so the caller sees accurate vocabulary:
                //   "corpusOnly.degraded" — always present; signals the corpus
                //     lane was unavailable and execution fell back to locusOnly.
                //   "corpusOnly.matrixAware" / "corpusOnly.discriminative" —
                //     replace "locusOnly.matrixAware" / "locusOnly.discriminative"
                //     when that scoring was requested.
                let remappedStages: [String] = inner.degradedStages.map { stage in
                    switch stage {
                    case "locusOnly.matrixAware": return "corpusOnly.matrixAware"
                    case "locusOnly.discriminative": return "corpusOnly.discriminative"
                    default: return stage
                    }
                }
                return inner.replacing(
                    degradedStages: ["corpusOnly.degraded"] + remappedStages)
            }
            throw GeniusLocusKitError.recallLaneUnavailable(.corpus)
        }

        // Accumulates the names of stages that encountered a recoverable error.
        // Populated below; carried through to GLKRecallResult.degradedStages.
        var degradedStages: [String] = []

        let sketch = await compileSketch(
            from: request, corpus: corpus, handle: handle, now: now, degradedStages: &degradedStages)

        // BM25 lane: top-frontierK source-level hits from the keyword index.
        var bm25List: [(id: String, score: Float)]
        if let text = sketch.queryText, !text.isEmpty {
            let hits = try await corpus.bm25TopKBySource(query: text, limit: plan.frontierK)
            bm25List = hits.map { (id: $0.sourceID, score: $0.score) }
        } else {
            bm25List = []
        }

        // Vector lane: top-frontierK Hamming nearest-neighbour hits. Both lanes
        // read through `LiveContentFilter`, so a CorpusKit-tombstoned drawer
        // leaves before the cut and the read widens to fill frontierK.
        //
        // Lane A ("random-indexing-v1", RI binary) and Lane B
        // ("distillation-features-v1", structural fingerprint) both contribute
        // to vectorList. Results are merged by max-score deduplication: a drawer
        // hit by both lanes keeps the higher Hamming similarity score.
        var vectorList: [(id: String, score: Float)] = []
        // Raw integer Hamming distance per drawer id (0…256), preserved alongside
        // the normalized score so the returned hit can expose it. The normalized
        // score still drives RRF ranking; this map is additive enrichment.
        // Lane A distances are stored here; Lane B distances are not separately
        // tracked (Lane B's role is contrastive ranking, not raw-distance reporting).
        var hammingByID: [String: Int] = [:]
        if let engram = sketch.queryEngram, let store = vectorStores[handle] {
            // Lane A — RI binary Hamming search.
            let modelID = await corpus.modelID
            // Consume the test seam (single-use: the seam error is taken once
            // and the property is cleared so subsequent calls behave normally).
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
                // Convert Hamming distance to a score: score = 1 - distance/256.
                // Distance 0 (identical) → score 1.0; distance 256 → score 0.0.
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
                    "RecallDirector corpusOnly: corpus.tombstones read failed in the Hamming lane: \(error, privacy: .public)")
                if !degradedStages.contains("corpus.tombstones") {
                    degradedStages.append("corpus.tombstones")
                }
                // vectorList stays []
            case .failure(let error):
                // Lane A DEGRADED — query survives on BM25 only (Lane B may still
                // contribute below if fingerprint entries exist).
                GLKLog.kit.error(
                    "RecallDirector corpusOnly: vectorHamming.findNearest degraded: \(error, privacy: .public)")
                glkEmit(
                    name: GLKMetricName.vectorHammingDegraded,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString, "lane": "corpusOnly"],
                    now: now
                )
                degradedStages.append("vectorHamming.findNearest")
                // vectorList stays []
            }
            // else: vectorList stays []
        }
        // Lane B — structural fingerprint ("distillation-features-v1").
        // Queries the per-drawer structural fingerprints the encode rider writes
        // (`writeStructuralFingerprint`). Drawers not yet encoded have no lane
        // entry and are absent from fpMatches — they contribute zero
        // candidates, never a penalty (dark-lane safety).
        // nil queryFingerprint (query had no structural features) skips this block.
        if let fp = sketch.queryFingerprint, let store = vectorStores[handle] {
            do {
                let fpMatches = try await liveContentFilter(for: handle).nearest(
                    in: store, probe: fp, modelID: "distillation-features-v1", limit: plan.frontierK,
                    metric: binaryMetric(for: request.recallShape))
                // Merge by max-score: a drawer already in Lane A keeps the higher
                // of the two Hamming similarity scores. Lane B-only drawers append.
                var vectorByID: [String: Float] = [:]
                vectorByID.reserveCapacity(vectorList.count)
                for item in vectorList { vectorByID[item.id] = item.score }
                var laneAItems = vectorList  // preserve Lane A order
                for m in fpMatches {
                    let score = Float(256 - m.distance) / 256.0
                    if let existing = vectorByID[m.itemID] {
                        if score > existing {
                            vectorByID[m.itemID] = score
                        }
                    } else {
                        vectorByID[m.itemID] = score
                        laneAItems.append((id: m.itemID, score: score))
                    }
                }
                // Rebuild with updated scores for any Lane A items improved by Lane B.
                vectorList = laneAItems.map { (id: $0.id, score: vectorByID[$0.id] ?? $0.score) }
            } catch let error as CorpusKitError {
                // The CorpusKit tombstone read failed in the fingerprint lane. Lane B
                // contributes nothing, so no unfiltered row is served, and the failure
                // is named as the tombstone stage. Deduplicated: the Hamming lane above
                // can name the same stage.
                GLKLog.kit.warning(
                    "RecallDirector corpusOnly: corpus.tombstones read failed in the fingerprint lane: \(error, privacy: .public)")
                if !degradedStages.contains("corpus.tombstones") {
                    degradedStages.append("corpus.tombstones")
                }
            } catch {
                // Lane B DEGRADED — a failure other than the tombstone read (handled
                // above). Expected on estates with no fingerprint entries.
                // No telemetry: a dark Lane B is a normal operating state for any
                // corpus whose drawers have not been encoded yet.
                GLKLog.kit.debug(
                    "RecallDirector corpusOnly: fingerprint lane dark (expected before any drawer is encoded): \(error, privacy: .public)")
            }
        }

        // Frame-gate + stable content-keyed tiebreak for BM25 and vector input lists
        // (RD-01 §F2 — corpusOnly lane). Two oracle vectors exist in this lane:
        //
        //   SLOT-STEALING: bm25TopKBySource returns ALL indexed drawers, including
        //   frame-excluded ones. A restricted drawer that matches the query occupies
        //   a rank slot in bm25List before the fusion's limit truncation, potentially
        //   displacing an admissible drawer from the result set. Fix: pre-filter both
        //   lists to frame-admissible IDs only. hydrateHits would drop excluded hits
        //   anyway; filtering here prevents them from affecting the top-K selection.
        //
        //   ORDERING: Drawer UUIDs are freshly minted on each estate import, so
        //   UUID-based tiebreaks produce different rank assignments for equal-score items
        //   across replay runs and across different-estate comparison tests, causing
        //   meanStaleInTopK drift. Fix: after pre-filtering, sort by (score DESC,
        //   content ASC) so tied items enter RRF at deterministic, estate-invariant ranks.
        //   Excluded drawers (not in corpusContentByID) never contribute content to the
        //   map — they are simply absent from the filtered lists (RD-01 §F2).
        //
        //   Degraded path: if getDrawers fails (nil from try?), neither pre-filter nor
        //   content-sort is applied — the lists are used as-is.
        let corpusHitIDs = Array(Set(bm25List.map(\.id) + vectorList.map(\.id)))
        var corpusContentByID: [String: String] = [:]
        var withheldBySensitivity = 0
        if !corpusHitIDs.isEmpty {
            if let filtered = try? await estate.getDrawers(
                ids: corpusHitIDs, matchingFrame: request.frame,
                hydrationLevel: .full) {
                let admissibleIDs = Set(filtered.admissible.map { $0.id })
                withheldBySensitivity = filtered.withheldBySensitivity
                for d in filtered.admissible { corpusContentByID[d.id] = d.content }
                // Pre-filter: remove frame-excluded items so they cannot steal rank slots
                // before the fusion truncates to limit.
                bm25List = bm25List.filter { admissibleIDs.contains($0.id) }
                vectorList = vectorList.filter { admissibleIDs.contains($0.id) }
            }
        }
        bm25List.sort { x, y in
            if x.score != y.score { return x.score > y.score }
            return Self.tiebreakKey(corpusContentByID[x.id], x.id) < Self.tiebreakKey(corpusContentByID[y.id], y.id)
        }
        vectorList.sort { x, y in
            if x.score != y.score { return x.score > y.score }
            return Self.tiebreakKey(corpusContentByID[x.id], x.id) < Self.tiebreakKey(corpusContentByID[y.id], y.id)
        }

        // Build the candidate list through the Ranker (ruling 2026-09-29: no
        // recall path scores on its own). The formula is the Shape's, else the
        // manifest's (`recall_formula.<wing>`, then `recall_formula`), else the
        // scoring strategy's lane-list default:
        // .rrf  — the reciprocal-rank fusion of the BM25 and vector lists.
        // .raw  — the ordered list merge: BM25 list then vector list, dedup by
        //         id, each row's `final` the score of the list it entered from;
        //         keyword matching leads when no rank math is requested.
        // .matrixAware — the corpusOnly lane has no matrix scoring pass (the
        //         matrix signals fieldFit/coOccurrence/temporal are defined for
        //         the unionBest weighted pipeline). matrixAware FALLS BACK to
        //         .rrf fusion here, and that fallback is surfaced as the
        //         `corpusOnly.matrixAware` degraded stage so the caller knows
        //         the requested scoring was not the one applied.
        // .discriminative — the discrimination factor is not computed in this
        //         lane; falls back to rrf and records the fallback.
        let laneFormula = await resolveLaneListFormula(estate: estate, request: request)
        let fused: [(id: String, score: Float)]
        do {
            if request.scoring == .matrixAware {
                GLKLog.kit.debug(
                    "RecallDirector corpusOnly: matrixAware requested but no matrix pass in this lane — degraded to rrf")
                glkEmit(
                    name: GLKMetricName.corpusOnlyMatrixAwareFallback,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString],
                    now: now
                )
                degradedStages.append("corpusOnly.matrixAware")
            } else if request.scoring == .discriminative {
                GLKLog.kit.debug(
                    "RecallDirector corpusOnly: discriminative requested but discrimination factor not computed in this lane — degraded to rrf")
                glkEmit(
                    name: GLKMetricName.corpusOnlyDiscriminativeFallback,
                    value: 1.0,
                    tags: ["estate_id": handle.estateUUID.uuidString],
                    now: now
                )
                degradedStages.append("corpusOnly.discriminative")
            }
            // Signed-weight fusion through the Ranker. Lane order [bm25,
            // hamming] is fixed; a key explicit in the shape wins, else the
            // provisioned estate default, else neutral 1.0.
            let provisioned = await provisionedLaneWeights(estate: estate)
            let shape = request.recallShape
            let laneWeight: (String) -> Float = { key in shape?.laneWeights[key] ?? provisioned[key] ?? 1.0 }
            fused = Self.fuseLaneLists(
                [(lane: "bm25", items: bm25List), (lane: "hamming", items: vectorList)],
                formula: laneFormula.formula, parameters: laneFormula.parameters,
                laneWeight: laneWeight, query: request.queryText ?? "", scoring: request.scoring,
                limit: request.limit, logPath: developerLogPath(for: handle, door: request.door),
                logRunID: developerLogRunID(for: handle),
                manifestParameters: laneFormula.manifest, shapeParameters: request.recallShape?.formulaParameters ?? [:])
        }

        // Hydrate fused hits from the estate, applying the recall frame's filter
        // chain so corpus-lane candidates the frame excludes (e.g. withdrawn under
        // the default `.currentlyBelieve`) are dropped, and the requested hydration
        // level to the loaded drawers.
        // Per-lane scores by id, keyed by max score so a repeated id (a second
        // stored vector for one drawer) keeps its best lane score, the same rule
        // the Lane B merge applies.
        let hits = await hydrateHits(
            fused,
            estate: estate,
            frame: request.frame,
            bm25ByID: Dictionary(bm25List.map { ($0.id, $0.score) }, uniquingKeysWith: { max($0, $1) }),
            vectorByID: Dictionary(vectorList.map { ($0.id, $0.score) }, uniquingKeysWith: { max($0, $1) }),
            hammingByID: hammingByID,
            level: request.frame.hydrationLevel,
            handle: handle,
            now: now,
            degradedStages: &degradedStages
        )

        // Sort corpus-only hits by (score DESC, subject ASC) before returning
        // (DECISION_SCORE_TRANSPARENT_ORDERING ruling 2). Score equality for
        // tie purposes is exact float equality (ruling 3: no third key by design;
        // mutual order among exact equals is unspecified and must stay that way).
        let sortedHits = hits.sorted { a, b in
            let sa = a.score.final, sb = b.score.final
            if sa != sb { return sa > sb }
            let subA = a.drawer?.subject ?? "", subB = b.drawer?.subject ?? ""
            return subA < subB
        }

        GLKLog.kit.debug(
            "RecallDirector corpusOnly: bm25=\(bm25List.count, privacy: .public) vector=\(vectorList.count, privacy: .public) fused=\(sortedHits.count, privacy: .public) degraded=\(degradedStages, privacy: .public)"
        )

        // Per-lane rank capture: positions in the two corpus candidate lists
        // (bm25, hamming).
        var laneRanks: [String: [String: Int]] = [:]
        for (idx, entry) in bm25List.enumerated() {
            laneRanks[entry.id, default: [:]]["bm25"] = idx + 1
        }
        for (idx, entry) in vectorList.enumerated() {
            laneRanks[entry.id, default: [:]]["hamming"] = idx + 1
        }

        // corpusOnly is BM25 + Hamming only.
        return GLKRecallResult(request: request, plan: plan, unionProfile: nil, hits: sortedHits,
                               withheldBySensitivity: withheldBySensitivity,
                               degradedStages: degradedStages,
                               laneRanks: laneRanks, queryLatticeAnchor: sketch.latticeAnchor)
    }
}
