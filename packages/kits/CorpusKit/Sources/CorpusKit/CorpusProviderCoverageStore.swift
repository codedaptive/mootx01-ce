// CorpusProviderCoverageStore.swift
//
// Per-provider coverage checkpoints.
// The content checkpoint (`corpus_index_state`) records that a
// Drawer's structural derivations (BM25 + passages) reflect a
// (revision, digest, indexVersion); it says NOTHING about which embedding
// providers cover the Drawer under which basis generation. This table is
// that missing dimension: one row per (content, provider) recording the
// BASIS DIGEST the provider's stored vectors were produced under.
//
// Contracts:
//   - a coverage row is written AFTER the provider's vector rows for that
//     content are durably upserted — a cursor or progress figure may LAG
//     coverage, but coverage never overstates the vectors table;
//   - coverage is the resume authority for provider backfill: the missing
//     set is (indexed content) minus (covered under the CURRENT basis
//     digest), so a crashed backfill continues exactly where the durable
//     rows stopped, and a basis-digest mismatch re-covers precisely the
//     stale (content, provider) pairs;
//   - rows carry NO text and are rebuildable derived state (present in
//     both schema profiles alongside the other derived-state stores).
//
// Reads are in CorpusProviderCoverageStore+Reads.swift, clears in
// CorpusProviderCoverageStore+Clear.swift.

import Foundation
import PersistenceKit

/// Durable store over `corpus_provider_coverage`.
public actor CorpusProviderCoverageStore {

    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitProviderCoverage",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_provider_coverage",
                columns: [
                    .text("content_id", nullable: false),
                    .text("model_id", nullable: false),
                    .text("basis_digest", nullable: false),
                    .timestamp("updated_at", nullable: false)
                ],
                primaryKey: ["content_id", "model_id"]
            )
        ]
    )

    internal let storage: any Storage

    public init(storage: any Storage) {
        self.storage = storage
    }

    /// Upsert one batch of coverage rows. Idempotent; call AFTER the
    /// corresponding vector rows are durably written.
    public func markCovered(
        _ entries: [(contentID: CorpusContentID, modelID: String, basisDigest: String)],
        now: Date
    ) async throws {
        try await markCovered(entries, now: now, into: storage.rowStore)
    }

    /// Transaction-scoped coverage write: the rows join the caller's open
    /// transaction (`txn.rowStore`), so a chunk's vector rows, coverage rows,
    /// and checkpoints commit together.
    public func markCovered(
        _ entries: [(contentID: CorpusContentID, modelID: String, basisDigest: String)],
        now: Date,
        into rowStore: any RowStore
    ) async throws {
        for entry in entries {
            _ = try await rowStore.upsert(
                table: "corpus_provider_coverage",
                values: [
                    "content_id": .text(entry.contentID),
                    "model_id": .text(entry.modelID),
                    "basis_digest": .text(entry.basisDigest),
                    "updated_at": .timestamp(now)
                ],
                conflictColumns: ["content_id", "model_id"])
        }
    }
}
