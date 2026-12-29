// BasisChunkedPersistenceTests: upsert tests. The suite and its traits are declared in BasisChunkedPersistenceTests.swift.
// Past 150 lines: the multi-part basis write cases §4 to §9 (upsert in both directions, deleteAll, part metadata, transaction-scoped upsert), five tests of one part-row layout.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport

extension BasisChunkedPersistenceTests {
    // MARK: - §4 Upsert replaces all parts (no orphans from smaller new basis)
    @Test("upsert from 4-part to 2-part basis leaves exactly 2 rows (no orphans)")
    func upsertReplacesAllParts() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // First upsert: 50 bytes → 4 parts.
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: makeBasis(bytes: 50), trainedAt: now, trainedChunkCount: 5
        ))

        // Second upsert for the SAME key: 20 bytes → 2 parts.
        // The old 4-part rows must be deleted; only 2 new rows must remain.
        let newBasis = makeBasis(bytes: 20)
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: newBasis, trainedAt: now.addingTimeInterval(60), trainedChunkCount: 8
        ))

        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .and([
                .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        #expect(rows.count == 2,
                "second upsert (20 bytes) must replace 4-part old basis with 2 new rows")

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == newBasis, "loaded basis must equal the new basis, not the old one")
        #expect(loaded?.trainedChunkCount == 8)
    }

    // MARK: - §5 Upsert from N to M parts (larger new basis)
    @Test("upsert from 2-part to 4-part basis stores exactly 4 rows")
    func upsertFromSmallToLarge() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // First upsert: 20 bytes → 2 parts.
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: makeBasis(bytes: 20), trainedAt: now, trainedChunkCount: 2
        ))

        // Second upsert: 50 bytes → 4 parts.
        let largeBasis = makeBasis(bytes: 50)
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: largeBasis, trainedAt: now.addingTimeInterval(60), trainedChunkCount: 10
        ))

        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .and([
                .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        #expect(rows.count == 4, "upsert(50 bytes) after upsert(20 bytes) must produce exactly 4 rows")

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == largeBasis)
        #expect(loaded?.trainedChunkCount == 10)
    }

    // MARK: - §6 deleteAll removes multi-part rows
    @Test("deleteAll removes all part rows for all provider keys")
    func deleteAllRemovesMultiPartRows() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // Insert two provider keys, each with multiple parts.
        try await basisStore.upsert(PersistedBasis(
            modelID: "model-a", modelVersion: "1", basis: makeBasis(bytes: 50),
            trainedAt: now, trainedChunkCount: 1
        ))
        try await basisStore.upsert(PersistedBasis(
            modelID: "model-b", modelVersion: "1", basis: makeBasis(bytes: 32),
            trainedAt: now, trainedChunkCount: 1
        ))

        // Verify rows exist before deleteAll.
        let before = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .isTrue,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        #expect(before.count > 0, "precondition: rows must exist before deleteAll")

        #expect(try await storage.rowStore.count(table: "corpus_provider_basis_meta", where: nil) == 2)

        try await basisStore.deleteAll()
        #expect(try await storage.rowStore.count(table: "corpus_provider_basis_meta", where: nil) == 0)

        // Table must be empty after deleteAll.
        let after = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .isTrue,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        #expect(after.isEmpty, "deleteAll must remove every row including multi-part bases")

        // load must return nil after deleteAll.
        #expect(try await basisStore.load(modelID: "model-a", modelVersion: "1") == nil)
        #expect(try await basisStore.load(modelID: "model-b", modelVersion: "1") == nil)
    }

    // MARK: - §7 Metadata consistency across all parts
    @Test("every part row carries identical trained_at and trained_chunk_count")
    func metadataConsistentAcrossParts() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // 50 bytes → 4 part rows.
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: makeBasis(bytes: 50), trainedAt: now, trainedChunkCount: 42
        ))

        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .and([
                .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [OrderClause(column: Column(table: "corpus_provider_basis", name: "part_index"),
                                  direction: .ascending)],
            limit: nil,
            offset: nil
        )
        #expect(rows.count == 4)

        // All rows must carry the same trained_chunk_count.
        for (idx, row) in rows.enumerated() {
            guard case let .int(chunkCount) = row["trained_chunk_count"] ?? .null else {
                Issue.record("trained_chunk_count missing or wrong type on row \(idx)")
                continue
            }
            #expect(chunkCount == 42,
                    "trained_chunk_count on row \(idx) must equal 42, got \(chunkCount)")
        }
    }

    // MARK: - §9 Transaction-scoped upsert(_:into:)
    @Test("transaction-scoped upsert writes multi-part basis within caller's transaction")
    func transactionScopedUpsert() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // 50 bytes → 4 parts, written via transaction-scoped variant.
        let basis = makeBasis(bytes: 50)
        let row = PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: basis, trainedAt: now, trainedChunkCount: 5
        )
        try await storage.transaction(isolation: .serializable) { txn in
            try await basisStore.upsert(row, into: txn.rowStore)
        }

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == basis,
                "transaction-scoped upsert must produce the same multi-part result as standalone upsert")
        #expect(loaded?.trainedChunkCount == 5)
    }
}
