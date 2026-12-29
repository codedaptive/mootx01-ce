// Past 150 lines: the counts and basis helpers for ContentEngineAccountingFoundationTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    // MARK: - Counts and basis helpers

    func trainedRandomIndexing(_ texts: [String] = trainingTexts) -> RandomIndexingProvider {
        let provider = RandomIndexingProvider()
        provider.trainOnCorpus(texts: texts)
        return provider
    }

    func trainedLsa() -> LsaProvider {
        let provider = LsaProvider()
        provider.trainOnCorpus(texts: Self.trainingTexts)
        return provider
    }

    /// The persisted state a counts reset must remove or keep whole: the counts blob and
    /// the row count of each counts-owned table.
    struct CountsState: Equatable, Sendable {
        let counts: Data?
        let rowsByTable: [String: Int]
    }

    static let countsTables = [
        "corpus_provider_count_references",
        "corpus_provider_counts",
        "corpus_provider_vocab",
        "corpus_provider_term_dictionary",
        "corpus_provider_term_payload",
    ]

    func countsState(
        _ storage: any Storage,
        _ counts: CorpusProviderCountsStore,
        modelID: String,
        modelVersion: String
    ) async throws -> CountsState {
        let row = try await counts.load(modelID: modelID, modelVersion: modelVersion)
        var rowsByTable: [String: Int] = [:]
        for table in Self.countsTables {
            rowsByTable[table] = try await storage.rowStore.count(table: table, where: nil)
        }
        return CountsState(counts: row?.counts, rowsByTable: rowsByTable)
    }

    /// Writes RandomIndexing counts (v4 term rows), a v3 vocabulary and one reference.
    @discardableResult
    func seedCounts(_ storage: any Storage, _ counts: CorpusProviderCountsStore) async throws -> RandomIndexingProvider {
        let trained = trainedRandomIndexing()
        try await counts.persistCounts(
            provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
            documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore)
        try await counts.replaceVocab(
            modelID: trained.modelID, modelVersion: trained.modelVersion,
            terms: trained.decomposeCounts()?.terms ?? [], into: storage.rowStore)
        try await counts.upsertReference(
            PersistedCountsReference(
                modelID: trained.modelID, modelVersion: trained.modelVersion, contentID: "seed-1",
                revision: 1, digest: "seed-digest", updatedAt: Self.fixedNow),
            into: storage.rowStore)
        return trained
    }

    /// Every timestamp text the accept set of PERSISTENCEKIT_SPEC I-3 refuses, and that the
    /// lenient ISO8601DateFormatter accepts in one or more forms.
    static let noncanonicalTimestampForms: [String] = [
        "2026-10-05T17:22:00.500ZXYZ",
        "2026-10-05T17:22:00.500+0200",
        "2026-10-05T17:22:00.500+02",
        "2026-10-05T17:22:00.500+24:00",
        "1500-02-29T00:00:00Z",
    ]

    /// A canonical timestamp text, the positive control for the forms above.
    static let canonicalTimestampControl = "2026-10-05T17:22:00.500Z"

    /// Replaces one column of the rows a read returns for one table, so a malformed value reaches
    /// the reader as the semantic row. The stored row stays physically valid, so the strict SQLite
    /// decoder does not refuse it before the reader sees it. Every other operation forwards unchanged.
    struct ReturnedValueRowStore: RowStore {
        let inner: any RowStore
        let targetTable: String
        let column: String
        let value: TypedValue

        private func rewritten(_ rows: [StorageRow], table: String) -> [StorageRow] {
            guard table == targetTable else { return rows }
            return rows.map { row -> StorageRow in
                var values = row.values
                values[column] = value
                return StorageRow(values: values)
            }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await inner.insert(table: table, values: values)
        }

        @discardableResult
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }

        @discardableResult
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await inner.update(table: table, values: values, where: predicate)
        }

        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await inner.delete(table: table, where: predicate)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?
        ) async throws -> [StorageRow] {
            let rows = try await inner.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
            return rewritten(rows, table: table)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> [StorageRow] {
            let rows = try await inner.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
            return rewritten(rows, table: table)
        }

        func querySkipCorrupt(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> (rows: [StorageRow], skipped: Int) {
            let result = try await inner.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
            return (rewritten(result.rows, table: table), result.skipped)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await inner.count(table: table, where: predicate)
        }

        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await inner.insertSync(table: table, values: values)
        }

        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }

        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await inner.deleteSync(table: table, where: predicate)
        }
    }
}
