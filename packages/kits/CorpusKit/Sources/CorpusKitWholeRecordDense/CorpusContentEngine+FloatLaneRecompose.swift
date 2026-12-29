// CorpusContentEngine+FloatLaneRecompose.swift
//
// The float re-embed of one content record of `CorpusContentEngine`
// (`recomposeDenseVector`).

import CorpusKit
import Foundation
import IntellectusLib
import SynapseKit

extension CorpusContentEngine {

    /// Re-embed ONLY the dense float vector for a single content ID.
    ///
    /// Resolves the current record from the source — picking up any newly-written
    /// `denseCompositionText` (e.g. a distillate written by the GLK distillation
    /// rider) — and writes a fresh float-vector row (vectorIndex: 1) for each
    /// active slot whose lane-1 key is in the desired claim set
    /// (`currentDesiredClaims`, computed read-only: this call registers no claim).
    /// Only the float (dense RI) lane is updated; BM25, binary (Hamming)
    /// vectors, coverage, claims and the idempotence checkpoint are untouched.
    ///
    /// **Why not the full index path?** The idempotence gate keys on the CONTENT
    /// digest (unchanged by distillation). Calling `index(force: true)` would
    /// bypass the gate but would also re-run BM25 indexing, changing IDF state for
    /// content whose text has not changed — wrong for the distillation path. This
    /// method bypasses BOTH the gate AND the BM25 path by targeting only the float
    /// lane directly. BM25 isolation is preserved:
    /// the content and digest are unchanged, so BM25 scores remain byte-identical.
    /// For a corpus-wide dense-only update (basis-only retrains), use
    /// `reindex(now:laneScope:.dense)` instead of looping this method.
    ///
    /// **Concurrency:** routes through the CCE actor (not direct to `VectorStore`)
    /// so `countsAdmission` serialization is maintained against concurrent
    /// trainable-slot operations. Returns false only when the content ID no
    /// longer resolves in the source; derived state is left unchanged then.
    ///
    /// The call takes no instant: the row is filed at the record's own
    /// `filedAt` (S-202), and nothing else it writes is dated.
    ///
    /// - Parameter id: The content ID to re-embed.
    /// - Returns: true when live content was found and re-embedded; false when
    ///   the ID no longer resolves.
    @discardableResult
    public func recomposeDenseVector(id: CorpusContentID) async throws -> Bool {
        try validate(id: id)
        guard let record = try await source.record(for: id) else {
            return false
        }
        try await recomposeDenseFloat(record: record)
        return true
    }

    /// Dense-float-only vector upsert for one content record. Writes the float
    /// (vectorIndex: 1) row, using `effectiveDenseText`, for each active slot whose
    /// lane-1 key the desired claim set holds; a slot outside it is not embedded.
    /// Does NOT touch BM25, binary vectors, coverage, claims, or the checkpoint.
    /// Called by `recomposeDenseVector` (the only caller; the method is private).
    /// The row keeps the record's `filedAt`: a recompose changes the vector's
    /// text, not the date of the record it belongs to.
    private func recomposeDenseFloat(record: CorpusContentRecord) async throws {
        let unit = IndexUnit(
            key: record.id, text: record.text, denseText: record.denseCompositionText)
        let desiredClaims = try await currentDesiredClaims()
        var rows: [VectorPayloadInput] = []
        for slot in slots {
            guard desiredClaims.contains(VectorRepresentationKey(
                modelID: slot.provider.modelID, modelVersion: slot.provider.modelVersion,
                vectorIndex: 1)) else { continue }
            let (_, floats) = try await slot.provider.embedPair(unit.effectiveDenseText)
            guard !floats.isEmpty else { continue }
            rows.append(VectorPayloadInput(
                itemID: unit.key, vectorIndex: 1,
                payload: try RIRepresentation.storagePayload(floats: floats, modelID: slot.provider.modelID),
                modelID: slot.provider.modelID,
                modelVersion: slot.provider.modelVersion,
                filedAt: record.filedAt))
        }
        if !rows.isEmpty {
            try await vectorStore.addPayloads(rows)
        }
    }
}
