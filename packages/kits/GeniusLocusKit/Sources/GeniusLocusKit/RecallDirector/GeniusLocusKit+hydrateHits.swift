import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Hydration helper (corpusOnly lane)

    /// Hydrate fused hits for the `corpusOnly` lane.
    ///
    /// Loads only the fused candidate drawers by id in one batch via the LocusKit
    /// frame-aware load, which applies the recall `frame`'s filter chain so
    /// `drawerIndex` is exactly the frame-admissible subset — a candidate the
    /// frame excludes (withdrawn under the default `.currentlyBelieve`, tombstoned
    /// always) is ABSENT and is DROPPED rather than surfaced as a nil-drawer
    /// phantom; the same candidate surfaces under a `.usedToBelieve` frame because
    /// the filter is the frame's, not a hardcode. The `level` parameter applies
    /// the same hydration stripping RecallStream enforces on the locus page path.
    /// The by-id load is O(candidates), not O(estate).
    ///
    /// The drop is GATED on load success via `loadedIDs`: an id that loaded but is
    /// absent from drawerIndex failed the frame filter (drop it); an id that did
    /// NOT load (transient/partial read) is DEGRADED gracefully — kept with a nil
    /// drawer — never dropped. On total load failure both sets are empty so the
    /// drop is disabled and every fused id is emitted (nil drawer), recorded in
    /// `degradedStages` via the inout accumulator.
    ///
    /// `bm25ByID` and `vectorByID` carry each lane's own score by id; a hit reads
    /// them onto its `bm25` and `vector` columns (0 where a lane did not supply
    /// it) and its `sources`, while `final` carries the fused or merged score
    /// alone (GENIUSLOCUSKIT_SPEC 3.5.0). `locus` is 0: corpusOnly has no locus
    /// lane.
    internal func hydrateHits(
        _ fused: [(id: String, score: Float)],
        estate: LocusKit.Estate,
        frame: RecallFrame,
        bm25ByID: [String: Float],
        vectorByID: [String: Float],
        hammingByID: [String: Int],
        level: LocusKit.HydrationLevel,
        handle: EstateHandle,
        now: Date,
        degradedStages: inout [String]
    ) async -> [RecallHit] {
        // Bulk-load the fused candidate drawers by id once, frame-filtered, and
        // build an ID index for O(1) joins. An O(candidates) by-id batch load over
        // the fused frontier replaces an O(estate) full scan.
        let forcedCorpusOnlyError = _testForceCorpusOnlyGetDrawersError
        _testForceCorpusOnlyGetDrawersError = nil
        let getDrawersResult: Result<LocusKit.FrameFilteredDrawers, Error>
        if let forcedError = forcedCorpusOnlyError {
            getDrawersResult = .failure(forcedError)
        } else {
            do {
                getDrawersResult = .success(
                    try await estate.getDrawers(
                        ids: fused.map(\.id), matchingFrame: frame, hydrationLevel: level))
            } catch {
                getDrawersResult = .failure(error)
            }
        }
        let drawerIndex: [String: LocusKit.Drawer]
        let loadedIDs: Set<String>
        switch getDrawersResult {
        case .success(let filtered):
            drawerIndex = Dictionary(uniqueKeysWithValues: filtered.admissible.map { ($0.id, $0) })
            loadedIDs = filtered.loadedIDs
        case .failure(let error):
            // corpusOnly frontier load DEGRADED — BM25/vector results unavailable.
            GLKLog.kit.error(
                "RecallDirector corpusOnly: corpusOnly.getDrawers degraded: \(error, privacy: .public)")
            glkEmit(
                name: GLKMetricName.corpusOnlyGetDrawersDegraded,
                value: 1.0,
                tags: ["estate_id": handle.estateUUID.uuidString],
                now: now
            )
            degradedStages.append("corpusOnly.getDrawers")
            drawerIndex = [:]
            loadedIDs = []
        }

        var hits: [RecallHit] = []
        for (drawerID, rrfScore) in fused {
            // FRAME-FAITHFUL DROP, gated on load success: a candidate that loaded
            // but is absent from the frame-filtered drawerIndex failed the frame
            // filter — drop it. A candidate that did not load (degraded) is kept
            // with a nil drawer so the query degrades gracefully.
            if loadedIDs.contains(drawerID) && drawerIndex[drawerID] == nil { continue }
            // drawerIndex already carries the caller-requested hydration level (the
            // load honoured `level`), except `.bitmapOnly` stripping which the
            // frame-aware load does not apply — re-apply it here for that contract.
            let drawer = drawerIndex[drawerID].map { applyHydration($0, level: level) }
            var sources: Set<RecallEvidencePath> = []
            if bm25ByID[drawerID] != nil { sources.insert(.corpusBM25) }
            if vectorByID[drawerID] != nil { sources.insert(.vectorHamming) }
            if sources.isEmpty { sources.insert(.corpusBM25) }

            // Per-signal lane columns: the BM25 score and the Hamming similarity
            // where those lanes supplied the hit, 0 where they did not. The
            // fused `rrfScore` (or the `.raw` entering-list score) lives in
            // `final` alone.
            let bm25Score: Float = bm25ByID[drawerID] ?? 0
            let vectorScore: Float = vectorByID[drawerID] ?? 0
            // Raw Hamming distance for vector-lane hits (sentinel otherwise),
            // preserved from the vector lane beside the `vector` similarity.
            let hamming = hammingByID[drawerID] ?? RecallScoreVector.noHammingDistance
            let scoreVec = RecallScoreVector(
                locus: 0, bm25: bm25Score, vector: vectorScore,
                fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: rrfScore, hammingDistance: hamming
            )
            hits.append(RecallHit(id: drawerID, drawer: drawer, sources: sources,
                                  score: scoreVec, explanation: sources.map(\.rawValue).sorted()))
        }
        return hits
    }
}
