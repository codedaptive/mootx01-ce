// VectorStore+SpanVectors.swift
//
// Encoder span rows in the `vectors` table (ENCODER_RERANK_CONTRACT §3,
// SYNAPSEKIT_SPEC § I-4b). A retrieval-trained sentence encoder splits each
// drawer's content into overlapping word windows ("spans"); every span is
// stored as ONE `vectors` row under the encoder's model id:
//
//   item_id       = the drawer UUID
//   vector_index  = the span index (0-based, span order)
//   kind          = 2 (int8), dim = the model dimension
//   payload       = dim bytes, two's-complement int8 (SubstrateKernel Int8Vec)
//   scale         = the per-vector dequantisation scale (REAL)
//   generation    = the model's serving generation (0 unless a swap happened)
//   ext           = {"cv":"<content_version>","e":<end_word>,"s":<start_word>}
//
// No new table and no new column: this is the multi-vector row shape of the
// `vectors` table (`vector_index`), with the int8 lane populated under the
// ratified quantisation policy. Whole-record encoder vectors are never stored —
// spans only.
//
// Why a dedicated API instead of `addPayloads`: a span set is replaced as a
// unit. Re-encoding a drawer after a content edit must never leave a stale
// tail (old span 7 surviving next to new spans 0–5), so `writeSpanVectors`
// deletes the item's span rows and inserts the new set in ONE transaction.
// Span rows never enter the resident Hamming array or a float index: the
// rerank stage fetches them per query by item id (`spanVectors`) and scores
// them with `Int8Vec.dotQuery`; that is the whole read path.
//
// `ext` is written by hand with sorted keys and minimal escaping so the
// output is byte-stable (Foundation's JSONSerialization escapes "/").
// Reading is tolerant of key order.

import Foundation
import PersistenceKit

extension VectorStore {

    /// Upper bound on ids per `IN (...)` clause. 900 stays below 999, the
    /// smallest default bound-parameter limit across SQLite builds, with room
    /// for the surrounding predicate's own parameters.
    static let spanQueryIDChunk = 900

    // MARK: - Write

    /// Replace every span row of `(itemID, modelID)` with `spans`, atomically.
    ///
    /// Deletes the item's existing int8 rows under `modelID` at the serving
    /// generation and inserts one row per span inside ONE transaction, so a
    /// reader never observes a mix of the old and the new span set. Passing
    /// an empty `spans` removes the item's spans (a drawer whose content
    /// shrank to nothing).
    ///
    /// - Parameters:
    ///   - itemID: the drawer UUID.
    ///   - modelID: the encoder identity (`<model>-w<window_words>`).
    ///   - modelVersion: the encoder weights revision.
    ///   - spans: the item's complete span set; all vectors share one `dim`.
    ///   - filedAt: the filing instant, passed in (determinism discipline:
    ///     the store never reads the clock).
    /// - Throws: `SynapseKitError.invalidPayload` when the spans disagree on
    ///   dimension, carry an empty vector, repeat an index, or invert a word
    ///   range; `SynapseKitError.nonFiniteVector` when a span scale is NaN or
    ///   infinite (SPEC B-13g); storage errors propagate unchanged.
    public func writeSpanVectors(
        itemID: String,
        modelID: String,
        modelVersion: String,
        spans: [SpanVectorInput],
        filedAt: Date
    ) async throws {
        try await writeSpanVectors([SpanVectorWrite(itemID: itemID, modelID: modelID,
                                                    modelVersion: modelVersion, spans: spans)], filedAt: filedAt)
    }

    /// Replace the span rows of every item in `writes`, each exactly as
    /// `writeSpanVectors(itemID:modelID:modelVersion:spans:filedAt:)` would,
    /// in ONE storage transaction: one commit, and on SQLite one WAL
    /// autocheckpoint check, for the whole batch instead of one per item. A
    /// span-encode batch writes its drawers through this.
    ///
    /// All or nothing: every span set is validated before any row is
    /// touched, and a failure part way rolls every item back, so a caller
    /// that needs one bad item to cost only itself retries the items one by
    /// one. Empty is a no-op.
    ///
    /// - Throws: `SynapseKitError.invalidPayload` for a malformed span set or
    ///   `SynapseKitError.nonFiniteVector` for a non-finite span scale (as the
    ///   single-item form), naming its item; storage errors propagate.
    public func writeSpanVectors(_ writes: [SpanVectorWrite], filedAt: Date) async throws {
        guard !writes.isEmpty else { return }
        for write in writes { try Self.validateSpanSet(write.spans, itemID: write.itemID) }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        var generations: [String: Int64] = [:]
        for model in Set(writes.map(\.modelID)) { generations[model] = try await _servingGeneration(for: model) }
        let servingGenerations = generations
        // One transaction block: another task's write waits for it to end
        // instead of joining it, and every write goes through the block's own
        // handle, so the block is atomic on every backend (PERSISTENCEKIT_SPEC B-2a).
        try await storage.transaction { [residentRevision] txn in
            for write in writes {
                let servingGen = servingGenerations[write.modelID] ?? 0
                _ = try await txn.rowStore.delete(
                    table: "vectors",
                    where: Self.spanRowsPredicate(itemID: write.itemID, modelID: write.modelID, generation: servingGen)
                )
                residentRevision.bump()
                for span in write.spans {
                    let values: [String: TypedValue] = [
                        "id":            .uuid(UUID()),
                        "item_id":       .text(write.itemID),
                        "vector_index":  .int(Int64(span.index)),
                        "model_id":      .text(write.modelID),
                        "model_version": .text(write.modelVersion),
                        "kind":          .int(Int64(VectorKind.int8.rawValue)),
                        "dim":           .int(Int64(span.int8.count)),
                        "payload":       .blob(Data(span.int8.map { UInt8(bitPattern: $0) })),
                        "scale":         .float(Double(span.scale)),
                        "filed_at":      .timestamp(filedAt),
                        "ext":           .text(Self.encodeSpanExt(
                                             start: span.startWord, end: span.endWord,
                                             contentVersion: span.contentVersion)),
                        "generation":    .int(servingGen),
                    ]
                    _ = try await txn.rowStore.insert(table: "vectors", values: values)
                    residentRevision.bump()
                }
            }
        }
        residentRevision.bump()
    }
}
