// GeniusLocusKit+fetchSpanRows.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {
    /// Read the span encoder's query vector (once per record) and the span
    /// rows of `ids` not yet held, in one read. Runs while an encoder is
    /// registered, the query has text and `signal:encoder` is not 0. A
    /// failure marks the record (`spanFailed`); the compute stage records
    /// `spanRerank` and leaves the column unscored.
    func fetchSpanRows(
        ids: [String], sketch: RecallQuerySketch, handle: EstateHandle,
        laneWeight: (String) -> Float, into f: inout RecallFetched
    ) async {
        guard let source = spanRerankSources[handle], !ids.isEmpty, !f.spanFailed,
              let text = sketch.queryText, !text.isEmpty,
              laneWeight(RecallShape.SignalKey.encoder) != 0 else { return }
        do {
            if f.spanQueryVector == nil {
                f.spanQueryVector = try await source.encoder.encodeQuery(text)
                f.reads.spanQueryEncodes += 1
            }
            let missing = ids.filter { f.spanRowsByID[$0] == nil }
            guard !missing.isEmpty, f.spanQueryVector?.isEmpty == false else { return }
            // missing is a subset of ids, which are pool members built from the
            // tombstone-filtered lanes; no tombstone read is needed here.
            let rows = try await source.store.spanVectors(itemIDs: missing, modelID: source.encoder.modelID)
            f.reads.spanRowReads += 1
            for id in missing { f.spanRowsByID[id] = rows[id] ?? [] }
        } catch {
            GLKLog.kit.error(
                "RecallDirector unionBest: span column degraded (column stays unscored): \(error, privacy: .public)")
            f.spanFailed = true
            f.transientFailure = true
        }
    }
}
