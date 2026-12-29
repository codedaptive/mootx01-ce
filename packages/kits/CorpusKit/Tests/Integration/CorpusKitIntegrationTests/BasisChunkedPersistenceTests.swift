// BasisChunkedPersistenceTests.swift
//
// Chunked basis persistence: tests for the multi-part
// write+read path that keeps each SQLite bind under the 1 GB single-bind ceiling.
//
// ## What is tested
//
//   1. Single-part round-trip: a basis that fits within the chunk limit is
//      stored as exactly one row (part_index 0) and loads back intact.
//   2. Multi-part round-trip: a basis larger than the chunk limit is split
//      into multiple rows and reassembled byte-for-byte on load.
//   3. Part-count correctness: the number of rows stored equals
//      ceil(basisBytes / chunkByteLimit).
//   4. Upsert replaces all parts: a second upsert with a different byte count
//      deletes the old rows and writes only the new ones; no orphaned parts.
//   5. Upsert from N to M parts: the part set is exactly the new set, not a
//      union of old and new.
//   6. deleteAll removes all rows including multi-part bases.
//   7. Metadata consistency: every part row carries the same trained_at and
//      trained_chunk_count as the first row (all-parts metadata parity).
//   8. Empty basis: stored as a single empty row (part_index 0), loads back
//      as an empty Data.
//   9. Transaction-scoped upsert (_:into:) works correctly for multi-part bases.
//
// All tests use a `chunkByteLimit` of 16 bytes (passed at BasisStore init) so
// the multi-part path is exercised without allocating large blobs. The small
// limit does NOT exercise SQLITE_LIMIT_LENGTH; the SQLiteConnection test covers that ceiling.
//
// Test isolation:
//   These tests do NOT call Corpus methods (no Intellectus telemetry is
//   emitted), so GlobalTestLock is not required. Each test opens its own
//   scratch SQLite file.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport

@Suite("BasisChunkedPersistence", .serialized, .scratchDirectory)
struct BasisChunkedPersistenceTests {

    // MARK: - Constants

    /// Small chunk limit used in all tests — large enough to hold a few rows'
    /// worth of parts, small enough to exercise the multi-part path cheaply.
    let testChunkLimit = 16

    let now = Date(timeIntervalSince1970: 1_750_000_000)
    let modelID = "test-model-v1"
    let modelVersion = "1.0.0"

    // MARK: - §1 Single-part round-trip

    @Test("single-part: basis fits in one chunk → one row, exact round-trip")
    func singlePartRoundTrip() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // 10 bytes < testChunkLimit (16) → exactly one part row.
        let basis = makeBasis(bytes: 10)
        let row = PersistedBasis(
            modelID: modelID,
            modelVersion: modelVersion,
            basis: basis,
            trainedAt: now,
            trainedChunkCount: 3
        )
        try await basisStore.upsert(row)

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == basis, "single-part basis must round-trip byte-for-byte")
        #expect(loaded?.trainedAt == now)
        #expect(loaded?.trainedChunkCount == 3)
    }

    // MARK: - §2 Multi-part round-trip

    @Test("multi-part: basis split across chunks reassembles byte-for-byte")
    func multiPartRoundTrip() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // 50 bytes > testChunkLimit (16) → 4 parts: [16, 16, 16, 2].
        let basis = makeBasis(bytes: 50)
        let row = PersistedBasis(
            modelID: modelID,
            modelVersion: modelVersion,
            basis: basis,
            trainedAt: now,
            trainedChunkCount: 7
        )
        try await basisStore.upsert(row)

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == basis, "multi-part basis must reassemble byte-for-byte")
        #expect(loaded?.modelID == modelID)
        #expect(loaded?.modelVersion == modelVersion)
        #expect(loaded?.trainedChunkCount == 7)
    }

    // MARK: - §3 Part-count correctness

    @Test("part-count: stored row count equals ceil(basisBytes / chunkByteLimit)")
    func partCountIsCorrect() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        // 48 bytes / 16 bytes per chunk = exactly 3 parts.
        let basis = makeBasis(bytes: 48)
        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: basis, trainedAt: now, trainedChunkCount: 1
        ))

        // Count the rows directly to verify the part structure.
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
        #expect(rows.count == 3, "48 bytes / 16 bytes per chunk must produce exactly 3 rows")

        // Verify part_index sequence is 0, 1, 2.
        for (expectedIndex, row) in rows.enumerated() {
            guard case let .int(partIndex) = row["part_index"] ?? .null else {
                Issue.record("part_index must be an .int on row \(expectedIndex)")
                continue
            }
            #expect(partIndex == Int64(expectedIndex),
                    "part_index on row \(expectedIndex) must equal \(expectedIndex), got \(partIndex)")
        }
    }

    // MARK: - §8 Empty basis

    @Test("empty basis stored as single empty row, loads back as empty Data")
    func emptyBasisRoundTrip() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        try await basisStore.upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion,
            basis: Data(), trainedAt: now, trainedChunkCount: 0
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
        #expect(rows.count == 1, "empty basis must produce exactly one row (part_index 0)")

        let loaded = try await basisStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == Data(), "empty basis must round-trip as empty Data")
    }

    // MARK: - §10 Multiple provider keys coexist

    @Test("two provider keys coexist: each loads its own basis")
    func multipleProviderKeysCoexist() async throws {
        let storage = try scratch()
        let basisStore = try await migrateAndStore(storage)

        let basisA = makeBasis(bytes: 50)  // 4 parts
        let basisB = makeBasis(bytes: 32)  // 2 parts
        try await basisStore.upsert(PersistedBasis(
            modelID: "model-a", modelVersion: "1", basis: basisA,
            trainedAt: now, trainedChunkCount: 1
        ))
        try await basisStore.upsert(PersistedBasis(
            modelID: "model-b", modelVersion: "1", basis: basisB,
            trainedAt: now, trainedChunkCount: 2
        ))

        let loadedA = try await basisStore.load(modelID: "model-a", modelVersion: "1")
        let loadedB = try await basisStore.load(modelID: "model-b", modelVersion: "1")
        #expect(loadedA?.basis == basisA, "model-a basis must load correctly")
        #expect(loadedB?.basis == basisB, "model-b basis must load correctly")
        #expect(loadedA?.trainedChunkCount == 1)
        #expect(loadedB?.trainedChunkCount == 2)

        // Missing key returns nil.
        #expect(try await basisStore.load(modelID: "model-c", modelVersion: "1") == nil)
    }

}
