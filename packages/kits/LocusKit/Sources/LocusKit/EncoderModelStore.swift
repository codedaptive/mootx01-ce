// EncoderModelStore.swift
//
// The span-encoder registry (ENCODER_RERANK_CONTRACT §2, LocusKit schema v19): one
// `encoder_models` row per model per device, one row active at a time
// (bit 0 of its `is_active` bitmap). The active row is what the recall stage
// and the span-encode duty read; this actor is the only writer.
//
// Activation is the one operation with estate-wide reach: switching the
// active model clears bit 27 (`spanIndexed`) on every drawer so the duty
// re-encodes the whole estate under the new model. The rows of the old
// model stay in `vectors` until `mootx01 upgrade`'s reclaim removes them;
// they are never read because the recall stage queries by the ACTIVE
// model id.
//
// Bit 27 is cleared row by row inside one serializable transaction:
// PersistenceKit's RowStore has no bitwise UPDATE expression (an UPDATE
// takes literal values), and the runtime path never issues backend SQL
// (LocusKit design note: no SchemaOperation.custom outside migrations).
// Only rows that carry the bit are touched, so a fresh estate pays one
// projected SELECT.

import Foundation
import PersistenceKit
import SubstrateTypes

/// Read/write surface over `encoder_models`.
public actor EncoderModelStore {

    let storage: any Storage

    /// Wrap an already-opened Storage (the LocusKit schema is opened by
    /// `DrawerStore`; this actor issues RowStore operations only).
    public init(storage: any Storage) {
        self.storage = storage
    }

    /// The active registry row, or nil when no model is registered or
    /// none is active (lexical-only recall).
    public func active() async throws -> EncoderModelRow? {
        let rows = try await storage.rowStore.query(
            table: "encoder_models",
            where: .bitmaskAll(Column(table: "encoder_models", name: "is_active"), mask: EncoderModelRow.activeFlag),
            orderBy: [OrderClause(column: Column(table: "encoder_models", name: "model_id"), direction: .ascending)],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return try Self.spec(from: row)
    }

    /// Every registry row, ordered by model id.
    public func all() async throws -> [EncoderModelRow] {
        let rows = try await storage.rowStore.query(
            table: "encoder_models",
            where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "encoder_models", name: "model_id"), direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.map { try Self.spec(from: $0) }
    }

    /// Insert or replace one registry row keyed by `modelID`. The spec's
    /// `stateBitmap` (`isActive` included) is written as given; use `activate(modelID:)` to switch the
    /// configured model, which is the path that also invalidates the span
    /// index. Validation: non-empty ids, positive dimensions and windows,
    /// `overlapDivisor >= 1`, `maxSpans >= 1`.
    public func upsert(_ spec: EncoderModelRow) async throws {
        try Self.validate(spec)
        _ = try await storage.rowStore.upsert(
            table: "encoder_models",
            values: [
                "model_id": .text(spec.modelID),
                "model_version": .text(spec.modelVersion),
                "dim": .int(Int64(spec.dim)),
                "query_prefix": .text(spec.queryPrefix),
                "doc_prefix": .text(spec.docPrefix),
                "pooling": .text(spec.pooling.rawValue),
                "tokenizer_hash": .text(spec.tokenizerHash),
                "window_words": .int(Int64(spec.windowWords)),
                "overlap_divisor": .int(Int64(spec.overlapDivisor)),
                "max_spans": .int(Int64(spec.maxSpans)),
                "max_sequence": .int(Int64(spec.maxSequence)),
                "is_active": .int(spec.stateBitmap),
                "ext": .null,
            ],
            conflictColumns: ["model_id"]
        )
    }
}
