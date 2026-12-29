// Corpus+floatNearest.swift
//
// One function of 180 lines (`floatNearest(provider:query:limit:direction:)`); stays whole under the small-files conversion's no-logic-change rule.

import CorpusKit
import Foundation
import IntellectusLib
import OSLog
import SynapseKit

extension Corpus {

    /// Dense float recall for ONE provider — the per-signal mechanics shared by
    /// `floatNearest`/`floatNearestPerSignal` (nearest) and
    /// `floatFarthestPerSignal` (farthest, anti-similarity).
    ///
    /// Embeds `query` via `provider.embedFloat`, ranks stored chunks for that
    /// provider's modelID by cosine over the in-house `FloatBruteForceIndex`,
    /// aggregates chunk hits to source (drawer) level, and returns an observable
    /// `FloatLaneOutcome`. The telemetry counters and the degradation contract
    /// are identical regardless of direction.
    ///
    /// `direction` selects the objective:
    ///   - `.nearest`  — surface the most SIMILAR sources (default). The store
    ///     returns the nearest chunks (`findNearestFloat`); a source's similarity
    ///     is its BEST (max) chunk cosine; sources rank similarity DESCENDING.
    ///   - `.farthest` — surface the most DISSIMILAR sources ("find things
    ///     UNLIKE this"). The store returns the farthest chunks
    ///     (`findFarthestFloat`); a source's dissimilarity is its WORST (min)
    ///     chunk cosine; sources rank similarity ASCENDING. The max→min
    ///     inversion is required: a source's anti-similarity is governed by its
    ///     LEAST-similar chunk, the mirror of nearest's best-chunk rule.
    func floatNearest(
        provider: any EmbeddingProvider,
        query: String,
        limit: Int,
        direction: SearchDirection = .nearest
    ) async -> FloatLaneOutcome {
        // Attempt to embed the query text via the float lane.
        //
        // Three distinct paths:
        //   1. Result is non-empty → proceed with the probe vector.
        //   2. Result is empty ([] from an untrained provider, or text that
        //      tokenises to nothing) → structural opt-out. Emit the
        //      dark_provider counter and return .unavailableProviderOptOut.
        //   3. Throw SynapseKitError.embedFloatVocabMiss → the provider HAS a
        //      trained basis but all query tokens are OOV. This is a vocabulary
        //      coverage miss, not a structural opt-out. Return
        //      .unavailableNoVocabHit with its own counter so callers observe
        //      the correct dark-lane reason.
        //   4. Any other throw → structural opt-out (same as path 2).
        //
        // Path 2 and 4 share the dark_provider counter. Path 3 has its own
        // dark_vocab_miss counter (corpus.float_lane.dark_vocab_miss).
        let probe: [Float]
        do {
            let result = try await provider.embedFloat(query)
            guard !result.isEmpty else {
                // Provider returned an empty vector (untrained distributional
                // provider, or text that produces no tokens). Classify as
                // structural opt-out: the provider cannot produce a float vector
                // for structural reasons, not because of vocabulary coverage.
                Intellectus.report(.metric(
                    name: "corpus.float_lane.dark_provider",
                    value: 1.0,
                    tags: ["kit": "CorpusKit"],
                    ts: Date().timeIntervalSince1970
                ))
                return .unavailableProviderOptOut
            }
            probe = result
        } catch SynapseKitError.embedFloatVocabMiss {
            // Trained distributional provider: basis exists but query tokens
            // are all OOV. This is a vocabulary coverage miss — truthfully
            // distinct from a structural opt-out. Emit a separate counter
            // so telemetry surfaces vocabulary coverage vs. lane availability.
            Intellectus.report(.metric(
                name: "corpus.float_lane.dark_vocab_miss",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .unavailableNoVocabHit
        } catch {
            // Provider threw a non-vocabMiss error — structural opt-out (e.g.
            // the deterministic provider, or any provider without a float lane).
            // Log nothing; emit the dark_provider counter only.
            Intellectus.report(.metric(
                name: "corpus.float_lane.dark_provider",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .unavailableProviderOptOut
        }

        // Canonical admission precedes the source limit. Nearest uses the public
        // predicate scan; farthest exhausts the public exact search because it has
        // no admission overload. Neither relies on a fixed over-fetch window.
        let matches: [VectorMatch]
        do {
            let allowed = try await bundleStore.allowedRankingIDs()
            switch direction {
            case .nearest:
                matches = try await vectorStore.findNearestFloat(
                    probe: probe, modelID: provider.modelID, limit: allowed.count,
                    acceptingItemID: { id in UUID(uuidString: id).map { allowed.contains($0) } ?? false })
            case .farthest:
                var window = max(32, allowed.count)
                while true {
                    let hits = try await vectorStore.findFarthestFloat(
                        probe: probe, modelID: provider.modelID, limit: window)
                    if hits.count < window {
                        matches = hits.filter { UUID(uuidString: $0.itemID).map { allowed.contains($0) } ?? false }
                        break
                    }
                    guard window <= Int.max / 2 else {
                        throw CorpusKitError.storeUnavailable("float candidate inventory exceeds the representable window")
                    }
                    window *= 2
                }
            }
        } catch {
            // Store threw — this is NOT expected. Log it via OSLog so it is
            // never silent, then emit the store_error counter for telemetry
            // dashboards and alerts.
            floatLaneLog.error("floatNearest: findNearestFloat failed — \(error, privacy: .public)")
            Intellectus.report(.metric(
                name: "corpus.float_lane.store_error",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .storeError(error)
        }

        // Empty matches means no float rows are stored — expected dark outcome.
        guard !matches.isEmpty else {
            Intellectus.report(.metric(
                name: "corpus.float_lane.dark_no_rows",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .unavailableNoFloatRows
        }

        // Aggregate chunk-level cosine to SOURCE (drawer) level. The vector
        // item_id is the chunk uuid string; chunkSourceMap resolves it to the
        // sourceID the caller ingested under (the drawer id in the GLK context),
        // exactly as bm25TopKBySource does, so float hits hydrate back to the
        // real Drawer row.
        //   .nearest  — a source's similarity is its BEST (max) chunk cosine.
        //   .farthest — a source's anti-similarity is governed by its WORST
        //               (min) chunk cosine: a source is "unlike the query" only
        //               if even its closest chunk is far. Picking max here would
        //               surface sources that happen to have one near chunk, the
        //               opposite of the anti-similarity objective.
        // VectorMatch.distance is the cosine DISTANCE (1 − sim) quantised
        // ×10_000 (FloatBruteForceIndex convention); recover sim = 1 − dist/1e4.
        var bySource: [String: Float] = [:]
        for m in matches {
            guard let chunkUUID = UUID(uuidString: m.itemID),
                  let sourceID = chunkSourceMap[chunkUUID] else { continue }
            let similarity = 1.0 - Float(m.distance) / 10_000.0
            switch direction {
            case .nearest:
                bySource[sourceID] = max(bySource[sourceID] ?? -Float.greatestFiniteMagnitude, similarity)
            case .farthest:
                bySource[sourceID] = min(bySource[sourceID] ?? Float.greatestFiniteMagnitude, similarity)
            }
        }

        // After source aggregation, no results means no chunks are in the
        // chunk→source map (all chunks were removed). Treat as no-rows dark.
        guard !bySource.isEmpty else {
            Intellectus.report(.metric(
                name: "corpus.float_lane.dark_no_rows",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            return .unavailableNoFloatRows
        }

        // Sort by similarity, sourceID ascending on tie (the universal
        // deterministic tie-break), and return the top `limit`.
        //   .nearest  — similarity DESCENDING (most similar first).
        //   .farthest — similarity ASCENDING (most dissimilar first).
        // The tie-break (sourceID ascending) is identical in both directions.
        var ranked = bySource.map { (itemID: $0.key, similarity: $0.value) }
        ranked.sort { a, b in
            if a.similarity != b.similarity {
                switch direction {
                case .nearest:  return a.similarity > b.similarity
                case .farthest: return a.similarity < b.similarity
                }
            }
            return a.itemID < b.itemID
        }
        let result = Array(ranked.prefix(limit))

        // Happy path — lane ran. Emit hit counter (count = result size so
        // dashboards can see both that the lane ran and how many hits emerged).
        Intellectus.report(.metric(
            name: "corpus.float_lane.hit",
            value: Double(result.count),
            tags: ["kit": "CorpusKit"],
            ts: Date().timeIntervalSince1970
        ))
        return .hits(result)
    }
}
