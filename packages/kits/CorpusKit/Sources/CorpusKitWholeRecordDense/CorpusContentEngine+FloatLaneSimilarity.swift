// CorpusContentEngine+FloatLaneSimilarity.swift
//
// The per-signal similarity of stored whole-record vectors of
// `CorpusContentEngine` (the dense back-fill) and the scoped rows read by id.

import CorpusKit
import Foundation
import IntellectusLib
import SynapseKit

extension CorpusContentEngine {

    /// Per-signal similarity of the stored whole-record vectors of
    /// `contentIDs` to `query`: the value the nearest-neighbour search would
    /// have reported for each of them, read directly by id instead of by
    /// rank. This is the dense back-fill of the recall rows: every candidate
    /// carries every lane's value, so 0 means low similarity, never "not
    /// fetched".
    ///
    /// Embeds `query` once per held slot (`embedQueryPerSignal`) and scores
    /// through `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)`.
    /// Never throws; a store error leaves the signal's map empty.
    ///
    /// - Parameters:
    ///   - query: the query text.
    ///   - contentIDs: the content ids to score.
    ///   - metric: the float distance function; the lane's metric.
    /// - Returns: `(modelID, similarities)` per held signal, in slot order.
    public func floatSimilarityPerSignal(
        query: String, contentIDs: [String], metric: FloatMetric = .cosine
    ) async -> [(modelID: String, similarities: [String: Float])] {
        let queryVectors = contentIDs.isEmpty ? [:] : await embedQueryPerSignal(query)
        return await floatSimilarityPerSignal(queryVectors: queryVectors, contentIDs: contentIDs, metric: metric)
    }

    /// Per-signal similarity of the stored whole-record vectors of
    /// `contentIDs` to an already-embedded query.
    ///
    /// For every held slot, in slot order: when `queryVectors` carries the
    /// slot's model id, the stored rows of every content id (vector index 1,
    /// the slot's model id, the serving generation) are read in ONE batched
    /// call (`VectorStore.vectors(forItemIDs:modelID:vectorIndex:)`), each is
    /// decoded through its `RIRepresentation` profile and scored with
    /// `FloatMetric.distance`, the index's own kernel, then mapped to the
    /// lane's similarity convention `1 − round(distance × 10 000) / 10 000`
    /// (the store quantises a match distance to four decimals before the
    /// lane reads it). A slot absent from `queryVectors`, a content id with
    /// no stored row under the signal, a row that fails to decode, or a row
    /// whose dimension differs from the probe is absent from that signal's
    /// map. A store error leaves the signal's map empty. Never throws.
    ///
    /// - Parameters:
    ///   - queryVectors: model id → the query's embedding under that model
    ///     (`embedQueryPerSignal(_:)`).
    ///   - contentIDs: the content ids to score.
    ///   - metric: the float distance function; the lane's metric.
    /// - Returns: `(modelID, similarities)` per held signal, in slot order.
    public func floatSimilarityPerSignal(
        queryVectors: [String: [Float]], contentIDs: [String], metric: FloatMetric = .cosine
    ) async -> [(modelID: String, similarities: [String: Float])] {
        var results: [(modelID: String, similarities: [String: Float])] = []
        results.reserveCapacity(slots.count)
        for slot in slots {
            let modelID = slot.provider.modelID
            var similarities: [String: Float] = [:]
            guard !contentIDs.isEmpty, let probe = queryVectors[modelID], !probe.isEmpty,
                  let distances = try? await storedFloatDistances(
                    probe: probe, modelID: modelID, contentIDs: contentIDs, metric: metric) else {
                results.append((modelID, similarities))
                continue
            }
            for entry in distances {
                similarities[entry.contentID] = 1.0 - entry.quantisedDistance / 10_000
            }
            results.append((modelID, similarities))
        }
        return results
    }

    /// The stored whole-record rows of `contentIDs` (vector index 1,
    /// `modelID`, the serving generation), read in ONE batched call and
    /// scored against `probe`: each row decoded through its
    /// `RIRepresentation` profile (FP32 otherwise), measured with
    /// `FloatMetric.distance` (the index's own kernel) and quantised to four
    /// decimals, `round(distance × 10 000)`, as the store quantises a match
    /// distance. In `contentIDs` order; an id with no row, a row that fails
    /// to decode and a row of another dimension are absent. Shared by the
    /// dense back-fill and the scoped lanes, so a scoped hit's value equals
    /// its back-fill value. Throws the store's read error.
    private func storedFloatDistances(
        probe: [Float], modelID: String, contentIDs: [String], metric: FloatMetric
    ) async throws -> [(contentID: String, quantisedDistance: Float)] {
        let payloads = try await vectorStore.vectors(forItemIDs: contentIDs, modelID: modelID, vectorIndex: 1)
        let representation = RIRepresentation.resolve(modelID: modelID)
        var out: [(contentID: String, quantisedDistance: Float)] = []
        out.reserveCapacity(payloads.count)
        for contentID in contentIDs {
            guard let payload = payloads[contentID] else { continue }
            let stored: [Float]
            if let representation, representation != .fp32_2048 {
                guard let decoded = try? representation.decode(payload) else { continue }
                stored = decoded
            } else {
                guard let decoded = try? payload.asFloats() else { continue }
                stored = decoded
            }
            guard stored.count == probe.count else { continue }
            let distance = metric.distance(probe: probe, candidate: stored)
            out.append((contentID, (distance * 10_000).rounded()))
        }
        return out
    }

    /// The scope's rows as the matches the per-signal lane aggregates: one
    /// `VectorMatch` per scoped content id holding a stored row, its
    /// `distance` the quantised distance `storedFloatDistances` reports (so
    /// the lane's `1 − distance / 10 000` is the back-fill similarity). The
    /// ids are read in sorted order. A distance that is not finite, or
    /// outside `Int32` once quantised, has no integer match distance and is
    /// skipped rather than trapping the narrowing conversion. The RI int8
    /// profiles keep the unscoped lane's limits: cosine nearest reads only.
    func scopedFloatMatches(
        probe: [Float], modelID: String, scope: Set<CorpusContentID>, direction: SearchDirection,
        metric: FloatMetric
    ) async throws -> [VectorMatch] {
        if let representation = RIRepresentation.resolve(modelID: modelID), representation != .fp32_2048 {
            guard direction == .nearest, metric == .cosine else {
                throw SynapseKitError.invalidPayload("RI int8 profiles support cosine nearest reads only")
            }
        }
        let distances = try await storedFloatDistances(
            probe: probe, modelID: modelID, contentIDs: scope.sorted(), metric: metric)
        return distances.compactMap { entry in
            guard entry.quantisedDistance.isFinite, abs(entry.quantisedDistance) <= Float(Int32.max) else { return nil }
            return VectorMatch(itemID: entry.contentID, distance: Int(entry.quantisedDistance),
                               modelID: modelID, generation: 0)
        }
    }
}
