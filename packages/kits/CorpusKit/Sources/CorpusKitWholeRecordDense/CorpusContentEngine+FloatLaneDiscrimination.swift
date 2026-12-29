// CorpusContentEngine+FloatLaneDiscrimination.swift
//
// The per-signal dense float nearest recall of `CorpusContentEngine` with
// the discrimination signal.

import CorpusKit
import Foundation
import IntellectusLib
import SynapseKit

extension CorpusContentEngine {

    /// Per-signal dense float nearest recall WITH per-query discrimination signal.
    ///
    /// Same semantics and return shape as `floatNearestPerSignal`, but each entry
    /// carries an optional `FloatDiscriminationSignal` alongside the outcome.
    /// Discrimination is non-nil exactly when the outcome is `.hits` with ≥1 result.
    ///
    /// **Measurement only:** no behaviour change inside `CorpusContentEngine`.
    /// RecallDirector (GLK) consumes the signal to discount the dense contribution
    /// when the lane self-reports degeneracy. Standalone consumers may use the signal
    /// for their own fusion decisions.
    ///
    /// See `FloatDiscriminationSignal` for the statistic definition and threshold guidance.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use. Defaults to `.cosine`.
    public func floatNearestPerSignalWithDiscrimination(
        query: String, limit: Int, metric: FloatMetric = .cosine
    ) async -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)] {
        await floatNearestPerSignalWithDiscrimination(query: query, queryVectors: [:], limit: limit, metric: metric)
    }

    /// Per-signal dense float nearest recall with the discrimination signal,
    /// reusing the query embeddings the caller already holds.
    ///
    /// Same outcomes as `floatNearestPerSignalWithDiscrimination(query:limit:metric:)`.
    /// A held slot whose model id is a key of `queryVectors` probes with that
    /// vector instead of embedding `query` again; any other slot embeds
    /// `query` itself, so a slot whose embedding fails or is empty reports the
    /// same dark outcome either way. Pass the map `embedQueryPerSignal(_:)`
    /// returned for the same `query` (its embeddings are what this slot
    /// would compute), so one recall embeds the query once per signal.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string (empty → every slot
    ///     reports `.emptyQuery`, whatever `queryVectors` holds).
    ///   - queryVectors: model id → the query's embedding under that model.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use.
    public func floatNearestPerSignalWithDiscrimination(
        query: String, queryVectors: [String: [Float]], limit: Int, metric: FloatMetric = .cosine
    ) async -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)] {
        let perSignal = await floatPerSignal(
            query: query, limit: limit, direction: .nearest, metric: metric, queryVectors: queryVectors)
        return perSignal.map { entry in
            (modelID: entry.modelID,
             outcome: entry.outcome,
             discrimination: Corpus.discriminationSignal(from: entry.outcome))
        }
    }

    /// Per-signal dense float nearest recall with the discrimination signal,
    /// ranked over the content ids in `scope` only: the top `limit` of the
    /// scope's own stored rows, never the estate-wide top `limit` filtered
    /// afterwards (an estate-wide head can lie wholly outside a scope).
    ///
    /// Outcomes as `floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:)`
    /// (an empty query, a dark provider, a vocabulary miss and a store error
    /// report the same cases), except that the rows ranked are the scope's:
    /// for each held slot the stored whole-record rows of the scope (vector
    /// index 1, the serving generation) are read in ONE batched call
    /// (`VectorStore.vectors(forItemIDs:modelID:vectorIndex:)`, the read the
    /// dense back-fill makes), each is scored with the lane's metric and
    /// quantised as the back-fill quantises it, and the scope's hits are
    /// ranked nearest first, ties by content id, cut at `limit`. Each hit's
    /// similarity therefore equals `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)`
    /// for that id. An empty scope ranks nothing (`.hits([])`); a scope
    /// none of whose ids holds a row reports `.unavailableNoFloatRows`.
    ///
    /// Cost is linear in the scope (one batched read and one score per
    /// scoped row), independent of the estate's size. An engine indexing
    /// passage units (`indexesWholeContent` false) ranks the scope through
    /// the exact admitted scan instead, which maps each passage to its
    /// content id.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string.
    ///   - queryVectors: model id → the query's embedding under that model.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use.
    ///   - scope: the content ids the lane may rank.
    public func floatNearestPerSignalWithDiscrimination(
        query: String, queryVectors: [String: [Float]], limit: Int, metric: FloatMetric = .cosine,
        within scope: Set<CorpusContentID>
    ) async -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)] {
        let perSignal = await floatPerSignal(
            query: query, limit: limit, direction: .nearest, metric: metric, queryVectors: queryVectors,
            scope: scope)
        return perSignal.map { entry in
            (modelID: entry.modelID,
             outcome: entry.outcome,
             discrimination: Corpus.discriminationSignal(from: entry.outcome))
        }
    }
}
